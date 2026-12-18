import socket
from typing import Any
from .metadata import TLSMetadata


class SocketResponse:
    """
    Wrapper for managing dynamic responses.
    Provides Type-Safety, Property Access, and Lazy Decoding.
    """

    def __init__(self, raw_response: dict[str, Any]):
        self.raw_response = raw_response
        self._status: str = raw_response.get("status", "UNKNOWN")
        self._message: str = raw_response.get("message", "UNKNOWN")
        self._data: dict[str, Any] = raw_response.get("data", {})
        self._bytes: bytes = self._data.get("raw_bytes", b"")

    @property
    def ok(self) -> bool:
        """Returns True if the response is successful"""
        return self._status.upper() == "SUCCESS"

    @property
    def status(self) -> str:
        """Makes it easier to check response status"""
        return self._status

    @property
    def message(self) -> str:
        """Returns ERROR/SUCCESS/TIMEOUT message"""
        return self._message

    @property
    def raw_bytes(self) -> bytes:
        """Returns pure raw bytes"""
        return self._bytes

    @property
    def str_bytes(self) -> str:
        """Returns raw bytes as a string"""
        return self._bytes.decode("utf-8", errors="ignore")

    @property
    def hex_bytes(self) -> str:
        """Returns raw bytes in HEX format"""
        return self._bytes.hex()

    @property
    def int_bytes(self) -> int:
        """Returns raw bytes as a number"""
        return self._data.get("int_bytes", 0)

    @property
    def rtt_ms(self) -> float:
        """Round Trip Time in milliseconds"""
        return self._data.get("rtt_ms", 0)

    @property
    def kernel_rtt_ms(self) -> float:
        """Round Trip Time for Kernel in milliseconds"""
        return self._data.get("kernel_rtt_ms", 0)

    @property
    def is_reused(self) -> bool:
        """See if the connection used is the same as before."""
        return self._data.get("is_reused", False)

    @property
    def check_type(self) -> str:
        """Interface reflection type"""
        return self._data.get("Cheked", "")

    @property
    def status_tls(self) -> bool:
        """Translating boolean strings from `isAlreadyTLS`"""
        val = self._data.get("isAlreadyTLS", "false")
        return val.lower() == "true"

    @property
    def tls(self) -> TLSMetadata | None:
        """TLSMetadata object if info_tls is available, otherwise None."""
        tls_data = self._data.get("info_tls")
        if tls_data and isinstance(tls_data, dict):
            return TLSMetadata(tls_data)
        return None

    def __bytes__(self):
        return self.raw_bytes

    def __str__(self):
        return self.str_bytes

    def __len__(self):
        return self.int_bytes

    def __radd__(self, other):
        if isinstance(other, (bytes, bytearray, memoryview)):
            return bytes(other) + self.raw_bytes
        return NotImplemented

    def __add__(self, other):
        if isinstance(other, (bytes, bytearray, memoryview)):
            return self.raw_bytes + bytes(other)
        return NotImplemented

    def __eq__(self, other):
        if isinstance(other, (bytes, bytearray, memoryview, type(self))):
            return self.raw_bytes == other
        return NotImplemented

    def __ne__(self, other):
        if isinstance(other, (bytes, bytearray, memoryview, type(self))):
            return self.raw_bytes != other
        return NotImplemented

    def __bool__(self):
        return self.ok

    def __repr__(self):
        return f"<SocketResponse Status={self.status} Type={self.checked_type} RTT={self.rtt_ms}ms>"


class PrivateResponse:
    """a special class used by functions that directly return a non-object response"""

    def __init__(self, raw_response: dict[str, Any]):
        self._status: str = raw_response.get("status", "UNKNOWN")
        self._data: dict[str, Any] = raw_response.get("data", {})

    @property
    def remote_ip(self) -> tuple[str, int]:
        """Return Server IP"""
        addr = self._data.get("remote_ip", "unknown")
        ip, port = addr.rsplit(":", 1)
        return (ip, int(port))

    @property
    def local_ip(self) -> tuple[str, int]:
        """Checking outgoing IP before going to global internet"""
        val = self._data.get("local_ip", "unknown")
        if isinstance(val, dict):
            addr = val.get("Addr", 0)
            port = val.get("Port", 0)
            return (addr, int(port))

        ip, port = val.rsplit(":", 1)
        return (ip, int(port))

    @property
    def addrinfo(self) -> list[tuple]:
        """Converts 'results' data from getaddrinfo to a standard tuple list."""
        if self._status != "SUCCESS":
            return []

        results = self._data.get("results", [])
        parsed = []

        for item in results:
            family = item.get("family", 0)
            socktype = item.get("socktype", 0)
            protocol = item.get("protocol", 0)
            canonname = item.get("canonname", "")
            ip = item.get("ip", "")
            port = item.get("port")

            if family == socket.AF_INET6:
                flow = item.get("flowinfo", 0)
                scope = item.get("scope_id", 0)
                sockaddr = (ip, port, flow, scope)
            else:
                sockaddr = (ip, port)

            parsed.append((family, socktype, protocol, canonname, sockaddr))
        return parsed

    @property
    def nameinfo(self) -> tuple[str, str]:
        """Returns a 'tuple' from getnameinfo"""
        if self._status != "SUCCESS":
            return ("", "")

        host = self._data.get("host", "")
        serv = self._data.get("service", "")
        return (host, serv)

    @property
    def uname(self) -> tuple[str, str, str, str, str]:
        """Returns a 'tuple' from getuname"""
        if self._status != "SUCCESS":
            return ("", "", "", "", "")

        sysn = self._data.get("sysname", "")
        node = self._data.get("nodename", "")
        rels = self._data.get("release", "")
        vers = self._data.get("version", "")
        mach = self._data.get("machine", "")
        return sysn, node, rels, vers, mach

    @property
    def hostname(self) -> str:
        """returns the string used by gethostname"""
        return self._data.get("hostname", "")

    @property
    def valopt(self) -> int | bytes | None:
        """used by getsockopt"""
        return self._data.get("val_opt", None)

    @property
    def socket_uds(self) -> str:
        """used by fileno"""
        return self._data.get("socket_uds")

    @property
    def client_uds(self) -> str:
        """used by fileno-clt"""
        return self._data.get("client_uds")

    @property
    def status_fd(self) -> bool:
        """used by getblocking"""
        return self._data.get("status-fd")

    @property
    def client_fd(self):
        """Returns Golang table CFD"""
        if not (fd := self._data.get("client_fd")):
            return -1
        return fd

    def __iter__(self):
        return iter(self.addrinfo)
