# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy
import smf
from typing import Self
from lib.smf.ingest import push_to_queue
from .state_build import HTTPState, IPCPayloadBuilder
from .normal_http import HTTPMethod
from .response import HTTPResponse
from ...endpoint import CRS


class HTTPClient(HTTPState, HTTPMethod):
    """Namespace OOP untuk operasi HTTP (Hardened Engine)"""

    def setoptions(
        self,
        cert: str | None = None,
        key: str | None = None,
        ca: str | None = None,
        retry: int | None = None,
        redirect: bool | None = None,
        verify: bool | None = None,
        tls: bool | None = None,
    ) -> Self:
        """Saving Options values with strict type checking"""
        bool_opts = {"redirect": redirect, "verify": verify, "tls": tls}
        for k, v in bool_opts.items():
            if v is not None:
                if not isinstance(v, bool):
                    raise TypeError(
                        f"Option '{k}' must be a boolean, got {type(v).__name__}"
                    )
                setattr(self, f"_{k}", v)

        if retry is not None:
            if isinstance(retry, bool):
                raise TypeError("Retry only accepts int not boolean")
            if not isinstance(retry, int):
                raise TypeError(
                    f"Option 'retry' must be an integer, got {type(retry).__name__}"
                )
            if retry < 0 or retry > 100:
                raise ValueError("Option 'retry' must be between 0 and 100")
            self._retry = retry

        if cert is not None:
            if not isinstance(cert, str):
                raise TypeError(
                    f"Option 'cert' must be string, got {type(cert).__name__}"
                )
            self._TLSCert = cert

        if key is not None:
            if not isinstance(key, str):
                raise TypeError(f"Option 'key' must be string, got {type(key).__name__}")
            self._TLSKey = key

        if ca is not None:
            if not isinstance(ca, str):
                raise TypeError(f"Option 'ca' must be string, got {type(ca).__name__}")
            self._TLSCA = ca

        return self

    def timeout(self, value: int | float) -> Self:
        """Timeout value settings (Coerces int to float safely)"""
        if value <= 0:
            raise ValueError(f"Timeout must be greater than {value}")

        self._timeout = float(value)
        return self

    def _validate_state(self):
        """Pre-flight check"""
        if not getattr(self, "_url", None):
            raise ValueError("Cannot execute request: Target URL is missing or empty")
        if not getattr(self, "_method", None):
            raise ValueError("Cannot execute request: HTTP Method is not set")

    def run(self) -> HTTPResponse:
        """Running HTTP Requests with Pre-flight Guard"""
        self._validate_state()
        packet = IPCPayloadBuilder.build(state=self)

        raw_res = CRS.send(packet)
        res = HTTPResponse(raw_res)

        try:
            db_payload = res._to_db_payload(
                self._method, self._url, getattr(self, "_tls", False)
            )
            push_to_queue(db_payload)
        except Exception as e:
            smf.printd("Failed to push HTTP payload to queue", e, level="ERROR")
        return res

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        if exc_type is not None:
            smf.printd("Context failed with", exc_type, exc_val, exc_tb, level="WARN")
        self._reset()
        return False

    def __repr__(self):
        url = getattr(self, "_url", "UNSET")
        status = getattr(self, "status", "UNKNOWN")
        proto = getattr(self, "proto", "UNKNOWN")
        engine = getattr(self, "engine", "UNKNOWN")
        return (
            f"<HTTPR URL='{url}' Status='{status}' Protocol='{proto}' Engine='{engine}'>"
        )
