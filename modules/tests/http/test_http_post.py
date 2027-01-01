from lib.proto import http

metadata = {
    "Name": "Testing HTTP POST",
    "Description": """
Testing HTTPR POST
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
        # Header & Body Text
        headers = {"Content-Type": "text/plain"}
        data = "testing"

        # Shoot POST with Body String
        resp = http.request(
            url, method=http.POST, headers=headers, body=data, timeout=10
        )
        if resp.ok:
            log.printf("Server =>", resp.get_headers("server", "UNKNOWN"))
            log.printf("Status =>", resp.status_code)
            log.printf("Body   =>", resp.body[:1000])
    except Exception as e:
        log.printf("Error http requests =>", e)
