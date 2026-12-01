package socket

import (
	"errors"
	"fmt"
	"sync"
	"sync/atomic"
	"time"
	"golang.org/x/sys/unix"
)

var (
	ErrPollerClosed = errors.New("poller closed")
	ErrFDNotWatched = errors.New("fd not registered in poller")
	ErrWaitTimeout  = errors.New("epoll wait timeout")
	ErrFDClosedEv   = errors.New("fd closed or hung up")
)

type watchEntry struct {
	fd      int
	gen     uint64
	wantOut bool
	readCh  chan struct{}
	writeCh chan struct{}
	errCh   chan error
	mu      sync.Mutex
	closed  bool
}

func newWatchEntry(fd int, gen uint64) *watchEntry {
	return &watchEntry{
		fd:      fd,
		gen:     gen,
		readCh:  make(chan struct{}, 1),
		writeCh: make(chan struct{}, 1),
		errCh:   make(chan error, 1),
	}
}

func (w *watchEntry) notifyRead() {
	select {
	case w.readCh <- struct{}{}:
	default:
	}
}

func (w *watchEntry) notifyWrite() {
	select {
	case w.writeCh <- struct{}{}:
	default:
	}
}

func (w *watchEntry) notifyErr(err error) {
	if err == nil {
		return
	}
	select {
	case w.errCh <- err:
	default:
	}
}

type Poller struct {
	epfd int
	evfd int

	mu      sync.RWMutex
	entries map[int]*watchEntry
	genSeq  atomic.Uint64

	wakeFlag atomic.Bool
	closed   atomic.Bool
	doneCh   chan struct{}
}

// StartWatch membuat Poller lokal, mendaftarkan fd, dan mengembalikan fungsi cleanup
// yang menjalankan Unwatch(fd) lalu Close() dalam satu panggilan (aman untuk satu defer).
func StartWatch(fd int) (*Poller, func(), error) {
	p, err := NewPoller()
	if err != nil {
		return nil, nil, err
	}

	cleanup := func() {
		_ = p.Unwatch(fd)
		_ = p.Close()
	}

	if err := p.Watch(fd); err != nil {
		_ = p.Close()
		return nil, nil, err
	}

	return p, cleanup, nil
}


func NewPoller() (*Poller, error) {
	epfd, err := unix.EpollCreate1(unix.EPOLL_CLOEXEC)
	if err != nil {
		return nil, fmt.Errorf("epoll_create1: %w", err)
	}

	evfd, err := unix.Eventfd(0, unix.EFD_NONBLOCK|unix.EFD_CLOEXEC)
	if err != nil {
		_ = unix.Close(epfd)
		return nil, fmt.Errorf("eventfd: %w", err)
	}

	p := &Poller{
		epfd:    epfd,
		evfd:    evfd,
		entries: make(map[int]*watchEntry),
		doneCh:  make(chan struct{}),
	}

	ev := unix.EpollEvent{
		Events: unix.EPOLLIN,
		Fd:     int32(evfd),
	}
	if err := unix.EpollCtl(epfd, unix.EPOLL_CTL_ADD, evfd, &ev); err != nil {
		_ = unix.Close(evfd)
		_ = unix.Close(epfd)
		return nil, fmt.Errorf("epoll_ctl eventfd: %w", err)
	}

	go p.loop()
	return p, nil
}


// Konsisten memakai 32-bit atas dari gen (gen32) di kedua sisi (pack dan getEntry).
func packFDGen(fd int, gen uint64) uint64 {
	gen32 := uint32(gen >> 32)
	return (uint64(gen32) << 32) | uint64(uint32(fd))
}

func unpackFDGen(raw uint64) (fd int, gen32 uint32) {
	return int(uint32(raw)), uint32(raw >> 32)
}

func (p *Poller) baseEvents(wantOut bool) uint32 {
	ev := uint32(unix.EPOLLIN | unix.EPOLLRDHUP | unix.EPOLLHUP | unix.EPOLLERR | unix.EPOLLET)
	if wantOut {
		ev |= unix.EPOLLOUT
	}
	return ev
}

// Watch mendaftarkan fd ke epoll (default memantau kesiapan baca).
func (p *Poller) Watch(fd int) error {
	if fd < 0 {
		return unix.EBADF
	}
	if p.closed.Load() {
		return ErrPollerClosed
	}

	gen := p.genSeq.Add(1)
	entry := newWatchEntry(fd, gen)

	p.mu.Lock()
	if p.closed.Load() {
		p.mu.Unlock()
		return ErrPollerClosed
	}
	if _, exists := p.entries[fd]; exists {
		p.mu.Unlock()
		return fmt.Errorf("fd %d already watched", fd)
	}
	p.entries[fd] = entry
	p.mu.Unlock()

	ev := unix.EpollEvent{
		Events: p.baseEvents(false),
		Fd:     int32(fd),
		Data:   packFDGen(fd, gen),
	}
	if err := unix.EpollCtl(p.epfd, unix.EPOLL_CTL_ADD, fd, &ev); err != nil {
		p.mu.Lock()
		delete(p.entries, fd)
		p.mu.Unlock()
		return fmt.Errorf("epoll_ctl add: %w", err)
	}
	return nil
}

// Unwatch mencabut fd dari epoll. Aman dipanggil berulang dan wajib dipanggil sebelum unix.Close(fd).
func (p *Poller) Unwatch(fd int) error {
	if fd < 0 {
		return nil
	}

	p.mu.Lock()
	entry, ok := p.entries[fd]
	if ok {
		delete(p.entries, fd)
	}
	p.mu.Unlock()

	if !ok {
		return nil
	}

	entry.mu.Lock()
	entry.closed = true
	entry.mu.Unlock()
	entry.notifyErr(ErrFDClosedEv)

	err := unix.EpollCtl(p.epfd, unix.EPOLL_CTL_DEL, fd, nil)
	if err == unix.ENOENT || err == unix.EBADF {
		return nil
	}
	return err
}

