import threading
import tempfile
import time
import os
from lib.proto import socket

metadata = {
    "Name": "Testing Socket Sendfile",
    "Description": """
Testing Socket Sendfile
""",
    "Author": ["zxelzy"],
    "Action": [["Scan", {"Description": "Testing socket"}]],
    "DefaultAction": "Post",
    "License": "SMF License",
    "Date": "2026-09-17",
}


def _setup_server():
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    sock.bind((socket.gethostname(), 0))
    host, port = sock.getsockname()
    sock.listen(1)
    return host, port, sock, True


def _setup_accept(sock):
    result = []
    def _worker():
        result.append(sock.accept())

    t = threading.Thread(target=_worker, daemon=True)
    t.start()
    t.join(timeout=2.0)
    if t.is_alive():
        raise RuntimeError("Accept failed")

    conn, addr = result[0]
    return conn, addr


def _recvmsg(sock):
    data = b""
    while True:
        chunk = sock.recv(4096)
        if chunk == b"":
            break
        data += chunk
    return bytes(data)


def execute(options, log):
    sock = None
    sockc = None
    conn = None
    tmp_path = None

    try:
        host, port, sock, val = _setup_server()
        if not val:
            raise RuntimeError("Server setup failed")
        log.printi("Target:", f"{host}:{port}")

        accept_box = {}
        accept_event = threading.Event()

        def _accept():
            try:
                accept_box["peer"] = _setup_accept(sock)
            except Exception as exc:
                accept_box["error"] = exc
            finally:
                accept_event.set()

        threading.Thread(target=_accept, daemon=True).start()

        sockc = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sockc.connect((host, port))

        if not accept_event.wait(timeout=2.0):
            raise TimeoutError("Accept timeout")
        if "error" in accept_box:
            raise RuntimeError("Accept worker failed") from accept_box["error"]

        conn, addr = accept_box["peer"]
        log.printi("Client:", addr)

        with tempfile.NamedTemporaryFile(delete=False, suffix=".txt") as f:
            f.write(b"Hello-World")
            tmp_path = f.name

        count = sockc.sendfile(tmp_path)
        if count <= 0:
            raise RuntimeError(f"Unexpected sendfile count: {count}")
        log.printi("Bytes sent =>", count)
        sockc.shutdown(socket.SHUT_WR)

        rawb = _recvmsg(conn)
        if not rawb:
            raise RuntimeError("Received empty payload")
        log.prints("Bytes received =>", rawb)
    except Exception as e:
        log.printd("Error testing sendfile", e, level="ERROR")
    finally:
        for s in (conn, sockc, sock):
            if s is not None:
                try:
                    s.close()
                except Exception:
                    pass
        if tmp_path and os.path.exists(tmp_path):
            try:
                os.unlink(tmp_path)
            except Exception:
                pass
