import inspect
from lib.proto import socket

metadata = {
    "Name": "Testing TCP Socket",
    "Description": """
Loop available socket object names
""",
    "Author": ["zxelzy"],
    "Action": [["Scan", {"Description": "Testing socket"}]],
    "DefaultAction": "Scanner",
    "License": "SMF License",
    "Date": "2026-09-17",
}


def execute(options, log):
    for name, method in inspect.getmembers(socket.socket, callable):
        if name.startswith("_"):
            continue
        log.prints(name)
