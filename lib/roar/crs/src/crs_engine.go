// https://github.com/StormWorld0/storm-framework
// License SMF
// Author zxelzy
package main

import (
	"context"
	"errors"
	"bytes"
	"flag"
	"fmt"
	"io"
	"net"
	"os"
	"os/signal"
	"sync"
	"syscall"
	"time"

	"github.com/StormWorld0/storm-framework/lib/roar/crs/src/packet"
	"github.com/StormWorld0/storm-framework/lib/roar/crs/src/protocol"
	"github.com/vmihailenco/msgpack/v5"
)

const (
	responseQueueSize = 10000
	writeTimeout      = 2 * time.Second
	shutdownTimeout   = 2 * time.Second
)

type outboundResponse struct {
	conn net.Conn
	res  packet.ResponsePacket
}

func main() {
	defaultName := fmt.Sprintf("crs_engine_%d", os.Getpid())
	sockName := flag.String("sock-name", defaultName, "Linux abstract unix socket name (without leading null byte)")
	flag.Parse()

	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()

	udsAddr := "\x00" + *sockName
	ln, err := net.Listen("unix", udsAddr)
	if err != nil {
		fmt.Fprintf(os.Stderr, "CRS Engine UDS Listen Error: %v\n", err)
		os.Exit(1)
	}
	defer func() {
		_ = ln.Close()
	}()

	// Beri tahu parent (Python CRSD) bahwa abstract socket sudah aktif.
	fmt.Fprintln(os.Stdout, *sockName)

	sigChan := make(chan os.Signal, 1)
	signal.Notify(sigChan, syscall.SIGTERM)
	signal.Ignore(syscall.SIGINT)
	go func() {
		<-sigChan
		cancel()
		_ = ln.Close()
	}()

	var wgWorkers sync.WaitGroup
	var wgConns sync.WaitGroup

	responseChan := make(chan outboundResponse, responseQueueSize)
	writerDone := make(chan struct{})

	// Dedicated writer goroutine
	go func() {
		defer close(writerDone)
		for item := range responseChan {
			if item.conn == nil {
				continue
			}
			sendResponse(item.conn, item.res)
		}
	}()

	// Accept & reader loop
	for {
		conn, err := ln.Accept()
		if err != nil {
			if ctx.Err() != nil {
				break
			}
			if !errors.Is(err, net.ErrClosed) {
				fmt.Fprintf(os.Stderr, "CRS Engine Accept Error: %v\n", err)
			}
			continue
		}

		wgConns.Add(1)
		go func(c net.Conn) {
			defer wgConns.Done()
			defer func() {
				_ = c.Close()
			}()

			stopWatcher := context.AfterFunc(ctx, func() {
				_ = c.Close()
			})
			defer stopWatcher()

			dec := msgpack.NewDecoder(c)
			dec.SetCustomStructTag("json")
			dec.UseLooseInterfaceDecoding(true)

			for {
				if ctx.Err() != nil {
					return
				}

				var req packet.RequestPacket
				if err := dec.Decode(&req); err != nil {
					if errors.Is(err, io.EOF) || errors.Is(err, net.ErrClosed) || ctx.Err() != nil {
						return
					}

					errRes := packet.ResponsePacket{
						Status:  "ERROR",
						Message: "Invalid MsgPack: " + err.Error(),
					}
					select {
					case responseChan <- outboundResponse{conn: c, res: errRes}:
					case <-ctx.Done():
					}
					return
				}

				wgWorkers.Add(1)
				go func(originConn net.Conn, r packet.RequestPacket) {
					defer wgWorkers.Done()

					var res packet.ResponsePacket
					func() {
						defer func() {
							if rVal := recover(); rVal != nil {
								res = packet.ResponsePacket{
									Status:  "ERROR",
									Message: fmt.Sprintf("Handler panic on %s: %v", r.Primitive, rVal),
								}
							}
						}()

						handler, ok := protocol.Handlers[r.Primitive]
						if !ok {
							res = packet.ResponsePacket{
								Status:  "GO-PROTO",
								Message: "Unknown primitive: " + r.Primitive,
							}
							return
						}
						res = handler(r)
					}()

					res.MsgID = r.MsgID

					select {
					case responseChan <- outboundResponse{
						conn: originConn,
						res:  res,
					}:
					case <-ctx.Done():
						return
					}
				}(c, req)
			}
		}(conn)
	}

	cancel()
	wgConns.Wait()

	shutdownComplete := make(chan struct{})
	go func() {
		wgWorkers.Wait()
		close(responseChan)
		<-writerDone
		close(shutdownComplete)
	}()

	select {
	case <-shutdownComplete:
		os.Exit(0)
	case <-time.After(shutdownTimeout):
		fmt.Fprintf(os.Stderr, "CRS Engine: Force exit due to worker timeout\n")
		os.Exit(1)
	}
}

func marshalResponseJSONTag(v any) ([]byte, error) {
	var buf bytes.Buffer
	enc := msgpack.NewEncoder(&buf)
	enc.SetCustomStructTag("json")
	if err := enc.Encode(v); err != nil {
		return nil, err
	}
	return buf.Bytes(), nil
}

func sendResponse(conn net.Conn, res packet.ResponsePacket) {
	payload, err := marshalResponseJSONTag(res)
	if err != nil {
		fallback := packet.ResponsePacket{
			MsgID:   res.MsgID,
			Status:  "ERROR",
			Message: "Failed to encode response",
		}
		payload, err = marshalResponseJSONTag(fallback)
		if err != nil {
			return
		}
	}

	_ = conn.SetWriteDeadline(time.Now().Add(writeTimeout))
	_, _ = conn.Write(payload)
	_ = conn.SetWriteDeadline(time.Time{})
}
