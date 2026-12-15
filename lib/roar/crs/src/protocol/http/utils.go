package http

import (
	"io"
	"bytes"
	"strings"
	"encoding/json"
)

// ParseBody mendukung berbagai tipe data dari (bytes, string, reader, struct/json)
func ParseBody(body interface{}) (io.Reader, error) {
	if body == nil {
		return nil, nil
	}
	
	switch b := body.(type) {
	case string:
		if b == "" {
			return nil, nil
		}
		return strings.NewReader(b), nil
	case []byte:
		if len(b) == 0 {
			return nil, nil
		}
		return bytes.NewReader(b), nil
	case io.Reader:
		return b, nil
	default:
		data, err := json.Marshal(b)
		if err != nil {
			return nil, err
		}
		return bytes.NewReader(data), nil
	}
}
