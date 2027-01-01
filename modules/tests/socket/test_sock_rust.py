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
    conn = None
    sock = None
    try:
        sock = rustnet.socket(rustnet.AF_INET, rustnet.SOCK_STREAM)
        sock.bind((rustnet.gethostname(), 0))
        log.printi("Bind:", sock.getsockname())
        sock.listen(1)
        conn, addr = sock.accept()
        log.prints("Accept", f"{conn} | {addr}")
    except Exception as e:
        log.printw("error =>", e)
    finally:
        if conn is not None:
            conn.close()
        if sock is not None:
            sock.close()
