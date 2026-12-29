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
    port = int(options.get("PORT"))
    try:
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        log.printi("Socket created =>", sock.fileno())

        sock.settimeout(2)
        sock.connect((host, port))
        log.printi("IP Local  =>", sock.getsockname())
        log.printi("IP Server =>", sock.getpeername())

        data = (
            f"GET /anything HTTP/1.1\r\n"
            f"Host: {host}\r\n"
            f"Connection: close\r\n"
            f"\r\n"
        ).encode()

        res = sock.send(data)
        if not res:
            log.printw("Send failed =>", res)
            return

        result = sock.recv(1024)
        if result:
            log.prints("Raw response    =>", result)
    except Exception as e:
        log.printw("Socket testing failed =>", e)
    finally:
        sock.close()
