from lib.proto import http

metadata = {
    "Name": "Testing HTTP GET",
    "Description": """
Testing HTTPR GET
""",
    "Author": ["zxelzy"],
    "Action": [["Testing", {"Description": "Testing HTTP"}]],
    "DefaultAction": "Testing",
    "License": "SMF License",
    "Date": "2026-09-28",
}
REQUIRED_OPTIONS = {"URL": ""}


def execute(options, log):
    url = options.get("URL")
    try:
        resp = http.request(url, timeout=10)
        if resp.ok:
            log.printf("Server =>", resp.get_headers("server", "UNKNOWN"))
            log.printf("Status =>", resp.status_code)
            log.printf("Body   =>", resp.body[:1000])
    except Exception as e:
        log.printf("Error http requests =>", e)
