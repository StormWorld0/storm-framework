from lib import _rustnet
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
    try:
        sock = _rustnet.socket(family=socket.AF_INET, type=socket.SOCK_STREAM)
        log.printi("Fileno:", sock.fileno())
        log.printi("Blocking:", sock.getblocking())
        log.printi("Type:", type(sock))

        addr = _rustnet.getaddrinfo(
            "google.com", "http", socket.AF_INET, socket.SOCK_STREAM
        )
        sa = addr[0][4]
        sock.connect(sa)
        log.printi("PeerName:", sock.getpeername())
        log.printi("SockName:", sock.getsockname())
    finally:
        sock.close()
