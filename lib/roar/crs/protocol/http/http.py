# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy
from .state_build import HTTPState
from .normal_http import HTTPMethod


class HTTPClient(HTTPState, HTTPMethod):
    """OOP namespace for HTTP operations (Hardened Engine)"""

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        return False


class request(HTTPClient):
    pass
