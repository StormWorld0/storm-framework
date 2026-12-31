from lib import rustnet

metadata = {
    "Name": "Testing Getaddrinfo Socket",
    "Description": """
Testing Socket Getaddrinfo and Getnameinfo POSIX like.
""",
    "Author": ["zxelzy"],
    "Action": [["Scan", {"Description": "Testing socket"}]],
    "DefaultAction": "Testing",
    "License": "SMF License",
    "Date": "2026-09-28",
}
REQUIRED_OPTIONS = {"HOST": "", "PORT": ""}


def execute(options, log):
    host = options.get("HOST")
    port = options.get("PORT")
    try:
        log.printi(f"Getaddrinfo =>", f"{host}:{port}")
        resp = rustnet.getaddrinfo(host, port, flags=rustnet.AI_CANONNAME)
        log.prints("Getaddrinfo Results =>", resp)

        addrs = [sockaddr for _, _, _, _, sockaddr in resp if sockaddr]

        if addrs is not None:
            log.printi()
            for addr in addrs:
                resp = rustnet.getnameinfo(addr)
                log.prints(f"Getnameinfo > {addr} =>", resp)
    except Exception as e:
        log.printe("Error =>", e)
        log.printd("Error", e, level="ERROR")
