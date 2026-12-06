import time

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
    for name, value in vars(obj).items():
        if type(value) is not int:
            log.prints(name, value)
