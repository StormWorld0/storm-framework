# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy

import smf
import json
import base64

from typing import Dict
from apps.utility.colors import CC
from .rawhttp import RawHttp


class HTTPState:
    """Configuration Management"""

    def __init__(self):
        self._rawhttp = rawhttp

        # Inheritance of rawhttp methods
        self.raw = RawHttp(state=self)


class IPCPayloadBuilder:
    """Data Marshalling & Data Transformation."""

    @staticmethod
    def build(
        state: HTTPState,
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
    ) -> Dict:
        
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
            "timeout":timeout,
            "encoding": encode,
        }
