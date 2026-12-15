# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy

import json
import base64

from typing import Any
from .rawhttp import RawHttp
from .normhttp import NormHttp


class HTTPState:
    """Configuration Management"""

    def __init__(
        self,
        url: str,
        method: str = "GET",
        headers: dict[str, str] | None = None,
        body: str | bytes | dict[str, Any] | None = None,
        json: dict[str, Any] | None = None,
        timeout: int | float = 2.0,
        retry: int = 2,
        redirect: bool = True,
        verify: bool = False,
        info_tls: bool = False,
        rawhttp: bool = False,
        cert: str = "",
        key: str = "",
        ca: str = "",
    ):
        self.method = method.upper()
        self.url = url
        self.headers = headers
        self.body = body
        self.json = json
        self.timeout = timeout
        self.retry = retry
        self.redirect = redirect
        self.verify = verify
        self.info_tls = info_tls
        self.rawhttp = rawhttp
        self.cert = cert
        self.key = key
        self.ca = ca
        self._send_request()

    def _send_request(self):
        if self.rawhttp:
            return RawHttp(self)
        else:
            return NormHttp(self)


class IPCPayloadBuilder:
    """Data Marshalling & Data Transformation."""

    @staticmethod
    def build(
        method: str | None = None,
        url: str | None = None,
        headers: dict[str, str] | None = None,
        body: str | bytes | dict[str, Any] | None = None,
        timeout: int | float | None = None,
        redirect: bool | None = None,
        rawhttp: bool | None = None,
        info_tls: bool | None = None,
        verify: bool | None = None,
        retry: int | None = None,
        cert: str | None = None,
        key: str | None = None,
        ca: str | None = None,
    ) -> dict:

        body_str = ""
        encode = ""
        if isinstance(body, str):
            body_bytes = body.encode("utf-8")
            body_str = base64.b64encode(body_bytes).decode("utf-8")
            encode = "string"
        if isinstance(body, dict):
            body_bytes = json.dumps(body).encode("utf-8")
            body_str = base64.b64encode(body_bytes).decode("utf-8")
            encode = "dict"
        if isinstance(body, bytes):
            body_str = base64.b64encode(body).decode("utf-8")
            encode = "bytes"

        return {
            "primitive": "HTTP",
            "method": method,
            "url": url,
            "headers": headers or {},
            "body": body_str,
            "redirect": redirect,
            "rawmode": rawhttp,
            "info_tls": info_tls,
            "verify": verify,
            "tls-cert": cert,
            "tls-key": key,
            "tls-ca": ca,
            "retry": retry,
            "timeout": timeout,
            "encoding": encode,
        }
