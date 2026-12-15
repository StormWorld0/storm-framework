from .state_build import IPCPayloadBuilder
from .response import SocketResponse
from ...endpoint import CRS
from typing import Self


class ListenOptions:
    """List all listener options"""

    def setsockopt(
        self,
        level: int,
        name: int,
        value: int | None = None,
    ) -> None:
        """Socket Options Configuration"""
        self._ensure_open("setsockopt")
        packet = IPCPayloadBuilder.build(
            state=self.state,
            cfd=self._cfd,
            level=level,
            name=name,
            value=value,
            mode="setsockopt",
        )

        CRS.send(packet)
        return None

    def getsockopt(self, level: int, name: int) -> int | bytes:
        """Getting socket options"""
        self._ensure_open("getsockopt")
        packet = IPCPayloadBuilder.build(
            state=self.state,
            cfd=self._cfd,
            level=level,
            name=name,
            mode="getsockopt",
        )

        resp = CRS.send(packet)
        r = SocketResponse(resp)
        return r._data.get("val_opt")

    def settimeout(self, value: float | int | None) -> Self:
        """Global Timeout"""
        self._ensure_open("settimeout")
        if value is None:
            self.state.timeout = None
            return self

        if isinstance(value, bool):
            raise TypeError("'settimeout' does not support boolean")
        if not isinstance(value, (float, int)):
            raise TypeError("'settimeout' only supports float or int.")
        if value <= 0:
            raise ValueError("'settimeout' invalid value")

        self.state.timeout = value
        return self

    def gettimeout(self) -> int | float | None:
        """Taking a timeout"""
        self._ensure_open("gettimeout")
        return self.state.timeout
