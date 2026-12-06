from .base_exc import StormBaseException


class CRSRuntimeError(StormBaseException):
    def __init__(self, msg: str = None):
        super().__init__(msg)


class CRSException(StormBaseException):
    def __init__(self, msg: str = None):
        super().__init__(msg)


class CRSProtocolError(StormBaseException):
    def __init__(self, msg: str = None):
        super().__init__(msg)


class CRSKeyboardInterrupt(KeyboardInterrupt):
    def __init__(self, msg: str = None):
        super().__init__(msg)


class CRSBrokenError(StormBaseException):
    def __init__(self, msg: str = None):
        super().__init__(msg)


class CRSConnectionRefused(StormBaseException):
    def __init__(self, msg: str = None):
        super().__init__(msg)
