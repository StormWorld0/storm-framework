from .state_build import IPCPayloadBuilder
from .response import SocketResponse, PrivateResponse
from ...endpoint import CRS


class ListenResolv:
    """Special class to handle Resolver Listener"""

    def getsockname(self) -> tuple[str, int]:
        """Get local socket IP"""
        self._ensure_open("getsockname")
        packet = IPCPayloadBuilder.build(
            state=self.state,
            cfd=self._cfd,
            mode="getsockname",
        )
        resp = PrivateResponse(CRS.send(packet))
        return resp.local_ip

    def getpeername(self) -> tuple[str, int]:
        """Get socket server IP"""
        self._ensure_open("getpeername")
        packet = IPCPayloadBuilder.build(
            state=self.state,
            cfd=self._cfd,
            mode="getpeername",
        )
        resp = PrivateResponse(CRS.send(packet))
        return resp.remote_ip
