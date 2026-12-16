# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy

from .helper._cmixin import *  # noqa
from ...endpoint import CRS

from .validate import parse_hint, parse_addr
from .response import SocketResponse
from .state_build import SocketState, IPCPayloadBuilder
from .constants import ConstantsMix

from .socket_core import SocketCore
from .socket_fd import SocketFD
from .socket_io import SocketIO
from .socket_options import SocketOptions
from .socket_tls import SocketTLS
from .socket_resolver import SocketResolver


class Socket(
    SocketState,
    SocketCore,
    SocketFD,
    SocketIO,
    SocketOptions,
    SocketTLS,
    SocketResolver,
    ConstantsMix,
):
    """
    Socket Interface Facade.
    Inherit SocketState to maintain attribute compatibility (Backward Compatibility).
    Only focused as Domain Socket Register.
    """

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        self.close()

    def __repr__(self):
        tls_state = "TLS" if self.is_tls else "TCP"
        return f"<Socket host='{self.host}:{self.port}' proto='{tls_state}' sessid='{self.sessid}' closed={self._is_closed}>"


# alt class for calling socket.socket()
class socket(Socket):
    pass


def create_connection(
    address: tuple[str, int], timeout: float | int | None = None
) -> socket:
    """
    TCP Stream socket connection creation

    This function is outside the socket class as a mechanism
    high level assistance or implementation to simplify
    TCP Stream connection creation process.
    """
    sock = socket()
    sock.create_connection(address, timeout)
    return sock


def getaddrinfo(
    address: str,
    service: str,
    family: int | None = None,
    type: int | None = None,
    proto: int | None = None,
    flags: int | None = None,
) -> list[tuple]:
    """
    Get IP address and Port information

    This function can return 5 elements in `list[tuple]`
    that is: family, socktype, protocol, canonname, sockaddr.
    sockaddr in the form of tuple ip, port, flowinfo, scope_id depends
    ipv4 or ipv6.
    """
    state = SocketState()
    if flags is not None:
        flags = parse_hint(flags)

    packet = IPCPayloadBuilder.build(
        state=state,
        host=address,
        serv=service,
        family=family,
        type=type,
        proto=proto,
        flags=flags,
        mode="getaddrinfo",
    )
    response = SocketResponse(CRS.send(packet))
    return response.addrinfo
    

def getnameinfo(
    address: tuple[str, int, int, int],
    flags: int | None = None,
) -> tuple[str, str]:
    """
    Get Hostname and service from (ip, port) or
    (ip, port, flowinfo, scope_id)

    This function can return `tuple[str, str]`
    """
    state = SocketState()
    host, port, flow, scope = parse_addr(address)
    if flags is not None:
        flags = parse_hint(flags)

    packet = IPCPayloadBuilder.build(
        state=state,
        host=host,
        port=port,
        flowinfo=flow,
        scopeid=scope,
        flags=flags,
        mode="getnameinfo",
    )
    response = SocketResponse(CRS.send(packet))
    return response.nameinfo
