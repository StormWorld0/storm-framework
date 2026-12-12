import smf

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


def execute(options, log, net):
    url = options.get("URL")

    http = net.HTTPR()
    try:
        http.timeout(10.0)
        http.setoptions(retry=2, verify=False)

        # Header & Body Teks
        headers = {"Content-Type": "text/plain"}
        payload_str = "testing"

        # Tembak POST dengan Body String
        http.post(url, headers=headers, body=payload_str)
        resp = http.run()

        if resp.ok:
            log.printf("Server =>", resp.get_headers("server", "UNKNOWN"))
            log.printf("Status =>", resp.status_code)
            log.printf("Body   =>", resp.body[:1000])
    except Exception as e:
        log.printf("Error http requests =>", e)
