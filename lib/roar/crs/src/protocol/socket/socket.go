package socket

import (
	"github.com/StormWorld0/storm-framework/lib/roar/crs/src/packet"
	"github.com/StormWorld0/storm-framework/lib/roar/crs/src/utils"
)

type CommandHandler func(ctx *ExecutionContext) packet.ResponsePacket

var handlers = map[string]CommandHandler{
	"socket":      handleSocket,
	"shutdown":    handleShutdown,
	"bind":        handleBind,
	"listen":      handleListen,
	"accept":      handleAccept,
	"connect":     handleConnect,
	"create":      handleCreate,
	"fileno":      handleFileno,
	"fileno-clt":  handleFilenoClt,
	"upgrade-tls": handleUpgradeTLS,
	"sendall":     handleSendAll,
	"send":        handleSend,
	"recv":        handleRecv,
	"sendto":      handleSendTo,
	"recvfrom":    handleRecvFrom,
	"sendfile":    handleSendFile,
	"setsockopt":  handleSetsockopt,
	"getsockopt":  handleGetSockOpt,
	"getaddrinfo": handleGetAddrInfo,
	"getnameinfo": handleGetNameInfo,
	"getpeername": handleGetPeerName,
	"getsockname": handleGetSockName,
	"setblocking": handleSetBlocking,
	"getblocking": handleGetBlocking,
	"gethostname": handleGetHostName,
	"getuname":    handleGetUName,
}

// A socket is an entry point for executing a connection using POSIX-like primitive operations.
func Socket(req packet.RequestPacket) packet.ResponsePacket {
	// Create a state context for global operations
	ctx := NewExecutionContext(req)
	defer ctx.Cleanup()
	
	// Validation to ensure the request carries the SessionsID
	if ctx.Req.SessionID == "" {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Did not find SessionsID in this Request"}
	}

	// Session Cleanup Execution
	if ctx.Mode == "close" {
		return ctx.CloseSession()
	}

	// clienFD Cleanup Execution
	if ctx.Mode == "close-cfd" {
		return ctx.CloseCFD()
	}

	// Per-Session Locking to Prevent Race Conditions
	// Only locks on standard socket operation
	mu := utils.GetSessionLock(ctx.Req.SessionID)
	mu.Lock()

	// Load Active Session Data
	if err := ctx.LoadSessionState(); err != nil {
		return packet.ResponsePacket{Status: "S-ERROR", Message: err.Error()}
	}
	mu.Unlock()

	// Dispatcher Router
	handler, exists := handlers[ctx.Mode]
	if !exists {
		return packet.ResponsePacket{Status: "S-ERROR", Message: "Unknown socket primitive: " + ctx.Mode}
	}

	return handler(ctx)
}
