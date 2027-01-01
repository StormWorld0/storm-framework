from .protocol import HTTPClient as http, DNSResolver as dnsl

# Define wrapper protocol
# For registration on high level API calls
__all__ = [
    "http",
    "dnsl",
]
