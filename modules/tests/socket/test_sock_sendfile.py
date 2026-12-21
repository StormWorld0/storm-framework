import threading
import tempfile
import time
import smf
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

    host, port, sock, val = _setup_server()
    if not val:
        raise
    log.printi("Target:", f"{host}:{port}")

    acceptv = []
    accept_event = threading.Event()
    def _accept():
        try:
            acceptv.append(_setup_accept(sock))
        finally:
            accept_event.set()

    acceptor_thread = threading.Thread(target=_accept, daemon=True)
    acceptor_thread.start()

    sockc = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sockc.connect((host, port))

    if not accept_event.wait(timeout=2.0):
        raise TimeoutError("Accept timeout")
        
    conn, addr = acceptv[0]
    log.printi("Client:", addr)

    f = tempfile.NamedTemporaryFile(delete=False, suffix=".txt")
    smf.printf(b"Hello-World", end="", file=f)
    f.close()
    try:
        count = sockc.sendfile(f.name)
        sockc.shutdown(socket.SHUT_WR)
        if count == 0:
            raise

        log.printi("Bytes sent =>", count)
        time.sleep(0.01)

        rawb = _recvmsg(conn)
        if rawb == b"":
            raise

        log.prints("Bytes received =>", rawb)
    except Exception as e:
        log.printd("Error testing sendfile", e, level="ERROR")
    finally:
        if sock is not None:
            sock.close()
        if sockc is not None:
            sockc.close()
        if conn is not None:
            conn.close()
        os.unlink(f.name)
