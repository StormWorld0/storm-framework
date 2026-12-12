# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy

from typing import Dict, Any, List
from lib.smf.ingest import DataBuilder


class DNSResponse:
    """
    Data Transfer Object (DTO) untuk membungkus raw dictionary dari respons DNS Go.
    Menyediakan Type-Safety dan kemudahan akses atribut (dot notation).
    """

    def __init__(self, response: dict[str, Any]):
        self._status: str = response.get("status", "UNKNOWN")
        self._message: str = response.get("message", "UNKNOWN")
        self._data: dict[str, Any] = response.get("data", {})

    @property
    def status(self) -> str:
        """Pengecekan level IPC (Apakah request berhasil dikirim & diproses)."""
        return self._status

    @property
    def message(self) -> str:
        """Mengecek pesan response untuk mengetahui (ERROR/SUCCESS/TIMEOUT)"""
        return self._message

    @property
    def rcode(self) -> int:
        """DNS Response Code (contoh: 0 = NOERROR, 3 = NXDOMAIN)."""
        return self._data.get("rcode", -1)

    @property
    def rcode_str(self) -> str:
        """Representasi string dari RCODE."""
        return self._data.get("rcode_str", "UNKNOWN")

    @property
    def records(self) -> list[Any]:
        """Daftar hasil resolusi / answers dari DNS server."""
        return self._data.get("records", [])

    @property
    def truncated(self) -> bool:
        """Indikator jika payload UDP terlalu besar dan dipotong (biasanya memicu retry via TCP)."""
        return self._data.get("truncated", False)

    @property
    def authoritative(self) -> bool:
        """Indikator apakah respons berasal dari Authoritative Name Server langsung."""
        return self._data.get("authoritative", False)

    @property
    def ok(self) -> bool:
        """Operasi IPC sukses DAN RCODE adalah NOERROR (0)"""
        return self.status.upper() == "SUCCESS" and self.rcode == 0

    def __bool__(self):
        """Memungkinkan sintaks shorthand: if response: ..."""
        return self.ok

    def __repr__(self):
        return f"<DNSResponse Status={self.status} RCode={self.rcode_str} Records={len(self.records)}>"
