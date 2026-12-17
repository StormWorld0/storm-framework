package socket

import (
	"os"
	"time"
	"bytes"
	"golang.org/x/sys/unix"
	"github.com/StormWorld0/storm-framework/lib/roar/crs/src/packet"
)

func handleGetAddrInfo(ctx *ExecutionContext) packet.ResponsePacket {
	r1, c1, e1 := getAddrInfo(ctx)
	if e1 != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: e1.Error()}
	}
	
	return packet.ResponsePacket{
		Status: "SUCCESS",
		Data: map[string]interface{}{
			"results": r1,
			"count":   c1,
			"rtt_ms":  time.Since(ctx.StartTime).Milliseconds(),
		},
	}
}


func handleGetNameInfo(ctx *ExecutionContext) packet.ResponsePacket {
	host, serv, err := getNameInfo(ctx)
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: err.Error()}
	}
	
	return packet.ResponsePacket{
		Status: "SUCCESS",
		Data: map[string]interface{}{
			"host":    host,
			"service": serv,
			"rtt_ms":  time.Since(ctx.StartTime).Milliseconds(),
		},
	}
}


// Helper to convert [65]byte array to clean string without null-terminator
func charsToString(ca []byte) string {
	n := bytes.IndexByte(ca, 0)
	if n == -1 {
		return string(ca)
	}
	return string(ca[:n])
}
func handleGetUName(ctx *ExecutionContext) packet.ResponsePacket {
	var uts unix.Utsname

	// Calling the Uname syscall
	if err := unix.Uname(&uts); err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Failed to fetch uname info: " + err.Error()}
	}
	
	return packet.ResponsePacket{
		Status: "SUCCESS",
		Data: map[string]interface{}{
			"sysname":  charsToString(uts.Sysname[:]),
			"nodename": charsToString(uts.Nodename[:]),
			"release":  charsToString(uts.Release[:]),
			"version":  charsToString(uts.Version[:]),
			"machine":  charsToString(uts.Machine[:]),
		},
	}
}

func handleGetHostName(ctx *ExecutionContext) packet.ResponsePacket {
	host, err := os.Hostname()
	if err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Failed to gethostname: " + err.Error()}
	}
	return packet.ResponsePacket{Status: "SUCCESS", Data: map[string]interface{}{"hostname": host}}
}
