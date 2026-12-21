package socket

import (
	"os"
	"fmt"
	"net"
	"sync"
	"time"
	"math"
	"unsafe"
	"runtime"
	"golang.org/x/sys/unix"
)

var bufferPool = sync.Pool{
	New: func() interface{} {
		b := make([]byte, 4096)
		return &b
	},
}

// ReleaseBuffer returns the buffer to the memory pool.
func ReleaseBuffer(bufPtr *[]byte) {
	if bufPtr != nil {
		bufferPool.Put(bufPtr)
	}
}

// --- READ/WRITE net.conn ---

func ExecuteWrite(conn net.Conn, buf []byte, timeout time.Duration) (int, error) {
	if buf == nil {
		return -1, nil
	}

	if timeout > 0 {
	    _ = conn.SetWriteDeadline(time.Now().Add(timeout))
	    defer conn.SetWriteDeadline(time.Time{})
	}
	
	n, err := conn.Write(buf)
	return n, err
}

func ExecuteRead(conn net.Conn, readSize int, timeout time.Duration) ([]byte, int, *[]byte, error) {
	if readSize <= 0 {
		readSize = 4096
	}

	var buffer []byte
	var bufPtr *[]byte

	if readSize == 4096 {
		bufPtr = bufferPool.Get().(*[]byte)
		buffer = *bufPtr
	} else {
		buffer = make([]byte, readSize)
	}

	if timeout > 0 {
	    _ = conn.SetReadDeadline(time.Now().Add(timeout))
	    defer conn.SetReadDeadline(time.Time{})
    }
	
	n, err := conn.Read(buffer)
	return buffer, n, bufPtr, err
}


// --- READ/WRITE RawFD ---

func ExecuteSendSyscall6(fd int, buf []byte, timeout time.Duration, flags int) (int, error) {
	if buf == nil {
		return -1, nil
	}

	if timeout > 0 {
		tv := unix.NsecToTimeval(timeout.Nanoseconds())
		_ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &tv)

		defer func() {
			zeroTv := unix.Timeval{Sec: 0, Usec: 0}
		    _ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &zeroTv)
		}()
	}

	var bufPtr unsafe.Pointer
	if len(buf) > 0 {
		bufPtr = unsafe.Pointer(&buf[0])
	}
	
	r1, _, e1 := unix.Syscall6(unix.SYS_SENDTO, uintptr(fd), uintptr(bufPtr), 
								uintptr(len(buf)), uintptr(flags), 0, 0)
	if e1 != 0 { 
		return 0, e1 
	}
	if len(buf) > 0 {
		runtime.KeepAlive(buf) 
	}
	return int(r1), nil
}

func ExecuteSendAllSyscall6(fd int, buf []byte, timeout time.Duration, flags int) (int, error) {
	if buf == nil {
		return -1, nil
	}

	if timeout > 0 {
		tv := unix.NsecToTimeval(timeout.Nanoseconds())
		_ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &tv)

		defer func() {
			zeroTv := unix.Timeval{Sec: 0, Usec: 0}
		    _ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &zeroTv)
		}()
	}

	n := 0
	for n < len(buf) {
		var p0 unsafe.Pointer
		if len(buf[n:]) > 0 {
			p0 = unsafe.Pointer(&buf[n:][0])
		}
	    r1, _, e1 := unix.Syscall6(unix.SYS_SENDTO, uintptr(fd), uintptr(p0), 
								   uintptr(len(buf[n:])), uintptr(flags), 0, 0)
		if e1 != 0 {
			if e1 == unix.EINTR {
				continue
			}
			return 0, e1
		}
		n += int(r1)
	}
	return n, nil
}

