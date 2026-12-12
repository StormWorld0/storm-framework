from .protocol import (
    HTTPClient as HTTPR,
    DNSResolver as DNSL,
)
from .protocol.socket import socket

# Define wrapper protocol
# For registration on high level API calls
__all__ = [
    "HTTPR",
    "DNSL",
    "socket",
]
