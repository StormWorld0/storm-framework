// https://github.com/StormWorld0/storm-framework
// License SMF
// Author zxelzy
package main

import (
	"bufio"
	"context"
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

	// Beri tahu parent (Python CRSD) bahwa abstract socket sudah aktif dan siap di-connect.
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

	// Fan-In response queue terikat ke koneksi asal request
	responseChan := make(chan outboundResponse, 1000)
	writerDone := make(chan struct{})

	// DEDICATED WRITER GOROUTINE (tanpa shared activeConn global)
	go func() {
		defer close(writerDone)
		for item := range responseChan {
			if item.conn == nil {
				continue
			}
			sendResponse(item.conn, item.res)
		}
	}()

	// ACCEPT & READER LOOP
	for {
		conn, err := ln.Accept()
		if err != nil {
			select {
			case <-ctx.Done():
				goto Shutdown
			default:
				fmt.Fprintf(os.Stderr, "CRS Engine Accept Error: %v\n", err)
				continue
			}
		}

		wgConns.Add(1)
		go func(c net.Conn) {
			defer wgConns.Done()
			defer func() {
				_ = c.Close()
			}()

			// Pastikan koneksi ter-unblock jika ctx dibatalkan saat reader sedang blocking di Decode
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
					if err == io.EOF || ctx.Err() != nil {
						return
					}
					select {
					case responseChan <- outboundResponse{
						conn: c,
						res: packet.ResponsePacket{
							Status:  "ERROR",
							Message: "Invalid MsgPack: " + err.Error(),
						},
					}:
					case <-ctx.Done():
						return
					}
					continue
				}

				wgWorkers.Add(1)
				go func(originConn net.Conn, r packet.RequestPacket) {
					defer wgWorkers.Done()

					var res packet.ResponsePacket
					func() {
						defer func() {
							if r PanicVal := recover(); rPanicVal != nil {
								res = packet.ResponsePacket{
									Status:  "ERROR",
									Message: fmt.Sprintf("Handler panic on %s: %v", r.Primitive, rPanicVal),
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

    Shutdown:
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
	case <-time.After(500 * time.Millisecond):
		fmt.Fprintf(os.Stderr, "CRS Engine: Force exit due to worker timeout\n")
		os.Exit(1)
	}
}

func sendResponse(conn net.Conn, res packet.ResponsePacket) {
	bw := bufio.NewWriter(conn)
	enc := msgpack.NewEncoder(bw)
    enc.SetCustomStructTag("json")
	if err := enc.Encode(res); err != nil {
		bw.Reset(conn)
		fallback := packet.ResponsePacket{
			MsgID:   res.MsgID,
			Status:  "ERROR",
			Message: "Failed to encode response",
		}
		if err2 := msgpack.NewEncoder(bw).Encode(fallback); err2 == nil {
			_ = bw.Flush()
		}
		return
	}
	_ = bw.Flush()
}
