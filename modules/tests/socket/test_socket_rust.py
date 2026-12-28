from lib import _socket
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


def execute(options, log):
    sock = _socket.socket(socket.AF_INET, socket.SOCK_STREAM, 0)
    log.printf("Fileno:", sock.fileno())
    log.printf("Type:", type(sock))

    addr = socket.getaddrinfo("google.com", "http", socket.AF_INET, socket.SOCK_STREAM)
    log.printi("Debug getaddrinfo:", addr)
    _, _, _, _, sa = addr[0]
    ip, port = sa
    sock.connect(ip, port)
    log.printi("PeerName:", sock.getpeername())
    log.printi("SockName:", sock.getpeername())
    sock.close()
