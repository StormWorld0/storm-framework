from typing import Any, Iterable, Mapping
from lib.smf.exception import (
    CRSBrokenError,
    CRSException,
    CRSRuntimeError,
    CRSProtocolError,
)


class ExceptionGate:
    __slots__ = ()

    EXCEPTION_CLASSES: dict[str, type[Exception]] = {
        # CRS parent exception
        "GO-PROTO": CRSProtocolError,
        "ALERT": CRSRuntimeError,
        "BROKEN": CRSBrokenError,
        "ERROR": CRSException,
        "TIMEOUT": TimeoutError,
        # Exception Socket
        "S-CRE": ConnectionRefusedError,
        "S-TIMEOUT": TimeoutError,
        "S-ERROR": OSError,
        "S-WARN": OSError,
        "S-EOF": EOFError,
        "S-VALERR": ValueError,
        "S-EGEB": BlockingIOError,
        # Exception HTTP
        "H-TIMEOUT": TimeoutError,
        "H-ERROR": OSError,
    }

    @classmethod
    def gate_item(cls, item: Mapping[str, Any]) -> None:
        status = item.get("status")
        if status is None:
            return

        exc_cls = cls.EXCEPTION_CLASSES.get(status)  # type: ignore[arg-type]
        if exc_cls is None:
            return

        message = item.get("message", "UNKNOWN")
        raise exc_cls(message)

    @classmethod
    def gate_stream(cls, stream: Iterable[Mapping[str, Any]]) -> None:
        gate_item = cls.gate_item
        for item in stream:
            if isinstance(item, Mapping):
                gate_item(item)
