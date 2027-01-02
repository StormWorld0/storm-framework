import inspect
from lib import rustnet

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
    for name, method in inspect.getmembers(rustnet, callable):
        if name.startswith("_"):
            continue
        log.prints(name)
