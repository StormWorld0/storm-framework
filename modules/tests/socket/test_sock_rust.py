from lib import rustnet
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
        sock = rustnet.socket(family=socket.AF_INET, type=socket.SOCK_STREAM)
        log.printi("Fileno:", sock.fileno())
        log.printi("Blocking:", sock.getblocking())
        log.printi("Type obj:", type(sock))
        log.printi("Family:", sock.family)
        log.printi("Type:", sock.type)
        log.printi("Proto:", sock.proto)

        addr = rustnet.getaddrinfo(
            "google.com", "http", socket.AF_INET, socket.SOCK_STREAM
        )
        sa = addr[0][4]
        sock.settimeout(0.001)
        sock.connect(sa)
        log.printi("PeerName:", sock.getpeername())
        log.printi("SockName:", sock.getsockname())
    finally:
        sock.close()
