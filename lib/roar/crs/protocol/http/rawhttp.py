from .state_build import IPCPayloadBuilder
from .response import HTTPResponse
from ...endpoint import CRS


class RawHttp:
    """
    RawHttp sub-module to build HTTP request state (Fluent Interface).
    Each HTTP method will update `self.state` and return an instance of `HTTPState` (HTTPR).
    """

    def __init__(self, state: object):
        self._sending_rawhttp(state)

    def _sending_rawhttp(self, state: object) -> HTTPResponse:
        headers = state.headers
        if headers is None:
            headers = {}

        if not isinstance(headers, dict):
            raise TypeError(f"Headers must be a Dict, got {type(headers).__name__}")

        timeout = state.timeout
        if timeout <= 0:
            raise ValueError(f"Timeout must be greater than {timeout}")

        json = state.json
        body = state.body
        if json is not None:
            body = json.dumps(json)
        elif body is None:
            body = ""

        packet = IPCPayloadBuilder.build(
            method=state.method,
            url=state.url,
            headers=headers,
            body=body,
            timeout=timeout,
            rawhttp=state.rawhttp,
        )
        return HTTPResponse(CRS.send(packet))
