from lib.proto import http

metadata = {
    "Name": "Testing HTTP POST",
    "Description": """
Testing HTTPR RAW
""",
    "Author": ["zxelzy"],
    "Action": [["Scan", {"Description": "Testing HTTP"}]],
    "DefaultAction": "Testing",
    "License": "SMF License",
    "Date": "2026-09-28",
}
REQUIRED_OPTIONS = {"URL": ""}


def execute(options, log, net):
    url = options.get("URL")
    try:
        # Header & Raw Binary Body (contains NULL bytes \x00 & non-printable bytes)
        headers = {
            "Content-Type": "application/octet-stream",
            "User & Agent": "You are ugly",
        }
        data = b"\x00\x01\x02\xff\xfe\xfd_crs_engine"

        # Shoot POST with Body Bytes
        resp = http.request(
            url, method=http.POST, headers=headers, body=data, timeout=10, raw=True
        )
        if resp.ok:
            log.printf("Server =>", resp.get_headers("server", "UNKNOWN"))
            log.printf("Status =>", resp.status_code)
            log.printf("Body   =>", resp.body)
    except Exception as e:
        log.printf("Error http requests =>", e)
