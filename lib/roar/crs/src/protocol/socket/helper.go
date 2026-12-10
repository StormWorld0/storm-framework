package socket

import (
	"net"
	"fmt"
	"unsafe"
	"strconv"
	"strings"
	"encoding/binary"
	"golang.org/x/sys/unix"
	"github.com/StormWorld0/storm-framework/lib/roar/crs/src/packet"
)

// Helper for resolving host/IP to unix.Sockaddr
func resolveSockAddr(req packet.RequestPacket) (unix.Sockaddr, error) {
	addr, port, err := BuildTarget(req.Host, req.Port)
	if err != nil {
		return nil, fmt.Errorf("Build target failed: %w", err)
	}

	hostStr := DerefString(addr, "")
	portStr := DerefString(port, "0")
	
	ports, _ := strconv.Atoi(portStr)
	ips, err := net.LookupIP(hostStr)
	if err != nil || len(ips) == 0 {
		return nil, fmt.Errorf("DNS Resolution failed: %s", hostStr)
	}

	afInt := ParseAF(req.AF)
	for _, ip := range ips {
		if afInt == unix.AF_INET6 {
			if ip6 := ip.To16(); ip6 != nil && ip.To4() == nil {
				var addr16 [16]byte
				copy(addr16[:], ip6)
				return &unix.SockaddrInet6{Port: ports, Addr: addr16}, nil
			}
		} else {
			if ip4 := ip.To4(); ip4 != nil {
				var addr4 [4]byte
				copy(addr4[:], ip4)
				return &unix.SockaddrInet4{Port: ports, Addr: addr4}, nil
			}
		}
	}
	return nil, fmt.Errorf("no matching IP address found for target family")
}

// --- Helper for Sendto ---
func htons(p int) uint16 {
	var b [2]byte
	binary.BigEndian.PutUint16(b[:], uint16(p))
	return *(*uint16)(unsafe.Pointer(&b[0]))
}
func parseStAddr(sa unix.Sockaddr) (addrPtr uintptr, addrLen uint32, keepAliveObj any, err error) {
	switch v := sa.(type) {
	case nil:
		return 0, 0, nil, nil
	case *unix.SockaddrInet4:
		raw := unix.RawSockaddrInet4{
			Family: unix.AF_INET,
			Port:   htons(v.Port),
			Addr:   v.Addr,
		}
		return uintptr(unsafe.Pointer(&raw)), uint32(unix.SizeofSockaddrInet4), &raw, nil
	case *unix.SockaddrInet6:
		raw := unix.RawSockaddrInet6{
			Family:   unix.AF_INET6,
			Port:     htons(v.Port),
			Addr:     v.Addr,
			Scope_id: v.ZoneId,
		}
		return uintptr(unsafe.Pointer(&raw)), uint32(unix.SizeofSockaddrInet6), &raw, nil
	default:
		return 0, 0, nil, fmt.Errorf("unsupported sockaddr type %T", sa)
	}
}


// --- Helper for Recvfrom ---
func ntohs(p uint16) int {
	var b [2]byte
	binary.NativeEndian.PutUint16(b[:], p)
	return int(binary.BigEndian.Uint16(b[:]))
}
func parseRfAddr(raw *unix.RawSockaddrAny, addrLen uint32) (unix.Sockaddr, error) {
	if addrLen == 0 {
		return nil, nil
	}

	switch raw.Addr.Family {
	case unix.AF_INET:
		if addrLen < uint32(unix.SizeofSockaddrInet4) {
			return nil, fmt.Errorf("short sockaddr_in length: %d", addrLen)
		}
		raw4 := (*unix.RawSockaddrInet4)(unsafe.Pointer(raw))
		return &unix.SockaddrInet4{
			Port: ntohs(raw4.Port),
			Addr: raw4.Addr,
		}, nil
	case unix.AF_INET6:
		if addrLen < uint32(unix.SizeofSockaddrInet6) {
			return nil, fmt.Errorf("short sockaddr_in6 length: %d", addrLen)
		}
		raw6 := (*unix.RawSockaddrInet6)(unsafe.Pointer(raw))
		return &unix.SockaddrInet6{
			Port:   ntohs(raw6.Port),
			Addr:   raw6.Addr,
			ZoneId: raw6.Scope_id,
		}, nil
	default:
		return nil, fmt.Errorf("unsupported received address family: %d", raw.Addr.Family)
	}
}


// Retrieving FD via Unix Domain Socket
func udsToFD(udsPath *string) int {
	if !strings.HasPrefix(*udsPath, "@") {
		return -1
	}

	// Abstract namespace in Linux begins with a null byte ('\x00')
	addr := &unix.SockaddrUnix{Name: "\x00" + (*udsPath)[1:]}

	fd, err := unix.Socket(unix.AF_UNIX, unix.SOCK_STREAM, 0)
	if err != nil {
		return -1
	}
	defer unix.Close(fd)
	
	err = unix.Connect(fd, addr)
	if err != nil {
		return -1
	}

	fdSize := int(unsafe.Sizeof(int(0)))
	oob := make([]byte, unix.CmsgSpace(fdSize))
	payload := make([]byte, 1)

	var oobn int
	for {
		_, oobn, _, _, err = unix.Recvmsg(fd, payload, oob, unix.MSG_CMSG_CLOEXEC)
		if err == unix.EINTR {
			continue
		}
		break
	}
	if err != nil || oobn == 0 {
		return -1
	}

	msgs, err := unix.ParseSocketControlMessage(oob[:oobn])
	if err != nil {
		return -1
	}

	for _, msg := range msgs {
		if msg.Header.Level != unix.SOL_SOCKET || msg.Header.Type != unix.SCM_RIGHTS {
			continue
		}
		fds, err := unix.ParseUnixRights(&msg)
		if err != nil || len(fds) == 0 {
			return -1
		}
		for _, extra := range fds[1:] {
			_ = unix.Close(extra)
		}
		iFD := fds[0]
		flags, err := unix.FcntlInt(uintptr(iFD), unix.F_GETFD, 0)
		if err == nil {
			_, _ = unix.FcntlInt(uintptr(iFD), unix.F_SETFD, flags|unix.FD_CLOEXEC)
		}
		// Signals for Python🐉
		_ = unix.Shutdown(fd, unix.SHUT_WR)
		return iFD
	}
	return -1
}

// Set CLOEXEC on FD so that it is automatically closed when there is an exec process
func setFDCloeExec(fd int) (error) {
	flags, err := unix.FcntlInt(uintptr(fd), unix.F_GETFD, 0)
	if err == nil {
		_, _ = unix.FcntlInt(uintptr(fd), unix.F_SETFD, flags|unix.FD_CLOEXEC)
		return nil
	}
	return err
}

// Check FD status Blocking or Nonblocking
func checkStatusFD(fd int) (bool, error) {
	if fd < 0 {
		return false, unix.EBADF
	}
	fl, err := unix.FcntlInt(uintptr(fd), unix.F_GETFL, 0)
	if err != nil {
		return false, err
	}
	return (fl & unix.O_NONBLOCK) != 0, nil
}
