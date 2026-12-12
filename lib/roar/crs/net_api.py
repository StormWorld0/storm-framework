from .protocol import (
    HTTPClient as HTTPR,
    DNSResolver as DNSL,
    socket
)

# Define wrapper protocol
# For registration on high level API calls
__all__ = [
    "HTTPR",
    "DNSL",
    "socket",
]
