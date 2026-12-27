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
    log.printf(sock.fileno())
    log.printf(type(sock))
    sock.close()
