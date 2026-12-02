import time

metadata = {
    "Name": "Testing TCP Socket",
    "Description": """
Testing Socket Server
""",
    "Author": ["zxelzy"],
    "Action": [["Scan", {"Description": "Testing socket"}]],
    "DefaultAction": "Scanner",
    "License": "SMF License",
    "Date": "2026-09-17",
}
REQUIRED_OPTIONS = {"HOST": "", "PORT": ""}


def execute(options, net, log):
    host = options.get("HOST")
    port = options.get("PORT")

    s = net.Socket()
    s.socket(s.AF_INET, s.SOCK_STREAM)
    s.setsockopt(s.SOL_SOCKET, s.SO_KEEPALIVE, 1)
    s.settimeout(2)
    s.connect((host, port))
    log.printi(f"Target {host}:{port}")

    data = b"A" * 65536
    total = 0
    try:
        while True:
            time.sleep(1)
            try:
                n = s.send(data)
                total += n
            except OSError:
                return
            log.prints("Successfully send:", f"{total} bytes")
    finally:
        s.close()
