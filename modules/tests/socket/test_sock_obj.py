import inspect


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


def execute(options, net, log):
    obj = net.Socket()
    for name, method in inspect.getmembers(obj, callable):
        if name.startswith("_"):
            continue

        log.prints(name)
