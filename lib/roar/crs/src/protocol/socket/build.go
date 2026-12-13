package socket

import (
	"net"
	"fmt"
	"time"
	"net/url"
	"strconv"
	"strings"
	"golang.org/x/sys/unix"
)

func BuildTarget(host *string, port *int) (*string, *int, error) {
	if host == nil {
		return nil, nil, fmt.Errorf("Host pointer cannot be nil")
	}
	
	rawHost := strings.TrimSpace(*host)
	if rawHost == "" {
		return nil, nil, fmt.Errorf("Host cannot be empty")
	}

	// Tangani Unix Domain Socket secara eksplisit
	if strings.HasPrefix(rawHost, "unix://") || 
	   strings.HasPrefix(rawHost, "/") || 
	   strings.HasPrefix(rawHost, "./") || 
	   strings.HasPrefix(rawHost, "../") {
	 cleanPath := strings.TrimPrefix(rawHost, "unix://")
	 return &cleanPath, nil, nil
	}
	
	// Normalisasi target untuk url.Parse
	parseTarget := rawHost
	if !strings.Contains(parseTarget, "://") {
		// Deteksi apakah ini alamat IPv6 mentah (memiliki > 1 titik dua dan belum dibungkus '[' ')')
		if strings.Count(parseTarget, ":") > 1 && !strings.HasPrefix(parseTarget, "[") {
			parseTarget = "tcp://[" + parseTarget + "]"
		} else {
			parseTarget = "tcp://" + parseTarget
		}
	}

	u, err := url.Parse(parseTarget)
	if err != nil {
		return nil, nil, fmt.Errorf("invalid target format: %w", err)
	}

	hostOnly := u.Hostname()
	if hostOnly == "" {
		return nil, nil, fmt.Errorf("failed to extract host from target")
	}

	var finalPort *int
	if port != nil {
		// Priority 1: Ambil dari req.Port
		finalPort = port
	} else if u.Port() != "" {
		// Priority 2: Port dari string URI
		if p, parseErr := strconv.Atoi(u.Port()); parseErr == nil {
			finalPort = &p
		}
	}

	// Validasi Range Port HANYA jika port memang didefinisikan
	if finalPort != nil {
		if *finalPort < 0 || *finalPort > 65535 {
			return nil, nil, fmt.Errorf("port out of valid range (0-65535): %d", *finalPort)
		}
		return &hostOnly, finalPort, nil
	}
	return &hostOnly, nil, nil
}

// Deref returns the value of the pointer, or defaultValue if pointer is nil.
func DerefString[T any](ptr *T, defaultValue string) string {
	if ptr == nil {
		return defaultValue
	}

	switch v := any(*ptr).(type) {
	case nil:
		return defaultValue
	case string:
		return v
	case []byte:
		return string(v)
	case int:
		return strconv.Itoa(v)
	case int8:
		return strconv.FormatInt(int64(v), 10)
	case int16:
		return strconv.FormatInt(int64(v), 10)
	case int32:
		return strconv.FormatInt(int64(v), 10)
	case int64:
		return strconv.FormatInt(v, 10)
	case uint:
		return strconv.FormatUint(uint64(v), 10)
	case uint8:
		return strconv.FormatUint(uint64(v), 10)
	case uint16:
		return strconv.FormatUint(uint64(v), 10)
	case uint32:
		return strconv.FormatUint(uint64(v), 10)
	case uint64:
		return strconv.FormatUint(v, 10)
	case float32:
		return strconv.FormatFloat(float64(v), 'f', -1, 32)
	case float64:
		return strconv.FormatFloat(v, 'f', -1, 64)
	default:
		return defaultValue
	}
}

func DerefInt[T any](ptr *T, defaultValue int) int {
	valStr := DerefString(ptr, "")
	if valStr != "" {
		if err := strconv.Atoi(valStr); err == nil {
			return defaultValue
		}
	}
	return defaultValue
}


// Build UDS Path File-Decriptor
func BuildUdsPath(ifd int, name string) (string, error) {
	if ifd < 0 {
		return "", fmt.Errorf("invalid file descriptor: %d", ifd)
	}
	if !strings.HasPrefix(name, "@") {
		return "", fmt.Errorf("failed to continue, detected uds not @")
	}

	// Abstract namespaces in Linux start with the byte '\x00' (not the '@' character).
	abstractName := "\x00" + strings.TrimPrefix(name, "@")

	fd, err := unix.Socket(unix.AF_UNIX, unix.SOCK_STREAM|unix.SOCK_CLOEXEC, 0)
	if err != nil {
		return "", err
	}
	if err := unix.SetNonblock(fd, true); err != nil {
		_ = unix.Close(fd)
		return "", err
	}

	addr := &unix.SockaddrUnix{Name: abstractName}
	if err := unix.Bind(fd, addr); err != nil {
		_ = unix.Close(fd)
		return "", fmt.Errorf("failed to bind on UDS: %w", err)
	}
	if err := unix.Listen(fd, 1); err != nil {
		_ = unix.Close(fd)
		return "", fmt.Errorf("failed to listen on UDS: %w", err)
	}

	go func() {
		defer unix.Close(fd)

		deadline := time.Now().Add(3 * time.Second)
		pollFDs := []unix.PollFd{{Fd: int32(fd), Events: unix.POLLIN}}

		var cfd int
		for {
			remMs := int(time.Until(deadline).Milliseconds())
			if remMs <= 0 {
				return
			}
			n, pollErr := unix.Poll(pollFDs, remMs)
			if pollErr == unix.EINTR {
				continue
			}
			if pollErr != nil || n == 0 {
				return
			}

			cfd, _, err = unix.Accept(fd)
			if err == unix.EAGAIN || err == unix.EWOULDBLOCK || err == unix.EINTR {
				continue
			}
			if err != nil {
				return
			}
			break
		}
		defer unix.Close(cfd)

		rem := time.Until(deadline)
		if rem <= 0 {
			rem = time.Second
		}
		tv := unix.NsecToTimeval(rem.Nanoseconds())
		_ = unix.SetsockoptTimeval(cfd, unix.SOL_SOCKET, unix.SO_RCVTIMEO, &tv)

		rights := unix.UnixRights(ifd)
		if err := unix.Sendmsg(cfd, []byte("F"), rights, nil, 0); err != nil {
			return
		}

		buf := make([]byte, 1)
		for {
			// Receive FIN from Python🐉
			n, readErr := unix.Read(cfd, buf)
			if readErr == unix.EINTR {
				continue
			}
			if n >= 0 || readErr != nil {
				return
			}
		}
	}()
	return name, nil
}

// helper to convert unix.Sockaddr to IP:Port string
func formatSockaddr(sa unix.Sockaddr) string {
	switch v := sa.(type) {
	case *unix.SockaddrInet4:
		ip := net.IP(v.Addr[:])
		return net.JoinHostPort(ip.String(), strconv.Itoa(v.Port))
	case *unix.SockaddrInet6:
		ip := net.IP(v.Addr[:])
		return net.JoinHostPort(ip.String(), strconv.Itoa(v.Port))
	case *unix.SockaddrUnix:
		return v.Name
	}
	return ""
}
