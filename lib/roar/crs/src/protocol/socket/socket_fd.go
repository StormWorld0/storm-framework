package socket

import (
    "fmt"
	"syscall"
	"golang.org/x/sys/unix"
    "github.com/StormWorld0/storm-framework/lib/roar/crs/src/packet"
)

func handleFileno(ctx *ExecutionContext) packet.ResponsePacket {
    var intFD int = -1
	if ctx.RawFD != -1 {         // FD Socket
	    intFD = ctx.RawFD
    } else if ctx.Conn != nil {  // FD net.Conn / tls.UConn
		if sc, ok := ctx.Conn.(interface{ SyscallConn() (syscall.RawConn, error) }); ok {
			raw, err := sc.SyscallConn()
			if err != nil {
				return packet.ResponsePacket{Status: "S-ERROR", Message: "Failed to get SyscallConn: " + err.Error()}
			}
			err = raw.Control(func(fd uintptr) {
				intFD = int(fd)
			})
			if err != nil {
				return packet.ResponsePacket{Status: "S-ERROR", Message: "FD Control failed: " + err.Error()}
			}
		}
	}
	
	if intFD == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No raw socket (FD) found. Call 'socket' first."}
    }
    
    name := fmt.Sprintf("@socket_fd_%s", ctx.Req.MsgID)
	udsPath, err := BuildUdsPath(intFD, name)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Fileno failed: " + err.Error()}
    }

	if ctx.RawFD != -1 {
        ctx.SaveSession(ctx.RawFD)
	} else if ctx.Conn != nil {
		ctx.SaveSession(ctx.Conn)
	}
    return packet.ResponsePacket{Status: "SUCCESS", Data: map[string]interface{}{"socket_uds": udsPath}}
}

func handleFilenoClt(ctx *ExecutionContext) packet.ResponsePacket {
    if ctx.CFD == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No client socket (FD) found. Call 'accept' first."}
    }
    
    name := fmt.Sprintf("@client_fd_%s", ctx.Req.MsgID)
	udsPath, err := BuildUdsPath(ctx.CFD, name)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "FilenoClt failed: " + err.Error()}
    }
    
    ctx.SaveSessionCFD(ctx.CFD)
    return packet.ResponsePacket{Status: "SUCCESS", Data: map[string]interface{}{"client_uds": udsPath}}
}



func handleSetBlocking(ctx *ExecutionContext) packet.ResponsePacket {
	if ctx.RawFD == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "No client socket (FD) found. Call 'accept' first."}
	}
	fl, err := unix.FcntlInt(uintptr(ctx.RawFD), unix.F_GETFL, 0)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: err.Error()}
	}
	var next int
	if ctx.Req.Flag {
		next = fl | unix.O_NONBLOCK
	} else {
		next = fl &^ unix.O_NONBLOCK
	}
	if next == fl {
		ctx.SaveSession(ctx.RawFD)
		return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.RawFD, 0)}
	}
	_, err = unix.FcntlInt(uintptr(ctx.RawFD), unix.F_SETFL, next)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Setblocking failed: " + err.Error()}
	}
	ctx.SaveSession(ctx.RawFD)
	return packet.ResponsePacket{Status: "SUCCESS", Data: ctx.GenerateMetadataFD(ctx.RawFD, 0)}
}

func handleGetBlocking(ctx *ExecutionContext) packet.ResponsePacket {
	var sFD int = -1
	if ctx.RawFD != -1 {
		sFD = ctx.RawFD
	} else if ctx.Conn != nil {
		if sc, ok := ctx.Conn.(interface{ SyscallConn() (syscall.RawConn, error) }); ok {
			raw, err := sc.SyscallConn()
			if err != nil {
				return packet.ResponsePacket{Status: "S-ERROR", Message: "Failed to get SyscallConn: " + err.Error()}
			}
			err = raw.Control(func(fd uintptr) {
				sFD = int(fd)
			})
			if err != nil {
				return packet.ResponsePacket{Status: "S-ERROR", Message: "FD Control failed: " + err.Error()}
			}
		}
	}
	if sFD == -1 {
		return packet.ResponsePacket{Status: "S-VALERR", Message: "There is no FD available to check blocking status"}
	}
	
	fl, err := unix.FcntlInt(uintptr(sFD), unix.F_GETFL, 0)
    if err != nil {
        return packet.ResponsePacket{Status: "S-ERROR", Message: err.Error()}
    }
	
	var status bool
	isBlock := (fl & unix.O_NONBLOCK) == 0
	if isBlock {
		status = true
	} else {
		status = false
	}
	if ctx.RawFD != -1 {
		ctx.SaveSession(ctx.RawFD)
	} else if ctx.Conn != nil {
	    ctx.SaveSession(ctx.Conn)
	}
	return packet.ResponsePacket{Status: "SUCCESS", Data: map[string]interface{}{"status-fd": status}}
}
