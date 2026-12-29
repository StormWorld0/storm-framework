from lib import rustnet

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
        sock = rustnet.socket(rustnet.AF_INET, rustnet.SOCK_STREAM)
        sock.bind(("127.0.0.0", 0))
        log.printi("Bind:", sock.getsockname())
        sock.listen(1)
        conn, addr = sock.accept()
        log.prints("Accept", f"{conn} | {addr}")
    finally:
        sock.close()
