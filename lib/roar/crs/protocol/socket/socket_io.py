from .state_build import IPCPayloadBuilder
from .response import SocketResponse
from .validate import parse_flags, parse_addr
from ...endpoint import CRS


class SocketIO:
    """List all IO sockets"""

    def sendall(
        self,
        data: bytes,
        flags: int | None = None,
    ) -> int:
        """Sending all data"""
        self._ensure_open("sendall")
        if flags is not None:
            flags = parse_flags(flags)

        packet = IPCPayloadBuilder.build(
            state=self,
            data=data,
            flags=flags,
            mode="sendall",
        )

        resp = CRS.send(packet)
        r = SocketResponse(resp)
        return r.int_bytes

    def sendfile(
        self, 
        file: str,
        offset: int = 0,
        count: int | None = None,
    ) -> int:
        """Sending files"""
        self._ensure_open("sendfile")
        packet = IPCPayloadBuilder.build(
            state=self,
            file=file,
            offset=offse,
            count=count,
            mode="sendfile",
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
        self._ensure_open("send")
        if flags is not None:
            flags = parse_flags(flags)

        packet = IPCPayloadBuilder.build(
            state=self,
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
        self._ensure_open("recv")
        if flags is not None:
            flags = parse_flags(flags)

        packet = IPCPayloadBuilder.build(
            state=self,
            buffer=buffer,
            flags=flags,
            mode="recv",
        )

        resp = CRS.send(packet)
        return SocketResponse(resp)

    def sendto(
        self,
        data: bytes,
        address: tuple[str, int],
        flags: int | None = None,
    ) -> SocketResponse:
        """Send datagram along with Host & Port"""
        self._ensure_open("sendto")
        host, port, _, _ = parse_addr(address)
        if flags is not None:
            flags = parse_flags(flags)

        packet = IPCPayloadBuilder.build(
            state=self,
            data=data,
            host=host,
            port=port,
            flags=flags,
            mode="sendto",
        )

        resp = CRS.send(packet)
        r = SocketResponse(resp)
        return r.int_bytes

    def recvfrom(
        self,
        buffer: int,
        flags: int | None = None,
    ) -> SocketResponse:
        """Taking Buffer"""
        self._ensure_open("recvfrom")
        if flags is not None:
            flags = parse_flags(flags)

        packet = IPCPayloadBuilder.build(
            state=self,
            buffer=buffer,
            flags=flags,
            mode="recvfrom",
        )

        resp = CRS.send(packet)
        return SocketResponse(resp)
