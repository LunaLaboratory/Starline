package cel

import (
	"fmt"
	"strconv"
)

// parseNumber converts a numeric literal to int64 when it is integral and
// to float64 otherwise, mirroring CEL's int/double distinction.
func parseNumber(text string) (any, error) {
	if i, err := strconv.ParseInt(text, 10, 64); err == nil {
		return i, nil
	}
	f, err := strconv.ParseFloat(text, 64)
	if err != nil {
		return nil, fmt.Errorf("cel: invalid number %q", text)
	}
	return f, nil
}
