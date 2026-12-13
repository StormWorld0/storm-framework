package socket

import (
	"golang.org/x/sys/unix"
)

// Normalize pointer to int or default
func parseConstant(input *int, defaultVal int) int {
	if input == nil {
		return defaultVal
	}
	return int(*input)
}

// --- PUBLIC API FUNCTIONS ---

func ParseAF(af *int) int {
	return parseConstant(af, 0)
}

func ParseSockType(stype *int) int {
	return parseConstant(stype, 0)
}

func ParseProtocol(proto *int) int {
	return parseConstant(proto, 0)
}

func ParseOptLevel(level *int) int {
	return parseConstant(level, unix.SOL_SOCKET)
}

func ParseOptName(name *int) int {
	return parseConstant(name, unix.SO_REUSEADDR)
}

func ParseFlags(flags *int) int {
	return parseConstant(flags, 0)
}

func ParseHow(how *int) int {
	return parseConstant(how, unix.SHUT_WR)
}
