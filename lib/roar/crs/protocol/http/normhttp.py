from typing import Any

from .state_build import IPCPayloadBuilder
from .response import HTTPResponse
from .method_norm import NormMethod
from ...endpoint import CRS


class NormHttp(NormMethod):
    """Collection of normal http function methods"""

    def _set_state(self, state) -> HTTPResponse:
        """
        Internal dispatcher to validate and update centrally.
        """
        headers = state.headers
        if headers is None:
            headers = {}

        json = state.json
        body = state.body
        if json is not None:
            body = json.dumps(json)
        elif body is None:
            body = ""

        if not isinstance(headers, dict):
            raise TypeError(f"Headers must be a Dict, got {type(headers).__name__}")

        redirect = state.redirect
        verify = state.verify
        info_tls = state.info_tls
        bool_opts = {"redirect": redirect, "verify": verify, "tls": info_tls}
        for k, v in bool_opts.items():
            if v is not None:
                if not isinstance(v, bool):
                    raise TypeError(
                        f"Option '{k}' must be a boolean, got {type(v).__name__}"
                    )

        retry = state.retry
        if retry is not None:
            if isinstance(retry, bool):
                raise TypeError("Retry only accepts int not boolean")
            if not isinstance(retry, int):
                raise TypeError(
                    f"Option 'retry' must be an integer, got {type(retry).__name__}"
                )
            if retry < 0 or retry > 100:
                raise ValueError("Option 'retry' must be between 0 and 100")

        cert = state.cert
        if cert is not None:
            if not isinstance(cert, str):
                raise TypeError(
                    f"Option 'cert' must be string, got {type(cert).__name__}"
                )

        key = state.key
        if key is not None:
            if not isinstance(key, str):
                raise TypeError(f"Option 'key' must be string, got {type(key).__name__}")

        ca = state.ca
        if ca is not None:
            if not isinstance(ca, str):
                raise TypeError(f"Option 'ca' must be string, got {type(ca).__name__}")

        timeout = state.timeout
        if timeout <= 0:
            raise ValueError(f"Timeout must be greater than {timeout}")

        packet = IPCPayloadBuilder.build(
            method=state.method,
            url=url,
            headers=headers,
            body=body,
            timeout=timeout,
            retry=retry,
            redirect=redirect,
            verify=verify,
            info_tls=info_tls,
            cert=cert,
            key=key,
            ca=ca,
            rawhttp=state.rawhttp,
        )
        return HTTPResponse(CRS.send(packet))
