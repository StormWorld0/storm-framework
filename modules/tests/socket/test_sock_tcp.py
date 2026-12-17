from lib.proto import socket

metadata = {
    "Name": "Testing TCP Socket",
    "Description": """
Testing Socket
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
    try:
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        log.printi("Socket created =>", sock.fileno())

        sock.settimeout(0.01)
        sock.connect((host, port))
        log.printi("IP Local  =>", sock.getsockname())
        log.printi("IP Server =>", sock.getpeername())

        data = (
            f"GET /anything HTTP/1.1\r\n"
            f"Host: {host}\r\n"
            f"Connection: close\r\n"
            f"\r\n"
        )

        res = sock.send(data)
        if not res:
            log.printw("Send failed =>", res)
            return

        result = sock.recv(1024)
        if result.ok:
            log.prints("Int response    =>", result.int_bytes)
            log.prints("Hex response    =>", result.hex_bytes)
            log.prints("Raw response    =>", result.raw_bytes)
            log.prints("Str response    =>", result.str_bytes)
    except Exception as e:
        log.printw("Socket testing failed =>", e)
    finally:
        sock.close(sock.fileno())
