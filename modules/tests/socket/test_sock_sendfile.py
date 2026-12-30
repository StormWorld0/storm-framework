import threading
import tempfile
import os
from lib import rustnet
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
    sock = rustnet.socket(rustnet.AF_INET, rustnet.SOCK_STREAM)
    sock.setsockopt(rustnet.SOL_SOCKET, rustnet.SO_REUSEADDR, 1)
    sock.bind(("127.0.0.1", 0))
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
    chunk = sock.recv(4096)
    return bytes(chunk)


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

        sockc = rustnet.socket(rustnet.AF_INET, rustnet.SOCK_STREAM)
        sockc.connect((host, port))

        if not accept_event.wait(timeout=2.0):
            raise TimeoutError("Accept timeout")
        if "error" in accept_box:
            raise RuntimeError("Accept worker failed") from accept_box["error"]

        conn, addr = accept_box["peer"]
        log.printi("Client:", addr)

        with tempfile.NamedTemporaryFile(delete=False, suffix=".txt") as f:
            log.printf(b"Hello-World", file=f)
            tmp_path = f.name

        f_fd = os.open(tmp_path, os.O_RDONLY)
        f_size = os.fstat(f_fd).st_size

        count = sockc.sendfile(f_fd, 0, f_size)
        if count <= 0:
            raise RuntimeError(f"Unexpected sendfile count: {count}")
        log.printi("Bytes sent =>", count)
        sockc.shutdown(rustnet.SHUT_WR)

        log.prints("Bytes received =>", _recvmsg(conn))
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
        os.close(f_fd)
