# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy

from ....endpoint import CRS
from .response import DNSResponse
from .state_build import IPCPayloadBuilder


class DNSResolver:
    """OOP namespace for DNS operations"""

    @staticmethod
    def tcp(
        domain: str,
        type: str = "A",
        timeout: int | float = 2.0,
    ) -> DNSResponse:
        """TCP Protocol"""
        if isinstance(timeout, bool):
            raise TypeError("timeout does not support Boolean")
        if not isinstance(timeout, (int, float)):
            raise TypeError("timeout only supports Int and Float")
        packet = IPCPayloadBuilder.build(
            domain=domain,
            type=type,
            timeout=timeout,
            protocol="tcp",
        )
        return DNSResponse(CRS.send(packet))

    @staticmethod
    def udp(
        domain: str,
        type: str = "A",
        timeout: int | float = 2.0,
    ) -> DNSResponse:
        """UDP Protocol"""
        if isinstance(timeout, bool):
            raise TypeError("timeout does not support Boolean")
        if not isinstance(timeout, (int, float)):
            raise TypeError("timeout only supports Int and Float")
        packet = IPCPayloadBuilder.build(
            domain=domain,
            type=type,
            timeout=timeout,
            protocol="udp",
        )
        return DNSResponse(CRS.send(packet))

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        return self
