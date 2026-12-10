import socket as _socket

_SOCK_PREFIXED = (
    "AF_",
    "PF_",
    "SOCK_",
    "IPPROTO_",
    "IPPORT_",
    "INADDR_",
    "SOL_",
    "SO_",
    "TCP_",
    "UDP_",
    "IP_",
    "IPV6_",
    "MSG_",
    "SHUT_",
    "SOMAXCONN",
    "AI_",
    "EAI_",
    "NI_",
)


_CONSTANTS = {
    name: value
    for name, value in vars(_socket).items()
    if (name.startswith(_SOCK_PREFIXED) and isinstance(value, int))
}
__all__ = list(_CONSTANTS)


def __getattr__(name):
    try:
        return _CONSTANTS[name]
    except KeyError:
        raise AttributeError(f"{__name__!r} has no attribute {name!r}") from None
