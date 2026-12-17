# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy
import os
from ...endpoint import CRS

from .helper._cmixin import *  # noqa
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

    def __exit__(self, *args):
        if not self._is_closed:
            self.close()

    def __repr__(self):
        s = "<%s.%s%s fd=%i, family=%s, type=%s, proto=%i" % (
            self.__class__.__module__,
            self.__class__.__qualname__,
            " [closed]" if self._is_closed else "",
            self.fileno(),
            self.family,
            self.type,
            self.proto,
        )
        if not self._is_closed:
            try:
                saddr = self.getsockname()
                if saddr:
                    s += ", saddr=%s" % str(saddr)
            except (OSError, AttributeError):
                pass
            try:
                paddr = self.getpeername()
                if paddr:
                    s += ", paddr=%s" % str(paddr)
            except (OSError, AttributeError):
                pass
        s += ">"
        return s


# alt class for calling socket.socket()
class socket(Socket):
    pass


_GLOBAL_DEFAULT_TIMEOUT = object()


def create_connection(
    address: tuple[str, int],
    timeout: int | float = _GLOBAL_DEFAULT_TIMEOUT,
) -> socket:
    """Connect to *address* and return the socket object.

    Connect to 'address' (a 2-tuple(host, port)) and return the
    socket object.  Passing the optional 'timeout' parameter will
    set the 'timeout' on the socket instance before attempting to connect.
    If no 'timeout' is supplied, the global default timeout setting
    returned by :func:`getdefaulttimeout` is used.
    """
    host, port, _, _ = parse_addr(address)
    exception = []
    for res in getaddrinfo(host, port, 0, SOCK_STREAM):
        af, type, proto, cname, sa = res
        sock = None
        try:
            sock = socket(af, type, proto)
            if timeout is not _GLOBAL_DEFAULT_TIMEOUT:
                sock.settimeout(timeout)
            sock.connect(sa)
            exception.clear()
            return sock
        except Exception as exc:
            exception.append(exc)
            if sock is not None:
                sock.close()

    if len(exception):
        try:
            raise OSError(f"create_connection failed {exception}")
        finally:
            exception.clear()
    else:
        raise OSError("getaddrinfo returns an empty list")


def fromfd(fd, family, type, proto=0):
    """
    fromfd(fd, family, type[, proto]) -> socket object

    Create a socket object from a duplicate of the given file
    descriptor.  The remaining arguments are the same as for socket().
    """
    nfd = os.dup(fd)
    sock = None
    try:
        sock = socket(family, type, proto, nfd)
        return sock
    except:
        if sock is not None:
            sock.close(nfd)
        raise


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
    address: tuple[str, int] | tuple[str, int, int, int],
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


def gethostname() -> str | None:
    """Retrieving local network hostname"""
    packet = IPCPayloadBuilder.build(
        state=SocketState(),
        mode="gethostname",
    )
    resp = SocketResponse(CRS.send(packet))
    return resp._data.get("hostname", None)


def getuname() -> tuple[str, str, str, str, str]:
    """Retrieving Unix Name information.

    Returns a tuple of 5 strings namely: sysname,
    nodename, release, version, machine.
    """
    packet = IPCPayloadBuilder.build(
        state=SocketState(),
        mode="getuname",
    )
    resp = SocketResponse(CRS.send(packet))
    return resp._uname
