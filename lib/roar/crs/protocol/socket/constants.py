import _socket
from .helper._cmixin import _CONSTANTS


class ConstantsMix:
    """Sub-Class Constants."""

    def __getattr__(self, name):
        try:
            return self._CONSTANTS[name]
        except KeyError:
            raise AttributeError(
                f"{type(self).__name__!s} has no attribute {name!r}"
            ) from None
