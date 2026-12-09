package packet

// RequestPacket is a mirror of the dictionary that Python sends
type RequestPacket struct {
	MsgID         string            `json:"msg_id"`              // ID Requests are random and automatically generated.
	Primitive     string            `json:"primitive"`           // Special flag to mark the protocol used
	Go            int               `json:"goroutine"`           // Allocate the number of Goroutines
	UA            string            `json:"user-agent"`          // User-Agent Random or Input
	
	// HTTP
	Method        string            `json:"method,omitempty"`    // GET, POST, PUT, DELETE, ...
	URL           string            `json:"url,omitempty"`       // https / http
	Body          string            `json:"body,omitempty"`      // The body can be anything including the payload
	Headers       map[string]string `json:"headers,omitempty"`   // Header can be customized if socket

	// DNS
    Domain        string            `json:"domain,omitempty"`    // example.com
    Type          string            `json:"type,omitempty"`      // A, AAAA, MX, TXT, ...
    Protocol      string            `json:"protocol,omitempty"`  // udp, tcp, ...

	// Socket
	AF            any               `json:"addr-fam,omitempty"`  // AF_INET, AF_INET6, AF_UNIX, ...
	SType         any               `json:"stype,omitempty"`     // SOCK_STREAM, SOCK_DGRAM, ...
	SProto        any               `json:"sproto,omitempty"`    // IPPROTO_TCP, ...
	OptLevel      any               `json:"opt-level,omitempty"` // SOL_SOCKET, ...
	OptName       any               `json:"opt-name,omitempty"`  // SO_REUSEADDR, SO_REUSEPORT, ...
	OptVal        int               `json:"opt-value,omitempty"` // Value Integer
	Flags         any               `json:"flags,omitempty"`     // MSG_OOB, MSG_MORE, ...
	How           any               `json:"how,omitempty"`       // SHUT_RDWR, SHUT_WR, SHUT_RD
	UdsPath       *string           `json:"uds-path,omitempty"`  // contains: @socket_fd_* Unix Domain Socket

	FlowInfo      int               `json:"flowinfo,omitempty"`  // IPv6
	ScopeID       int               `json:"scope_id,omitempty"`  // IPv6

	CltFD         int               `json:"client-fd,omitempty"` // Client FD Socket Accept

	// Standard parameters
	Host          *string           `json:"host,omitempty"`      // URL / IP / Domain
	Ip            string            `json:"ip,omitempty"`        // 127.0.0.1
	Port          *int              `json:"port,omitempty"`      // PORT 1 - 65535
	Serv          *any              `json:"service,omitempty"`   // interface{}
	
	// General parameters
	Timeout       float64           `json:"timeout,omitempty"`   // float / default
	RawMode       bool              `json:"rawmode,omitempty"`   // True / False
	Redirect      bool              `json:"redirect,omitempty"`  // True / False
	Verify        bool              `json:"verify,omitempty"`    // True / False
	InfoTLS       bool              `json:"info_tls,omitempty"`  // True / False
	RateLimit     int               `json:"ratelimit,omitempty"` // 0 = Unlimited
	Frl           int               `json:"frate,omitempty"`     // Fallback Ratelimit if encounter WAF/429
	Retry         int               `json:"retry,omitempty"`     // Retry connection
	Encoding      string            `json:"encoding,omitempty"`  // Hex
	Buffer        int               `json:"buffer,omitempty"`    // Limit Read Buffer
	SessionID     string            `json:"session_id,omitempty"`// Session ID to use the same connection
	KeepAlive     bool              `json:"keep-alive,omitempty"`// Keep-Alive to determine whether a stream connection is active or not.
	CloseSess     bool              `json:"close-session"`       // Boolean to close active session.
	Mode          string            `json:"mode,omitempty"`      // To determine which mode you want to use.
	Data          string            `json:"data,omitempty"`      // This data is encoded to b64 and string before entering json
	BackLog       int               `json:"backlog,omitempty"`   // Contains free integer numbers
	File          string            `json:"file,omitempty"`      // Files in the form of video.mp4, foto.jpg, etc.
	Flag          bool              `json:"flag,omitempty"`      // Accepts boolean True/False.
	Offset        int               `json:"offset,omitempty"`    // Starting from the smallest number
	Count         int               `json:"count,omitempty"`     // Calculating size with numbers
	
	// Custom TLS family
	TLSKey        string            `json:"tls-key,omitempty"`   // TLSKey = Can path can raw pem
	TLSCert       string            `json:"tls-cert,omitempty"`  // TLSCer = Can path can raw pem
	TLSCA         string            `json:"tls-ca,omitempty"`    // TLSCA  = Can path can raw pem
}

// ResponsePacket
type ResponsePacket struct {
	MsgID         string            `json:"msg_id"`              // Response ID uses the same ID as Requests.
	Status        string            `json:"status"`              // ERROR / SUCCESS / TIMEOUT / ...
	Message       string            `json:"message,omitempty"`   // Error message or success message
	Data          interface{}       `json:"data,omitempty"`      // Free data (can be map, array, string)
}
