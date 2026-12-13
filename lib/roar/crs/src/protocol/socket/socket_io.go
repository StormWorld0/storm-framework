package socket

import (
    "io"
    "encoding/base64"
    "golang.org/x/sys/unix"
    "github.com/StormWorld0/storm-framework/lib/roar/crs/src/packet"
)


func handleSendAll(ctx *ExecutionContext) packet.ResponsePacket {
	fd := ctx.RawFD
	if ctx.CFD != -1 {
		fd = ctx.CFD
	}
	
	if fd != -1 {
		flag := ParseFlags(ctx.Req.Flags)
		n, err := ExecuteSendAllSyscall6(fd, ctx.Req.Data, ctx.Timeout, flag)
		if err != nil {
		    ctx.SaveSession(ctx.RawFD)
		    if err == unix.EAGAIN || err == unix.EWOULDBLOCK {
				// Error timeout && blocking (EAGAIN / EWOULDBLOCK)
				if !ctx.StatusNB && ctx.Timeout > 0 {
		    	    return packet.ResponsePacket{
			    	    Status:  "S-TIMEOUT",
				        Message: "SendAll failed: " + err.Error(),
				        Data:    ctx.GenerateMetadataFD(fd, 0),
		    	    }
				}
				return packet.ResponsePacket{Status: "S-EGEB", Message: err.Error()}
	    	}
	    	return packet.ResponsePacket{Status: "S-ERROR", Message: "SendAll failed: " + err.Error()}
    	}
		if n == -1 {
		    return packet.ResponsePacket{Status: "S-NVALID", Message: "Buffer not sent because it is nil"}
		}
	    ctx.SaveSession(ctx.RawFD)
	    return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, n)}
	}

	if ctx.Conn == nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Socket connection has not been created"}
	}

	n, err := ExecuteWrite(ctx.Conn, ctx.Req.Data, ctx.Timeout)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "SendAll failed: " + err.Error()}
	}
	if n == -1 {
		return packet.ResponsePacket{Status: "S-NVALID", Message: "Buffer not sent because it is nil"}
	}
	ctx.SaveSession(ctx.Conn)
    return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadata(n)}
}


func handleSendFile(ctx *ExecutionContext) packet.ResponsePacket {
	ofd := ctx.RawFD
	if ctx.CFD != -1 {
		ofd = ctx.CFD
	}
	
	if ofd == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No socket (FD) found for sendfile."}
	}
	
	file := ctx.Req.File
	offset := ctx.Req.Offset
	count := ctx.Req.Count
	time := ctx.Timeout

	n, err := ExecuteSendFile(ofd, file, int64(offset), int64(count), time)
	if err != nil {
		ctx.SaveSession(ctx.RawFD)
		if err == unix.EAGAIN || err == unix.EWOULDBLOCK {
			// Error timeout && blocking (EAGAIN / EWOULDBLOCK)
			if !ctx.StatusNB && ctx.Timeout > 0 {
		        return packet.ResponsePacket{
			        Status:  "S-TIMEOUT",
				    Message: "Sendfile failed: " + err.Error(),
				    Data:    ctx.GenerateMetadataFD(ctx.CFD, 0),
		        }
			}
			return packet.ResponsePacket{Status: "S-EGEB", Message: err.Error()}
	    }
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Sendfile failed: " + err.Error()}
	}
	ctx.SaveSession(ctx.RawFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.CFD, n)}
}


func handleSend(ctx *ExecutionContext) packet.ResponsePacket {
	fd := ctx.RawFD
	if ctx.CFD != -1 {
		fd = ctx.CFD
	}
	
	if fd != -1 {
		flag := ParseFlags(ctx.Req.Flags)
		n, err := ExecuteSendSyscall6(fd, ctx.Req.Data, ctx.Timeout, flag)
		if err != nil {
			ctx.SaveSession(ctx.RawFD)
		    if err == unix.EAGAIN || err == unix.EWOULDBLOCK {
				// Error timeout && blocking (EAGAIN / EWOULDBLOCK)
				if !ctx.StatusNB && ctx.Timeout > 0 {
			        return packet.ResponsePacket{
				        Status:  "S-TIMEOUT",
				        Message: "Send failed: " + err.Error(),
				        Data:    ctx.GenerateMetadataFD(fd, 0),
			        }
				}
				return packet.ResponsePacket{Status: "S-EGEB", Message: err.Error()}
		    }
			return packet.ResponsePacket{Status: "S-ERROR", Message: "Send failed: " + err.Error()}
		}
		if n == -1 {
		    return packet.ResponsePacket{Status: "S-NVALID", Message: "Buffer not sent because it is nil"}
		}
		ctx.SaveSession(ctx.RawFD)
		return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, n)}
    }

	if ctx.Conn == nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Socket connection has not been created"}
	}

	n, err := ExecuteWrite(ctx.Conn, ctx.Req.Data, ctx.Timeout)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Send failed: " + err.Error()}
	}
	if n == -1 {
		return packet.ResponsePacket{Status: "S-NVALID", Message: "Buffer not sent because it is nil"}
	}
	ctx.SaveSession(ctx.Conn)
    return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadata(n)}	
}


