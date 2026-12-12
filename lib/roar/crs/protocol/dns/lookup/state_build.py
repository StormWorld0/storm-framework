# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author zxelzy


class IPCPayloadBuilder:
    """Data Marshalling & Data Transformation."""

    @staticmethod
    def build(
        state: DNState,
        domain: str | None = None,
        type: str | None = None,
        protocol: str | None = None,
        timeout: int | float | None = None,
    ) -> dict:
        return {
            "primitive": "DNS",
            "mode": "DNSLookup",
            "domain": domain,
            "type": type,
            "protocol": protocol,
            "timeout": timeout,
        }
