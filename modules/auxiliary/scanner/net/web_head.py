import re
import sys
import smf
from apps.utility.colors import CC, C
from lib.proto import http

metadata = {
    "Name": "Searching for website header",
    "Description": """
Send a request to get the headers of an active website
and look for weaknesses or unintentionally specific versions
public or look for other loopholes to exploit weaknesses.
""",
    "Author": ["zxelzy"],
    "Action": [
        ["Scanner", {"Description": "Looking for vulnerabilities"}],
    ],
    "DefaultAction": "Scanner",
    "License": "SMF License",
    "Date": "2025-11-04",
}
REQUIRED_OPTIONS = {"URL": ""}


def execute(options):
    """Checking the security header of a URL."""
    url = options.get("URL")

    if not url.startswith(("https://", "http://")):
        url = "https://" + url

    smf.printf()
    smf.printf(f"{CC.CYAN} CHECKING THE HEADER =>{CC.RESET}", url)
    try:
        r = http.request(url, redirect=False, timeout=5)

        for header, value in r.headers.items():
            smf.printf(f"  {CC.YELLOW}{header}:{CC.RESET} {value}")

        # Cek status
        if r.ok:
            smf.printf(f"{CC.CYAN} \n--- HEADERS SECURITY ANALYSIS ---{CC.RESET}\n")

            # Cek server
            server = r.get_headers("Server")
            if server:
                if re.search(r"\d+\.\d+", server):
                    smf.printf(f"[!]{CC.RED} Server Version Exposed:{CC.RESET}", server)
                else:
                    smf.printf(
                        f"[✓]{CC.GREEN} Server identified without version disclosure:{CC.RESET}",
                        server,
                    )
            else:
                smf.printf(
                    f"[✓]{CC.GREEN} Server header not found or hidden.{CC.RESET}"
                )

            # Check X-Powered-By to find out the backend server
            xpb = r.get_headers("X-Powered-By")
            if xpb:
                smf.printf(f"[!]{CC.RED} Backend Technology Exposed:{CC.RESET}", xpb)
            else:
                smf.printf(f"[✓]{CC.GREEN} X-Powered-By header not present.{CC.RESET}")

            # Check X-Frame-Options Security Header (Clickjacking Prevention)
            xfo = r.get_headers("X-Frame-Options")
            if "X-Frame-Options" not in r.headers:
                smf.printf(
                    f"[!]{CC.RED} X-Frame-Options header is MISSING. Potential for Clickjacking.{CC.RESET}"
                )
            else:
                smf.printf(f"[✓]{CC.GREEN} X-Frame-Options:{CC.RESET}", xfo)

            # Strict-Transport-Security (Downgrade Prevention)
            hsts = r.get_headers("Strict-Transport-Security")
            if "Strict-Transport-Security" not in r.headers and url.startswith(
                "https://"
            ):
                smf.printf(
                    f"[!]{CC.RED} The Strict-Transport-Security header is MISSING. HTTP Downgrade Risks.{CC.RESET}"
                )
            else:
                smf.printf(f"[✓]{CC.GREEN} Strict-Transport-Security:{CC.RESET}", hsts)

            # 1. Check Content-Security-Policy (XSS Prevention)
            csp = r.get_headers("Content-Security-Policy")
            if "Content-Security-Policy" not in r.headers:
                smf.printf(
                    f"[!]{CC.RED} CSP Header MISSING. Risk of Cross-Site Scripting (XSS).{CC.RESET}"
                )
            else:
                smf.printf(f"[✓]{CC.GREEN} Content-Security-Policy:{CC.RESET}", csp)

            # 2. Cek X-Content-Type-Options (Pencegahan MIME Sniffing)
            if r.get_headers("X-Content-Type-Options") != "nosniff":
                smf.printf(
                    f"[!]{CC.RED} X-Content-Type-Options is MISSING or misconfigured. Risk of MIME Sniffing.{CC.RESET}"
                )
            else:
                smf.printf(f"[✓]{CC.GREEN} X-Content-Type-Options:{CC.RESET} nosnif")

            # 3. Cek Referrer-Policy (Pencegahan Kebocoran Data URL)
            rp = r.get_headers("Referrer-Policy")
            if "Referrer-Policy" not in r.headers:
                smf.printf(
                    f"[!]{CC.RED} Referrer-Policy header MISSING. Potential data leakage via Referrer header.{CC.RESET}"
                )
            else:
                smf.printf(f"[✓]{CC.GREEN} Referrer-Policy:{CC.RESET}", rp)

            set_cookie = r.get_headers("Set-Cookie")
            if set_cookie:
                cookie_lower = str(set_cookie).lower()

                if "httponly" not in cookie_lower:
                    smf.printf(f"[!]{CC.RED} Cookie missing 'HttpOnly' flag.{CC.RESET}")

                if url.startswith("https://") and "secure" not in cookie_lower:
                    smf.printf(f"[!]{CC.RED} Cookie missing 'Secure' flag.{CC.RESET}")

                if "samesite" not in cookie_lower:
                    smf.printf(f"[!]{CC.RED} Cookie missing 'SameSite' flag.{CC.RESET}")
            smf.printf()
        else:
            smf.printf(f"[!] {CC.YELLOW}Error Response =>{CC.RESET}", r.status_code)
            smf.printf(f"[!] {CC.RED}{r.status} =>{CC.RESET}{CC.YELLOW}", r.message)
            smf.printf()
    except Exception as e:
        smf.printf(
            f"{C.ERROR}[!] ERROR WHILE CONNECTING TO {url} =>",
            e,
            file=sys.stderr,
            flush=True,
        )