func handleRecv(ctx *ExecutionContext) packet.ResponsePacket {
	fd := ctx.RawFD
	if ctx.CFD != -1 {
		fd = ctx.CFD
	}
	
    if fd != -1 {
		flag := ParseFlags(ctx.Req.Flags)
		buffer, n, _, bufPtr, err := ExecuteRecvFromSyscall6(fd, ctx.Req.Buffer, ctx.Timeout, flag)
	    defer ReleaseBuffer(bufPtr)

		if err != nil {
			ctx.SaveSession(ctx.RawFD)
		    if err == unix.EAGAIN || err == unix.EWOULDBLOCK {
				// Error timeout && blocking (EAGAIN / EWOULDBLOCK)
				if !ctx.StatusNB && ctx.Timeout > 0 {
			        return packet.ResponsePacket{
				        Status:  "S-TIMEOUT",
				        Message: "Recv failed: " + err.Error(),
				        Data:    ctx.GenerateMetadataFD(fd, 0),
			        }
				}
				return packet.ResponsePacket{Status: "S-EGEB", Message: err.Error()}
		    }
			return packet.ResponsePacket{Status: "S-ERROR", Message: "Recv failed: " + err.Error()}
		}

		if n == 0 {
		    return packet.ResponsePacket{Status: "S-EOF", Message: "EOF Recv"}
	    }
		
		ctx.SaveSession(ctx.RawFD)
	    meta := ctx.GenerateMetadataFD(fd, n)
	    meta["raw_bytes"] = base64.StdEncoding.EncodeToString(buffer[:n])
    	return packet.ResponsePacket{Status: "SUCCESS", Data: meta}
	}

	if ctx.Conn == nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Socket connection has not been created"}
	}
	
	buffer, n, bufPtr, err := ExecuteRead(ctx.Conn, ctx.Req.Buffer, ctx.Timeout)
	defer ReleaseBuffer(bufPtr)
	
	if err != nil && err != io.EOF {
		if n == 0 {
			ctx.SaveSession(ctx.Conn)
			return packet.ResponsePacket{
				Status:  "S-TIMEOUT",
				Message: "Recv failed: " + err.Error(),
				Data:    ctx.GenerateMetadata(0),
			}
		}
	}
	
	if err == io.EOF {
		return packet.ResponsePacket{Status: "S-EOF", Message: "EOF Recv: " + err.Error()}
	}

	ctx.SaveSession(ctx.Conn)
	meta := ctx.GenerateMetadata(n)
	meta["raw_bytes"] = base64.StdEncoding.EncodeToString(buffer[:n])
	return packet.ResponsePacket{Status: "SUCCESS", Data: meta}
}


func handleSendTo(ctx *ExecutionContext) packet.ResponsePacket {
	fd := ctx.RawFD
	if ctx.CFD != -1 {
		fd = ctx.CFD
	}
	
	if fd == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No raw socket (FD) found for sendto."}
	}

	sockAddr, err := resolveSockAddr(ctx.Req)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "ResolveSockAddr: " + err.Error()}
	}

	flag := ParseFlags(ctx.Req.Flags)
	n, err := ExecuteSendToSyscall6(fd, ctx.Req.Data, sockAddr, ctx.Timeout, flag)
	if err != nil {
		ctx.SaveSession(ctx.RawFD)
		if err == unix.EAGAIN || err == unix.EWOULDBLOCK {
			// Error timeout && blocking (EAGAIN / EWOULDBLOCK)
			if !ctx.StatusNB && ctx.Timeout > 0 {
			    return packet.ResponsePacket{
				    Status:  "S-TIMEOUT",
				    Message: "Sendto failed: " + err.Error(),
				    Data:    ctx.GenerateMetadataFD(fd, 0),
		        }
			}
			return packet.ResponsePacket{Status: "S-EGEB", Message: err.Error()}
		}
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Sendto failed: " + err.Error()}
	}
	if n == -1 {
		return packet.ResponsePacket{Status: "S-NVALID", Message: "Buffer not sent because it is nil"}
	}
	ctx.SaveSession(ctx.RawFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(fd, n)}
}


func handleRecvFrom(ctx *ExecutionContext) packet.ResponsePacket {
	fd := ctx.RawFD
	if ctx.CFD != -1 {
		fd = ctx.CFD
	}
	
	if fd == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No raw socket (FD) found for recvfrom."}
	}

	flag := ParseFlags(ctx.Req.Flags)
	
	buffer, n, sa, bufPtr, err := ExecuteRecvFromSyscall6(fd, ctx.Req.Buffer, ctx.Timeout, flag)
	defer ReleaseBuffer(bufPtr)
	
	if err != nil {
		ctx.SaveSession(ctx.RawFD)
		if err == unix.EAGAIN || err == unix.EWOULDBLOCK {
			// Error timeout && blocking (EAGAIN / EWOULDBLOCK)
			if !ctx.StatusNB && ctx.Timeout > 0 {
		        return packet.ResponsePacket{
			        Status:  "S-TIMEOUT",
			        Message: "Recvfrom Failed: " + err.Error(),
			        Data:    ctx.GenerateMetadataFD(fd, 0),
		        }
			}
			return packet.ResponsePacket{Status: "S-EGEB", Message: err.Error()}
		}
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Recvfrom failed: " + err.Error()}
	}

	if n == 0 {
		return packet.ResponsePacket{Status: "S-EOF", Message: "EOF Recvfrom"}
	}

	ctx.SaveSession(ctx.RawFD)
	meta := ctx.GenerateMetadataFD(fd, n)
	meta["raw_bytes"] = base64.StdEncoding.EncodeToString(buffer[:n])
	meta["remote_ip"] = formatSockaddr(sa)
	return packet.ResponsePacket{Status: "SUCCESS", Data: meta}
}
