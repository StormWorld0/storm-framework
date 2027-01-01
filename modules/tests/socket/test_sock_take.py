import socket as _socket
from lib.proto import socket

metadata = {
    "Name": "Testing TCP Socket",
    "Description": """
Testing socket using FD ownership transfer mechanism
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
    port = int(options.get("PORT"))

    try:
        _sock = _socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        _sock.setblocking(False)
        log.printi("FD socket                 =>", _sock.fileno())
        log.printi("Status FD Blocking socket =>", _sock.getblocking())
        log.printi()

        sock = socket.socket(fileno=_sock.detach())
        sock.setblocking(True)
        log.prints("FD net.Socket                 =>", sock.fileno())
        log.prints("Status FD Blocking net.Socket =>", sock.getblocking())

        sock.settimeout(2)
        sock.connect((host, port))

        data = (
            f"GET /anything HTTP/1.1\r\n"
            f"Host: {host}\r\n"
            f"Connection: close\r\n"
            f"\r\n"
        ).encode()

        resp = sock.sendall(data)
        if not resp:
            log.printw("Failed to send data =>", resp)
            return

        resp = sock.recv(1024)
        if not resp:
            log.printw("Failed to receive data")
            return

        log.prints("Raw Bytes =>", resp)
    except Exception as e:
        log.printw("Error =>", e)
    finally:
        sock.close()
