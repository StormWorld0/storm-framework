# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy
from .gmixin import *  # noqa
from .state_build import HTTPState
from .methodmix import HTTPMethod
from .rawhttp import RawHttp
from .normhttp import NormHttp


class HTTPClientMeta(type):
    def __call__(cls, *args, **kwargs):
        instance = super().__call__(*args, **kwargs)
        return instance._sending_request()


class HTTPClient(HTTPState, HTTPMethod, metaclass=HTTPClientMeta):
    """OOP namespace for HTTP operations (Hardened Engine)"""

    def _sending_request(self):
        if self.rawhttp:
            return RawHttp.sending_rawhttp(self)
        else:
            return NormHttp.sending_normhttp(self)

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        return False


class request(HTTPClient):
    pass
