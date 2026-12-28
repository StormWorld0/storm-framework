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
    log.printi("Fileno:", sock.fileno())
    log.printi("Type:", type(sock))
    addrs = _socket.getaddrinfo("google.com", "http", flags=socket.AI_CANONNAME)
    log.printi("getaddrinfo:", addrs)

    addr = socket.getaddrinfo("google.com", "http", socket.AF_INET, socket.SOCK_STREAM)
    sa = addr[0][4]
    ip, port = sa
    sock.connect(ip, port)
    log.printi("PeerName:", sock.getpeername())
    log.printi("SockName:", sock.getsockname())
    sock.close()
