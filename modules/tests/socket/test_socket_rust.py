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
    log.printi("Blocking:", sock.getblocking())
    log.printi("Type:", type(sock))

    addr = socket.getaddrinfo("google.com", "http", socket.AF_INET, socket.SOCK_STREAM)
    sa = addr[0][4]
    ip, port = sa
    sock.connect(ip, port)
    log.printi("PeerName:", sock.getpeername())
    log.printi("SockName:", sock.getsockname())
    sock.close()

    addrs = _socket.getaddrinfo("google.com", None, flags=socket.AI_NUMERICSERV)
    log.printi("getaddrinfo:", addrs)

    for addr in addrs:
        _, _, _, _, sa = addr
        if len(sa) == 4:
            ip, port, flow, scope = sa
            resp = _socket.getnameinfo(ip, port, flow, scope, socket.NI_NAMEREQD)
            log.printi("getnameinfo:", resp)
        else:
            ip, port = sa
            resp = _socket.getnameinfo(ip, port, flags=socket.NI_NUMERICHOST)
            log.printi("getnameinfo:", resp)
