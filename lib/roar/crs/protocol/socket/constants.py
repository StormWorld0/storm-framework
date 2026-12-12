import _socket
from .helper._cmixin import _SOCK_PREFIXED


class ConstantsMix:
    """Sub-Class Constants."""

    _CONSTANTS = {
        name: value
        for name, value in vars(_socket).items()
        if (name.startswith(_SOCK_PREFIXED) and isinstance(value, int))
    }

    def __getattr__(self, name):
        try:
            return self._CONSTANTS[name]
        except KeyError:
            raise AttributeError(
                f"{type(self).__name__!s} has no attribute {name!r}"
            ) from None
