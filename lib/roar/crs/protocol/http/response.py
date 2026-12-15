# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy

import json
import smf
import re

from typing import Dict, Any, Optional, Union
from lib.smf.ingest import DataBuilder

from .parse import parse_url, domain_to_ip
from .metadata import HTTPTLSMetadata


class HTTPResponse:
    """Wrapper DTO untuk mengelola respons HTTP"""

    def __init__(self, raw_response: Dict[str, Any]):
        self.raw_response = raw_response
        self._status: str = raw_response.get("status", "UNKNOWN")
        self._message: str = raw_response.get("message", "UNKNOWN")
        self._data: Dict[str, Any] = raw_response.get("data", {})
        self._headers: Dict[str, str] = self._data.get("headers") or {}

    @property
    def status(self) -> str:
        """Pengecekan level IPC (Apakah request berhasil dikirim & diproses)."""
        return self._status

    @property
    def status_code(self) -> int:
        """HTTP Status Code (contoh: 200, 404, 500)."""
        return int(self._data.get("status_code", 0))

    @property
    def ok(self) -> bool:
        """Mengembalikan True jika response berhasil."""
        return self.status.upper() == "SUCCESS"

    @property
    def message(self) -> str:
        """Mengembalikan pesan ERROR/TIMEOUT/SUCCESS."""
        return self._message

    @property
    def body(self) -> str:
        """Mengembalikan body response dalam bentuk string."""
        return self._data.get("body", "")

    @property
    def raw_bytes(self) -> bytes:
        """Mengembalikan body response dalam bentuk raw bytes."""
        return self.body.encode("utf-8")

    @property
    def headers(self) -> Dict[str, str]:
        """Dictionary headers asli dari respons."""
        return self._headers

    def get_headers(self, name: str, default: Optional[str] = None) -> Optional[str]:
        """
        Case-insensitive lookup untuk HTTP Headers.
        Contoh: res.get_headers('content-type') akan menemukan 'Content-Type'.
        """
        target = name.lower()
        for key, val in self._headers.items():
            if key.lower() == target:
                if val is None:
                    return default
                res = (
                    ", ".join(str(i) for i in val)
                    if isinstance(val, (list, tuple))
                    else str(val)
                )
                return re.sub(r"[\r\n]+", " ", res).strip() or default
        return default

    @property
    def proto(self) -> str:
        """Protocol HTTP versi Go (contoh: HTTP/1.1, HTTP/2.0)."""
        return self._data.get("protocol", "")

    @property
    def engine(self) -> str:
        """Engine penyedia koneksi dari Go Backend (contoh: retryablehttp)."""
        return self._data.get("engine", "")

    @property
    def tls(self) -> Optional[HTTPTLSMetadata]:
        """Objek HTTPTLSMetadata jika info_tls diaktifkan dan tersedia."""
        tls_data = self._data.get("info_tls", "")
        if tls_data and isinstance(tls_data, dict):
            return HTTPTLSMetadata(tls_data)
        return None

    def json(self) -> Union[Dict[str, Any], list, None]:
        """
        [Lazy Evaluation] Mem-parsing string body menjadi JSON dict/list.
        Mengembalikan None jika body bukan format JSON valid.
        """
        if not self.body:
            return None
        try:
            return json.loads(self.body)
        except json.JSONDecodeError:
            smf.printd("Failed to parse response body as JSON", level="WARN")
            return None

    def __bool__(self):
        """Membuka syntax: if r.ok:"""
        return self.ok

    def __repr__(self):
        return f"<HTTPResponse Status={self.status} Code={self.status_code} Engine={self.engine}>"