func ExecuteSendFile(outfd int, file string, offset int64, count int64, timeout time.Duration) (int, error) {
	if file == "" {
		return 0, nil
	}

	f, err := os.Open(file)
	if err != nil {
		return 0, err
	}
	defer f.Close()

	md, err := f.Stat()
	if err != nil {
		return 0, err
	}
	fSize := md.Size() // int64

	if timeout > 0 {
		tv := unix.NsecToTimeval(timeout.Nanoseconds())
		_ = unix.SetsockoptTimeval(outfd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &tv)

		defer func() {
			zeroTv := unix.Timeval{Sec: 0, Usec: 0}
		    _ = unix.SetsockoptTimeval(outfd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &zeroTv)
		}()
	}

	if offset < 0 || offset >= fSize || count < 0 {
    	return 0, nil
    }

	fEnd := fSize
	if count > 0 {
		if offset > math.MaxInt64-count {
			return 0, fmt.Errorf("offset + count overflow")
		}
		if offset+count < fEnd {
			fEnd = offset + count
		}
	}

	const maxChunk int64 = 1024 * 1024 * 1024 // 1GiB Max
	var total int = 0
	for offset < fEnd {
		chunk := fEnd - offset
		if chunk > maxChunk {
			chunk = maxChunk
		}
		
	    n1, e0 := unix.Sendfile(outfd, int(f.Fd()), &offset, int(chunk))
		if e0 != nil {
			if e0 == unix.EINTR {
				continue
			}
			return 0, e0
		}
		total += int(n1)
	}
	return total, nil
}


func ExecuteSendToSyscall6(fd int, buf []byte, sa unix.Sockaddr, timeout time.Duration, flags int) (int, error) {
	if buf == nil {
		return -1, nil
	}

	if timeout > 0 {
		tv := unix.NsecToTimeval(timeout.Nanoseconds())
		_ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &tv)

		defer func() {
			zeroTv := unix.Timeval{Sec: 0, Usec: 0}
			_ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &zeroTv)
		}()
	}

	addrPtr, addrLen, keepAddr, err := parseStAddr(sa)
	if err != nil {
		return 0, err
	}
	var bufPtr unsafe.Pointer
	if len(buf) > 0 {
		bufPtr = unsafe.Pointer(&buf[0])
	}
	var lenPtr uint32
	if addrLen != 0 {
		lenPtr = addrLen
	}

	r1, _, e1 := unix.Syscall6(unix.SYS_SENDTO, uintptr(fd), uintptr(bufPtr),
							   uintptr(len(buf)), uintptr(flags), uintptr(addrPtr), uintptr(lenPtr))

	if len(buf) > 0 {
		runtime.KeepAlive(buf)
	}
	if keepAddr != nil {
		runtime.KeepAlive(keepAddr)
	}
	if e1 != 0 {
		return 0, e1
	}
	return int(r1), nil
}


func ExecuteRecvFromSyscall6(fd int, readSize int, timeout time.Duration, flag int) ([]byte, int, unix.Sockaddr, *[]byte, error) {
	if readSize <= 0 {
		readSize = 4096
	}

	var buffer []byte
	var bufPtr *[]byte

	if readSize == 4096 {
		bufPtr = bufferPool.Get().(*[]byte)
		buffer = *bufPtr
		if cap(buffer) < 4096 {
			buffer = make([]byte, 4096)
			*bufPtr = buffer
		} else {
			buffer = buffer[:4096]
		}
	} else {
		buffer = make([]byte, readSize)
	}

	if timeout > 0 {
		tv := unix.NsecToTimeval(timeout.Nanoseconds())
		_ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_RCVTIMEO, &tv)

		defer func() {
			zeroTv := unix.Timeval{Sec: 0, Usec: 0}
			_ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_RCVTIMEO, &zeroTv)
		}()
	}

	var bufAddr unsafe.Pointer
	if len(buffer) > 0 {
		bufAddr = unsafe.Pointer(&buffer[0])
	}

	var raw unix.RawSockaddrAny
	addrLen := uint32(unsafe.Sizeof(raw))
	addrPtr := unsafe.Pointer(&raw)
	lenPtr := unsafe.Pointer(&addrLen)

	r1, _, e1 := unix.Syscall6(unix.SYS_RECVFROM, uintptr(fd), uintptr(bufAddr),
							   uintptr(len(buffer)), uintptr(flag), uintptr(addrPtr), uintptr(lenPtr))

	if len(buffer) > 0 {
		runtime.KeepAlive(buffer)
	}
	runtime.KeepAlive(&raw)
	runtime.KeepAlive(&addrLen)

	if e1 != 0 {
		return buffer, 0, nil, bufPtr, e1
	}

	n := int(r1)
	sa, err := parseRfAddr(&raw, addrLen)
	if err != nil {
		return buffer, n, nil, bufPtr, err
	}
	return buffer, n, sa, bufPtr, nil
}

