from .roar.crs.protocol.socket import socket
from .roar.crs.protocol.http import HTTPClient as request
from .roar.crs.protocol.dns import DNSResolver as dnsl

__all__ = ["socket", "request", "dnsl"]
