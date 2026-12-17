import selectors
from lib.proto import socket

metadata = {
    "Name": "Testing TCP Socket",
    "Description": """
Testing Socket TCP Nonblock
""",
    "Author": ["zxelzy"],
    "Action": [["Scan", {"Description": "Testing socket"}]],
    "DefaultAction": "Scanner",
    "License": "SMF License",
    "Date": "2026-09-17",
}
REQUIRED_OPTIONS = {"HOST": "", "PORT": ""}


def execute(options, log):
    host = options.get("HOST")
    port = options.get("PORT")
    sock = None
    sel = None
    try:
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sock.settimeout(2)

        log.printi("Target", f"Host: {host}, Port: {port}")
        sock.connect((host, port))

        log.printi("IP Local  =>", sock.getsockname())
        log.printi("IP Server =>", sock.getpeername())

        data = (
            f"GET /anything HTTP/1.1\r\n"
            f"Host: {host}\r\n"
            f"Connection: close\r\n"
            f"\r\n"
        )

        sel = selectors.DefaultSelector()
        sock.setblocking(False)
        sel.register(sock, selectors.EVENT_WRITE, data=data)

        while True:
            events = sel.select(timeout=2.0)
            if not events:
                raise TimeoutError("Timed out waiting for socket event")

            for key, mask in events:
                s = key.fileobj
                if mask & selectors.EVENT_WRITE:
                    res = s.sendall(key.data)
                    if res == 0:
                        log.printw("Send failed =>", res)
                        return
                    sel.modify(s, selectors.EVENT_READ)

                if mask & selectors.EVENT_READ:
                    resp = s.recv(4096)
                    sel.unregister(s)
                    log.prints("Received =>", resp.raw_bytes)
                    break
            else:
                continue
            break
    except Exception as e:
        log.printw("Socket testing failed =>", e)
    finally:
        if sel is not None:
            sel.close()
        if sock is not None:
            sock.close(sock)
