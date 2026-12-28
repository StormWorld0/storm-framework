# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy
import os
from lib import rustnet

from .helper._cmixin import *  # noqa
from .validate import parse_hint, parse_addr


class Socket(rustnet.socket):
    """
    Subclasses that inherit from the base class `_rustnet.socket`
    """

    def __init__(self, family=None, type=None, proto=None, fileno=None):
        self.family = family
        self.type = type
        self.proto = proto
        self.timeout = None
        self._closed = False

    def __enter__(self):
        return self

    def __exit__(self, *args):
        if not self._closed:
            self.close()
            self._closed = True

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



def socket(family=None, type=None, proto=None, fileno=None) -> rustnet:
    sock = rustnet.socket(family, type, proto, fileno)
    return sock


_DEFAULT_TIMEOUT = object()


def create_connection(
    address: tuple[str, int],
    timeout: int | float = _DEFAULT_TIMEOUT,
) -> socket:
    """Connect to *address* and return the socket object.

    Connect to 'address' (a 2-tuple(host, port)) and return the
    socket object.  Passing the optional 'timeout' parameter will
    set the 'timeout' on the socket instance before attempting to connect.
    If no 'timeout' is supplied, the global default timeout setting
    returned by func:`gettimeout` is used.
    """
    host, port, _, _ = parse_addr(address)
    exception = []
    for res in getaddrinfo(host, port, 0, SOCK_STREAM):
        af, type, proto, _, sa = res
        sock = None
        try:
            sock = socket(af, type, proto)
            if timeout is not _DEFAULT_TIMEOUT:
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
            sock.close()
        raise


def getaddrinfo(
    address: str,
    service: str,
    family: int = 0,
    type: int = 0,
    proto: int = 0,
    flags: int = 0,
) -> list[tuple]:
    """
    Get IP address and Port information

    This function can return 5 elements in `list[tuple]`
    that is: family, socktype, protocol, canonname, sockaddr.
    sockaddr in the form of tuple ip, port, flowinfo, scope_id depends
    ipv4 or ipv6.
    """
    if flags is not None:
        flags = parse_hint(flags)

    return rustnet.getaddrinfo(address, service, family, type, proto, flags)


def getnameinfo(
    address: tuple[str, int] | tuple[str, int, int, int],
    flags: int = 0,
) -> tuple[str, str]:
    """
    Get Hostname and service from (ip, port) or
    (ip, port, flowinfo, scope_id)

    This function can return `tuple[str, str]`
    """
    host, port, flow, scope = parse_addr(address)
    if flags is not None:
        flags = parse_hint(flags)

    return rustnet.getnameinfo(host, port, flow, scope, flags)


def gethostname() -> str | None:
    """Retrieving local network hostname"""
    return


def getuname() -> tuple[str, str, str, str, str]:
    """Retrieving Unix Name information.

    Returns a tuple of 5 strings namely: sysname,
    nodename, release, version, machine.
    """
    return
