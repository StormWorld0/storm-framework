import json
from typing import Any


class HTTPMethod:
    """Collection of normal http function methods"""

    def _set_state(
        self,
        method: str,
        url: str,
        body: str | bytes | dict[str, Any] | None = None,
        json: dict[str, Any] | None = None,
        headers: dict[str, str] | None = None,
        **kwargs,
    ):
        """
        Internal dispatcher to validate and update centrally.
        """
        if headers is None:
            headers = {}

        if json is not None:
            body = json.dumps(json)
        elif body is None:
            body = ""

        if not isinstance(headers, dict):
            raise TypeError(f"Headers must be a Dict, got {type(headers).__name__}")

        # Set metadata HTTP
        self._method = method.upper()
        self._rawhttp = False
        self._url = url
        self._body = body

        # Merge headers
        default_headers = getattr(self, "_headers", {}) or {}
        if isinstance(default_headers, dict):
            merged_headers = default_headers.copy()
            merged_headers.update(headers)
            self._headers = merged_headers
        else:
            self._headers = headers

        return self

    # ------------------------------------------------------------------
    # HTTP Method Interfaces
    # ------------------------------------------------------------------

    def get(self, url: str, headers: dict[str, str] | None = None, **kwargs):
        return self._set_state("GET", url, headers=headers, **kwargs)

    def post(
        self,
        url: str,
        headers: dict[str, str] | None = None,
        body: str | bytes | dict[str, Any] | None = None,
        json: dict[str, Any] | None = None,
        **kwargs,
    ):
        return self._set_state(
            "POST", url, body=body, json=json, headers=headers, **kwargs
        )

    def put(
        self,
        url: str,
        headers: dict[str, str] | None = None,
        body: str | bytes | dict[str, Any] | None = None,
        json: dict[str, Any] | None = None,
        **kwargs,
    ):
        return self._set_state(
            "PUT", url, body=body, json=json, headers=headers, **kwargs
        )

    def patch(
        self,
        url: str,
        headers: dict[str, str] | None = None,
        body: str | bytes | dict[str, Any] | None = None,
        json: dict[str, Any] | None = None,
        **kwargs,
    ):
        return self._set_state(
            "PATCH", url, body=body, json=json, headers=headers, **kwargs
        )

    def delete(
        self,
        url: str,
        headers: dict[str, str] | None = None,
        body: str | bytes | dict[str, Any] | None = None,
        json: dict[str, Any] | None = None,
        **kwargs,
    ):
        return self._set_state(
            "DELETE", url, body=body, json=json, headers=headers, **kwargs
        )

    def head(self, url: str, headers: dict[str, str] | None = None, **kwargs):
        return self._set_state("HEAD", url, headers=headers, **kwargs)

    def options(self, url: str, headers: dict[str, str] | None = None, **kwargs):
        return self._set_state("OPTIONS", url, headers=headers, **kwargs)

    def trace(self, url: str, headers: dict[str, str] | None = None, **kwargs):
        return self._set_state("TRACE", url, headers=headers, **kwargs)

    def connect(self, url: str, headers: ict[str, str] | None = None, **kwargs):
        return self._set_state("CONNECT", url, headers=headers, **kwargs)