// ArmWrite mengaktifkan atau menonaktifkan pemantauan EPOLLOUT untuk fd.
func (p *Poller) ArmWrite(fd int, enable bool) error {
	p.mu.RLock()
	entry, ok := p.entries[fd]
	p.mu.RUnlock()
	if !ok {
		return ErrFDNotWatched
	}

	entry.mu.Lock()
	if entry.closed {
		entry.mu.Unlock()
		return ErrFDClosedEv
	}
	entry.wantOut = enable
	gen := entry.gen
	entry.mu.Unlock()

	ev := unix.EpollEvent{
		Events: p.baseEvents(enable),
		Fd:     int32(fd),
		Data:   packFDGen(fd, gen),
	}
	if err := unix.EpollCtl(p.epfd, unix.EPOLL_CTL_MOD, fd, &ev); err != nil {
		return err
	}
	p.wakeup()
	return nil
}

// WaitReadable menunggu sampai fd siap baca atau timeout habis (timeout <= 0 berarti tanpa batas).
func (p *Poller) WaitReadable(fd int, timeout time.Duration) error {
	return p.waitEvent(fd, true, timeout)
}

// WaitWritable menunggu sampai fd siap tulis atau timeout habis (timeout <= 0 berarti tanpa batas).
func (p *Poller) WaitWritable(fd int, timeout time.Duration) error {
	return p.waitEvent(fd, false, timeout)
}

func (p *Poller) waitEvent(fd int, forRead bool, timeout time.Duration) error {
	if p.closed.Load() {
		return ErrPollerClosed
	}

	p.mu.RLock()
	entry, ok := p.entries[fd]
	p.mu.RUnlock()
	if !ok {
		return ErrFDNotWatched
	}

	var sigCh <-chan struct{}
	if forRead {
		sigCh = entry.readCh
	} else {
		sigCh = entry.writeCh
	}

	if timeout <= 0 {
		select {
		case <-sigCh:
			return nil
		case err := <-entry.errCh:
			return err
		case <-p.doneCh:
			return ErrPollerClosed
		}
	}

	timer := time.NewTimer(timeout)
	defer timer.Stop()

	select {
	case <-sigCh:
		return nil
	case err := <-entry.errCh:
		return err
	case <-p.doneCh:
		return ErrPollerClosed
	case <-timer.C:
		return ErrWaitTimeout
	}
}

func (p *Poller) Close() error {
	if !p.closed.CompareAndSwap(false, true) {
		<-p.doneCh
		return nil
	}
	p.wakeup()
	<-p.doneCh

	p.mu.Lock()
	fds := make([]int, 0, len(p.entries))
	for fd := range p.entries {
		fds = append(fds, fd)
	}
	p.mu.Unlock()

	for _, fd := range fds {
		_ = p.Unwatch(fd)
	}

	var firstErr error
	if err := unix.Close(p.evfd); err != nil && err != unix.EBADF && firstErr == nil {
		firstErr = err
	}
	if err := unix.Close(p.epfd); err != nil && err != unix.EBADF && firstErr == nil {
		firstErr = err
	}
	return firstErr
}

func (p *Poller) wakeup() {
	if p.wakeFlag.CompareAndSwap(false, true) {
		var val [8]byte
		val[0] = 1
		for {
			_, err := unix.Write(p.evfd, val[:])
			if err != unix.EINTR {
				break
			}
		}
	}
}

func (p *Poller) drainWakeup() {
	p.wakeFlag.Store(false)
	var buf [8]byte
	for {
		_, err := unix.Read(p.evfd, buf[:])
		if err == unix.EINTR {
			continue
		}
		break
	}
}

func (p *Poller) getEntry(fd int, gen32 uint32) (*watchEntry, bool) {
	p.mu.RLock()
	entry, ok := p.entries[fd]
	p.mu.RUnlock()
	if !ok {
		return nil, false
	}
	if uint32(entry.gen>>32) != gen32 {
		return nil, false
	}
	return entry, true
}

func (p *Poller) loop() {
	defer close(p.doneCh)

	events := make([]unix.EpollEvent, 256)
	for {
		n, err := unix.EpollWait(p.epfd, events, -1)
		if err != nil {
			if err == unix.EINTR {
				continue
			}
			if p.closed.Load() {
				return
			}
			continue
		}

		for i := 0; i < n; i++ {
			ev := events[i]
			if ev.Fd == int32(p.evfd) {
				p.drainWakeup()
				if p.closed.Load() {
					return
				}
				continue
			}

			fd, gen32 := unpackFDGen(ev.Data)
			entry, ok := p.getEntry(fd, gen32)
			if !ok {
				continue
			}

			if ev.Events&unix.EPOLLERR != 0 {
				soErr, gErr := unix.GetsockoptInt(fd, unix.SOL_SOCKET, unix.SO_ERROR)
				if gErr == nil && soErr != 0 {
					entry.notifyErr(unix.Errno(soErr))
				} else {
					entry.notifyErr(unix.EPIPE)
				}
				continue
			}

			if ev.Events&(unix.EPOLLIN|unix.EPOLLRDHUP|unix.EPOLLHUP) != 0 {
				entry.notifyRead()
			}

			if ev.Events&unix.EPOLLOUT != 0 {
				entry.notifyWrite()
			}
		}
	}
}
