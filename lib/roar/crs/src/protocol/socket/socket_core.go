package socket

import (
    "time"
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
		_ = setFDCloExec(fd)
		ctx.SaveSession(fd)
		return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, 0)}
	}

	fd := udsToFD(udsPath)
	if fd == -1 {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Failed to retrieve FD from UDS"}
	}
	_ = setFDCloExec(fd)
	ctx.SaveSession(fd)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, 0)}
}


func handleBind(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.RawFD == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No raw socket (FD) found. Call 'socket' primitive first."}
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
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No raw socket (FD) found for listen."}
	}

	backlog := 128
	if ctx.Req.BackLog > 0 {
		backlog = ctx.Req.BackLog
	}

	if err := unix.Listen(ctx.RawFD, backlog); err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Listen failed: " + err.Error()}
	}

	ctx.SaveSession(ctx.RawFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.RawFD, 0)}
}


func handleAccept(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.RawFD == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No raw socket (FD) found for accept."}
	}

	nFD, sa, err := unix.Accept(ctx.RawFD)
	if err != nil {
		if err == unix.EAGAIN || err == unix.EWOULDBLOCK {
			return packet.ResponsePacket{Status: "S-TIMEOUT", Message: "Accept timeout expired. No incoming connections."}
		}
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Accept failed: " + err.Error()}
	}

	_ = setFDCloExec(nFD)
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
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No raw socket (FD) found for this session. Call 'socket' primitive first."}
	}

	ctx.SaveSessionHost(ctx.Req.Host)

	sockAddr, err := resolveSockAddr(ctx.Req)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: err.Error()}
	}

	if ctx.Timeout > 0 {
		tv := unix.NsecToTimeval(ctx.Timeout.Nanoseconds())
		_ = unix.SetsockoptTimeval(ctx.RawFD, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &tv)

		defer func() {
			zeroTv := unix.Timeval{Sec: 0, Usec: 0}
			_ = unix.SetsockoptTimeval(ctx.RawFD, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &zeroTv)
		}()
	}

	if err := unix.Connect(ctx.RawFD, sockAddr); err != nil {
		// Timeout on FD blocking & Timeout
		if !ctx.StatusNB && ctx.Timeout > 0 {
			if err == unix.EINPROGRESS {
				return packet.ResponsePacket{Status: "S-TIMEOUT", Message: "Connection timeout: " + err.Error()}
			}
		}
		if err == unix.ECONNREFUSED {
			return packet.ResponsePacket{Status: "S-CRE", Message: "Connection refused: " + err.Error()}
		}
		if err == unix.EINPROGRESS {
			ctx.SaveSession(ctx.RawFD)
			return packet.ResponsePacket{Status: "S-EGEB", Message: "Connection: " + err.Error()}
		}
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Connection failed: " + err.Error()}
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

	if ctx.Timeout > 0 {
		tv := unix.NsecToTimeval(ctx.Timeout.Nanoseconds())
		_ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &tv)

		defer func() {
			zeroTv := unix.Timeval{Sec: 0, Usec: 0}
			_ = unix.SetsockoptTimeval(fd, unix.SOL_SOCKET, unix.SO_SNDTIMEO, &zeroTv)
		}()
	}
	
	if err := unix.Connect(fd, sockAddr); err != nil {
		unix.Close(fd)
		// Timeout on FD blocking & Timeout
		if ctx.Timeout > 0 {
			if err == unix.EINPROGRESS {
				return packet.ResponsePacket{Status: "S-TIMEOUT", Message: "Connection timeout: " + err.Error()}
			}
		}
		if err == unix.ECONNREFUSED {
			return packet.ResponsePacket{Status: "S-CRE", Message: "Connection refused: " + err.Error()}
		}
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Connection failed: " + err.Error()}
	}
	_ = setFDCloExec(fd)
	ctx.SaveSession(fd)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, 0)}
}


func handleShutdown(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.CFD == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No raw socket (FD) found for shutdown."}
	}

	how := ParseHow(ctx.Req.How)
	if err := unix.Shutdown(ctx.CFD, how); err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Shutdown failed: " + err.Error()}
	}

	ctx.SaveSessionCFD(ctx.CFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.CFD, 0)}
}
