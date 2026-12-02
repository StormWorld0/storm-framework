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


def execute(options, net, log):
    s = net.Socket()
    s.socket(s.AF_INET, s.SOCK_STREAM)
    s.setsockopt(s.SOL_SOCKET, s.SO_REUSEADDR, 1)
    s.bind(("127.0.0.1", 0))
    s.listen(1)
    s.settimeout(60)

    host, port = s.getsockname()
    log.printi(f"Zero window aktif di {host} : {port}")

    try:
        while True:
            try:
                conn, addr = s.accept()
            except TimeoutError:
                continue

            log.printi(f"Klien nyangkut: {addr}")

            try:
                while True:
                    time.sleep(5)
                    conn.send(b"")
                    r = conn.recv(4096)
                    log.prints("Pesan diterima:", r.raw_bytes)
            except OSError:
                log.printi(f"Klien lepas: {addr}")
                conn.close()
    finally:
        s.close()
