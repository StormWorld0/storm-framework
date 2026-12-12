from .protocol import (
    HTTPClient as HTTPR,
    DNSResolver as DNSL,
    Socket,
)

# Define wrapper protocol
# For registration on high level API calls
__all__ = [
    "HTTPR",
    "DNSL",
    "Socket",
]
