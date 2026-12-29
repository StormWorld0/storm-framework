from lib import rustnet

metadata = {
    "Name": "Testing TCP Socket Sendall",
    "Description": """
Testing Socket
""",
    "Author": ["zxelzy"],
    "Action": [["Scan", {"Description": "Testing socket"}]],
    "DefaultAction": "Post",
    "License": "SMF License",
    "Date": "2026-09-17",
}
REQUIRED_OPTIONS = {"HOST": "", "PORT": ""}


def execute(options, log):
    host = options.get("HOST")
    port = int(options.get("PORT"))

    data = (
        f"POST /post HTTP/1.1\r\n"
        f"Host: {host}\r\n"
        f"User-Agent: Storm-Framework/3.0\r\n"
        f"Content-Type: text/plain\r\n"
        f"Content-Length: 32\r\n"
        f"Connection: close\r\n"
        f"\r\n"
        f"HEX_BYTES_TEST_1234567890_ABCDEF"
    ).encode()

    try:
        sock = rustnet.socket(rustnet.AF_INET, rustnet.SOCK_STREAM)
        log.printi("File Decriptor =>", sock.fileno())

        sock.settimeout(2)
        sock.connect((host, port))
        n = sock.sendall(data)
        log.prints("Data sent =>", n)

        resp = sock.recv(4096)
        if resp:
            log.prints("Raw bytes =>", resp)
    except Exception as e:
        log.printw("Error Socket =>", e)
    finally:
        sock.close()
