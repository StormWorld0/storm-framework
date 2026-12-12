# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy

import smf
from lib.smf.ingest import push_to_queue
from ....endpoint import CRS
from .response import DNSResponse
from .state_build import DNState, IPCPayloadBuilder


class DNSResolver:
    """OOP namespace for DNS operations"""

    def tcp(
        self,
        domain: str,
        type: str = "A",
        timeout: int | float = 2.0,
    ):
        """TCP Protocol"""
        if isinstance(timeout, bool):
            raise TypeError("timeout does not support Boolean")
        if not isinstance(timeout, (int, float)):
            raise TypeError("timeout only supports Int and Float")
        packet = IPCPayloadBuilder.build(
            state=self,
            domain=domain,
            type=type,
            timeout=timeout,
            protocol="tcp",
        )
        return DNSResponse(CRS.send(packet))

    def udp(
        self,
        domain: str,
        type: str = "A",
        timeout: int | float = 2.0,
    ):
        """UDP Protocol"""
        if isinstance(timeout, bool):
            raise TypeError("timeout does not support Boolean")
        if not isinstance(timeout, (int, float)):
            raise TypeError("timeout only supports Int and Float")
        packet = IPCPayloadBuilder.build(
            state=self,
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

    def __repr__(self):
        return (
            f"<DNSL Domain='{self.domains}' Proto='{self.protocol}' Type='{self.types}'>"
        )
