package http

import (
	"net/http"
	"net/url"
	"errors"
	"time"
	"net"
	"github.com/projectdiscovery/retryablehttp-go"
	"github.com/StormWorld0/storm-framework/lib/roar/crs/src/packet"
)

func ExecuteStandard(req packet.RequestPacket, timeout time.Duration) packet.ResponsePacket {
	retryOptions := retryablehttp.DefaultOptionsSingle
	retryOptions.Timeout = timeout
	retryOptions.RetryMax = req.Retry

	client := retryablehttp.NewClient(retryOptions)

	parsedURL, err := url.Parse(req.URL)
	if err != nil {
		return BuildErrorResponse("H-ERROR", "retryablehttp", "Invalid URL: "+err.Error())
	}

	tlsCfg, err := buildCustomTLSConfig(req)
	if err != nil {
		return BuildErrorResponse("H-ERROR", "retryablehttp", err.Error()) 
	}
	
	// Transport Architecture for resource optimization and TLS handling
	client.HTTPClient.Transport = &http.Transport{
		Proxy: http.ProxyFromEnvironment,
		TLSClientConfig:       tlsCfg,
		MaxIdleConns:          100,
		MaxIdleConnsPerHost:   10,
		IdleConnTimeout:       90 * time.Second,
		ExpectContinueTimeout: 1 * time.Second,
	}

	if !req.Redirect {
		client.HTTPClient.CheckRedirect = func(r *http.Request, via []*http.Request) error {
			return http.ErrUseLastResponse
		}
	}

	bodyReader, err := ParseBody(req.Encoding, req.Body)
	if err != nil {
		return BuildErrorResponse("H-ERROR", "retryablehttp", "Body parse error: "+err.Error())
	}

	httpReq, err := retryablehttp.NewRequest(req.Method, req.URL, bodyReader)
	if err != nil {
		return BuildErrorResponse("H-ERROR", "retryablehttp", "Request creation failed: "+err.Error())
	}

	httpReq.Header.Set("Host", parsedURL.Host)
	httpReq.Header.Set("User-Agent", GetUserAgent(req.UA))
	for key, value := range req.Headers {
        httpReq.Header.Set(key, value)
    }

	resp, err := client.Do(httpReq)
	if err != nil {
		var netErr net.Error
		if errors.As(err, &netErr) && netErr.Timeout() {
			return BuildErrorResponse("H-TIMEOUT", "retryablehttp", "Execution failed: "+err.Error())
		}
		return BuildErrorResponse("H-ERROR", "retryablehttp", "Execution failed: "+err.Error())
	}
	defer resp.Body.Close()

	return BuildSuccessResponse(resp, req.InfoTLS, "retryablehttp")
}
