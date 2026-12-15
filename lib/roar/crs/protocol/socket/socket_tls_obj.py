import os

from typing import Self
from .state_build import IPCPayloadBuilder
from .response import SocketResponse
from .validate import parse_hint
from ...endpoint import CRS


class ObjectTLS:
    """Collection of objects inherited from uptls()"""

    def __init__(self, state):
        self.state = state

    def sendall(
        self,
        data: bytes,
        flags: int | None = None,
    ) -> int:
        """Sending all data"""
        self.state._ensure_open("sendall")
        if flags is not None:
            flags = parse_hint(flags)

        packet = IPCPayloadBuilder.build(
            state=self.state,
            data=data,
            flags=flags,
            mode="sendall",
        )

        resp = CRS.send(packet)
        r = SocketResponse(resp)
        return r.int_bytes

    def send(
        self,
        data: bytes,
        flags: int | None = None,
    ) -> int:
        """Sending data"""
        self.state._ensure_open("send")
        if flags is not None:
            flags = parse_hint(flags)

        packet = IPCPayloadBuilder.build(
            state=self.state,
            data=data,
            flags=flags,
            mode="send",
        )

        resp = CRS.send(packet)
        r = SocketResponse(resp)
        return r.int_bytes

    def recv(
        self,
        buffer: int,
        flags: int | None = None,
    ) -> SocketResponse:
        """Taking Buffer"""
        self.state._ensure_open("recv")
        if flags is not None:
            flags = parse_hint(flags)

        packet = IPCPayloadBuilder.build(
            state=self.state,
            buffer=buffer,
            flags=flags,
            mode="recv",
        )

        resp = CRS.send(packet)
        return SocketResponse(resp)

    def setsockopt(
        self,
        level: int,
        name: int,
        value: int | None = None,
    ) -> None:
        """Socket Options Configuration"""
        self.state._ensure_open("setsockopt")
        packet = IPCPayloadBuilder.build(
            state=self.state,
            level=level,
            name=name,
            value=value,
            mode="setsockopt",
        )

        CRS.send(packet)
        return None

    def settimeout(self, value: float | int | None) -> Self:
        """Global Timeout"""
        self.state._ensure_open("settimeout")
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

    def getsockopt(self, level: int, name: int) -> int | bytes:
        """Getting socket options"""
        self.state._ensure_open("getsockopt")
        packet = IPCPayloadBuilder.build(
            state=self.state,
            level=level,
            name=name,
            mode="getsockopt",
        )

        resp = CRS.send(packet)
        r = SocketResponse(resp)
        return r._data.get("val_opt")

    def getsockname(self) -> tuple[str, int]:
        """Get local socket IP"""
        self.state._ensure_open("getsockname")
        packet = IPCPayloadBuilder.build(
            state=self.state,
            mode="getsockname",
        )

        resp = CRS.send(packet)
        response = SocketResponse(resp)
        return response.local_ip

    def getpeername(self) -> tuple[str, int]:
        """Get socket server IP"""
        self.state._ensure_open("getpeername")
        packet = IPCPayloadBuilder.build(
            state=self.state,
            mode="getpeername",
        )

        resp = CRS.send(packet)
        response = SocketResponse(resp)
        return response.remote_ip

    def close(self, fileno: int | object | None = None) -> None:
        """
        Disconnecting

        Closing Golang FD `close()`
        Closing Golang FD and Python FD `close(fileno)`

        Note: Once called, it cannot be called again.
        If you previously used `close()` and the Python FD
        is still active, close it manually with `closefd(fileno)`.
        """
        self.state._ensure_open("close")

        def closepy(val) -> None:
            if isinstance(val, bool):
                return None
            if not isinstance(val, int):
                return None
            if val < 0:
                return None
            if not val == self.state._sock_fd:
                return None
            self.state._sock_fd = -1
            try:
                return os.close(val)
            except OSError:
                return None

        if fileno is not None:
            fileobj = fileno
            if isinstance(fileobj, int):
                closepy(fileobj)
            if isinstance(fileobj, type(self)):
                fileobj.closefd()

        packet = IPCPayloadBuilder.build(
            state=self.state, mode="close", close_session=True
        )
        self.state._is_closed = True
        CRS.send(packet)
        return None

    def closefd(self) -> None:
        """
        Closing Python FDs

        This function was created as an alternative
        to be used if you previously called 'close()'
        but the Python FD was still active.
        But this can also be used without having to fill
        in the Arguments from the object close(fileno)
        """
        fd = self.state._sock_fd
        if fd < 0:
            return None
        self.state._sock_fd = -1
        try:
            return os.close(fd)
        except OSError:
            return None
