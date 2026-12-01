package socket

import (
    "time"
	"errors"
    "golang.org/x/sys/unix"
    "github.com/StormWorld0/storm-framework/lib/roar/crs/src/packet"
)


func handleSocket(ctx *ExecutionContext) packet.ResponsePacket {
	afInt := ParseAF(ctx.Req.AF)
	sInt := ParseSockType(ctx.Req.SType)
	protoInt := ParseProtocol(ctx.Req.SProto)
	udsPath := ctx.Req.UdsPath

	if udsPath == nil {
	    fd, err := unix.Socket(afInt, sInt, protoInt)
	    if err != nil {
		    return packet.ResponsePacket{Status: "S-ERROR", Message: "Failed to create socket: " + err.Error()}
	    }
		ctx.SaveSession(fd)
		return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, 0)}
	}

	fd := udsToFD(udsPath)
	if fd == -1 {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Failed to retrieve FD from UDS"}
	}
	ctx.SaveSession(fd)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, 0)}
}


func handleBind(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.RawFD == -1 {
		return packet.ResponsePacket{Status: "S-WARN", Message: "No raw socket (FD) found. Call 'socket' primitive first."}
	}

	sockAddr, err := resolveSockAddr(ctx.Req)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: err.Error()}
	}

	if err := unix.Bind(ctx.RawFD, sockAddr); err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Bind failed: " + err.Error()}
	}

	ctx.SaveSession(ctx.RawFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.RawFD, 0)}
}


func handleListen(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.RawFD == -1 {
		return packet.ResponsePacket{Status: "S-WARN", Message: "No raw socket (FD) found for listen."}
	}

	backlog := 128
	if ctx.Req.BackLog > 0 {
		backlog = int(ctx.Req.BackLog)
	}

	if err := unix.Listen(ctx.RawFD, backlog); err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Listen failed: " + err.Error()}
	}

	ctx.SaveSession(ctx.RawFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.RawFD, 0)}
}


func handleAccept(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.RawFD == -1 {
		return packet.ResponsePacket{Status: "S-WARN", Message: "No raw socket (FD) found for accept."}
	}

	nFD, sa, err := unix.Accept(ctx.RawFD)
	if err != nil {
		if err == unix.EAGAIN || err == unix.EWOULDBLOCK {
			return packet.ResponsePacket{Status: "S-TIMEOUT", Message: "Accept timeout expired. No incoming connections."}
		}
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Accept failed: " + err.Error()}
	}

	ctx.SaveSessionCFD(nFD)
	return packet.ResponsePacket{
		Status: "SUCCESS", 
		Data: map[string]interface{}{
			"client_fd":  nFD,
			"remote_ip":  formatSockaddr(sa),
		},
	}
}


func handleConnect(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.RawFD == -1 {
		return packet.ResponsePacket{Status: "S-WARN", Message: "No raw socket (FD) found for this session. Call 'socket' primitive first."}
	}

	ctx.SaveSessionHost(ctx.Req.Host)

	sockAddr, err := resolveSockAddr(ctx.Req)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: err.Error()}
	}

	if !ctx.Status {
	    errChan := make(chan error, 1)
	    go func() {
		    errChan <- unix.Connect(ctx.RawFD, sockAddr)
	    }()

	    var timeoutChan <-chan time.Time
	    if ctx.Timeout > 0 {
		    timeoutChan = time.After(ctx.Timeout)
	    }

	    select {
	    case err := <-errChan:
		    if err != nil {
			    return packet.ResponsePacket{Status: "S-ALERT", Message: "OS Connect failed: " + err.Error()}
		    }
	    case <-timeoutChan:
		    return packet.ResponsePacket{Status: "S-ERROR", Message: "Connect timeout expired. Socket aborted."}
	    }

	    ctx.SaveSession(ctx.RawFD)
	    return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.RawFD, 0)}
    }
	
	// NON-BLOCKING BRANCH (ctx.Status == true)
	err = unix.Connect(ctx.RawFD, sockAddr)
	if err != nil {
		if err != unix.EINPROGRESS && err != unix.EAGAIN && err != unix.EWOULDBLOCK {
			return packet.ResponsePacket{Status: "S-ALERT", Message: "OS Connect failed: " + err.Error()}
		}

		poller, pErr := NewPoller()
		if pErr != nil {
			return packet.ResponsePacket{Status: "S-ERROR", Message: "Poller create failed: " + pErr.Error()}
		}
		defer func() { _ = poller.Close() }()

		if wErr := poller.Watch(ctx.RawFD); wErr != nil {
			return packet.ResponsePacket{Status: "S-ERROR", Message: "Epoll watch failed: " + wErr.Error()}
		}
		defer func() { _ = poller.Unwatch(ctx.RawFD) }()

		if aErr := poller.ArmWrite(ctx.RawFD, true); aErr != nil {
			return packet.ResponsePacket{Status: "S-ERROR", Message: "Epoll arm write failed: " + aErr.Error()}
		}

		timeout := ctx.Timeout
		if timeout <= 0 {
			timeout = 5 * time.Second
		}

		waitErr := poller.WaitWritable(ctx.RawFD, timeout)
		_ = poller.ArmWrite(ctx.RawFD, false)

		if waitErr != nil {
			if errors.Is(waitErr, ErrWaitTimeout) {
				return packet.ResponsePacket{Status: "S-ERROR", Message: "Connect timeout expired. Socket aborted."}
			}
			return packet.ResponsePacket{Status: "S-ERROR", Message: "Connect wait failed: " + waitErr.Error()}
		}

		soErr, gErr := unix.GetsockoptInt(ctx.RawFD, unix.SOL_SOCKET, unix.SO_ERROR)
		if gErr != nil {
			return packet.ResponsePacket{Status: "S-ERROR", Message: "Getsockopt SO_ERROR failed: " + gErr.Error()}
		}
		if soErr != 0 {
			return packet.ResponsePacket{Status: "S-ALERT", Message: "OS Connect failed: " + unix.Errno(soErr).Error()}
		}
	}
	ctx.SaveSession(ctx.RawFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.RawFD, 0)}
}


func handleCreate(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.Req.SessionID == "" {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "SessionID is required for connect"}
	}
	
	ctx.SaveSessionHost(ctx.Req.Host)
	
	sockAddr, err := resolveSockAddr(ctx.Req)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: err.Error()}
	}

	fd, err := unix.Socket(unix.AF_INET, unix.SOCK_STREAM, 0)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Failed to create socket: " + err.Error()}
	}
	
	errChan := make(chan error, 1)
	go func() {
		errChan <- unix.Connect(fd, sockAddr)
	}()

	var timeoutChan <-chan time.Time
	if ctx.Timeout > 0 {
		timeoutChan = time.After(ctx.Timeout)
	}

	select {
	case err := <-errChan:
		if err != nil {
			unix.Close(fd)
			return packet.ResponsePacket{Status: "S-ALERT", Message: "OS Connect failed: " + err.Error()}
		}
	case <-timeoutChan:
		unix.Close(fd)
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Connect timeout expired. Socket aborted."}
	}

	ctx.SaveSession(fd)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, 0)}
}


func handleShutdown(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.CFD == -1 {
		return packet.ResponsePacket{Status: "S-WARN", Message: "No raw socket (FD) found for shutdown."}
	}

	how := ParseHow(ctx.Req.How)
	if err := unix.Shutdown(ctx.CFD, how); err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Shutdown failed: " + err.Error()}
	}

	ctx.SaveSessionCFD(ctx.CFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.CFD, 0)}
}
