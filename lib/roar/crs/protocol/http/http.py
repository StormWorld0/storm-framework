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
    """OOP namespace for HTTP operations (Hardened Engine)"""

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        return False


class request(HTTPClient):
    pass
