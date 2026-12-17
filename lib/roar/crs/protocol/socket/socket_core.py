import os

from .socket_listener import ClientListener
from .state_build import IPCPayloadBuilder
from .response import SocketResponse
from .validate import parse_addr, parse_hint
from .utils_fd import build_uds
from ...endpoint import CRS
from typing import Self


class SocketCore:
    """List of all core socket functions"""

    def socket(
        self,
        family: int | None = None,
        type: int | None = None,
        proto: int | None = None,
        fileno: int | None = None,
    ) -> Self:
        """
        Open Socket

        Here if fileno is filled in or not None then
        automatically goes into cached which is where
        it is necessary to call `close(fileno)`
        to close Python FD and Golang FD.
        """
        self._ensure_open("socket")
        if family is None:
            family = self.AF_INET
        if type is None:
            type = self.SOCK_STREAM
        if proto is None:
            proto = 0

        type = parse_hint(type)

        self.family = family
        self.type = type
        self.proto = proto
        uds = None
        if fileno is not None:
            uds = build_uds(fileno)
            self._sock_fd = fileno

        packet = IPCPayloadBuilder.build(
            state=self,
            family=family,
            type=type,
            proto=proto,
            fileno=uds,
            mode="socket",
        )

        CRS.send(packet)
        return self

    def bind(self, address: tuple[str, int]) -> None:
        """Binding local connection"""
        self._ensure_open("bind")
        host, port, _, _ = parse_addr(address)
        packet = IPCPayloadBuilder.build(
            state=self,
            host=host,
            port=port,
            mode="bind",
        )

        CRS.send(packet)
        return None

    def listen(self, backlog: int | None = None) -> None:
        """Waiting for incoming connection"""
        self._ensure_open("listen")
        packet = IPCPayloadBuilder.build(
            state=self,
            backlog=backlog,
            mode="listen",
        )

        CRS.send(packet)
        return None

    def accept(self) -> tuple[object, tuple[str, int]]:
        """Retrieving Incoming Connections"""
        self._ensure_open("accept")
        packet = IPCPayloadBuilder.build(
            state=self,
            mode="accept",
        )

        r = SocketResponse(CRS.send(packet))
        return ClientListener(self, r._client_fd()), r.remote_ip

    def connect(self, address: tuple[str, int]) -> None:
        """Open Connection"""
        self._ensure_open("connect")
        host, port, _, _ = parse_addr(address)

        packet = IPCPayloadBuilder.build(
            state=self,
            host=host,
            port=port,
            mode="connect",
        )

        CRS.send(packet)
        return None

    def create_connection(
        self,
        address: tuple[str, int],
        timeout: float | int | None = None,
    ) -> Self:
        """Creating a TCP Stream connection"""
        self._ensure_open("create")
        self.family = self.AF_INET
        self.type = self.SOCK_STREAM
        self.proto = 0
        host, port, _, _ = parse_addr(address)
        if isinstance(timeout, bool):
            raise TypeError("timeout does not support boolean")
        if not isinstance(timeout, (int, float)):
            raise TypeError("timeout only supports int or float")

        packet = IPCPayloadBuilder.build(
            state=self,
            host=host,
            port=port,
            timeout=timeout,
            mode="create",
        )

        CRS.send(packet)
        return self

    def detach(self) -> int:
        """
        Take over the FD socket
        change ownership of Python FD
        and automatically close Golang FD!
        """
        self._ensure_open("detach")
        if self._sock_fd == -1:
            value = self.fileno()
        else:
            value = self._sock_fd

        self._sock_fd = -1
        if value == -1:
            raise ValueError("No FD, run 'socket' first before taking over FD.")

        self.close()
        return value

    def dup(self) -> object:
        """
        dup() -> socket object

        Duplicate the socket. Return a new socket object connected to the same
        system resource. The new socket is non-inheritable.
        """
        fd = os.dup(self.fileno())
        sock = self.__class__(self.family, self.type, self.proto, fileno=fd)
        sock.settimeout(self.gettimeout())
        return sock

    def shutdown(self, how: int) -> None:
        """Closing read/write"""
        self._ensure_open("shutdown")
        packet = IPCPayloadBuilder.build(
            state=self,
            how=how,
            mode="shutdown",
        )

        CRS.send(packet)
        return None

    def close(self, fileno: int | object | None = None) -> None:
        """
        Disconnecting

        Closing Golang FD `close()`
        Closing Golang FD and Python FD `close(fileno)`

        Note: Once called, it cannot be called again.
        If you previously used `close()` and the Python FD
        is still active, close it manually with `closefd()`.

        List must `close(fileno)`: socket(fileno=...) and fileno()
        """
        self._ensure_open("close")

        def closepy(val) -> None:
            if isinstance(val, bool):
                return None
            if not isinstance(val, int):
                return None
            if val < 0:
                return None
            if not val == self._sock_fd:
                return None
            self._sock_fd = -1
            try:
                return os.close(val)
            except OSError:
                return None

        fileobj = fileno
        if fileobj is not None:
            if isinstance(fileobj, type(self)):
                fileobj.closefd()
            if isinstance(fileobj, int):
                closepy(fileobj)

        packet = IPCPayloadBuilder.build(state=self, mode="close", close_session=True)
        self._is_closed = True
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
        fd = self._sock_fd
        if fd < 0:
            return None
        self._sock_fd = -1
        try:
            return os.close(fd)
        except OSError:
            return None
