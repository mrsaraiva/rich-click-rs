//go:build cgo

package richclick

import "fmt"

// ErrorCode is a stable rich-click-ffi result category.
type ErrorCode uint32

const (
	ErrorNullArgument               ErrorCode = 1
	ErrorInvalidArgument            ErrorCode = 2
	ErrorInvalidConfig              ErrorCode = 3
	ErrorSnapshot                   ErrorCode = 4
	ErrorUnsupportedSnapshotVersion ErrorCode = 5
	ErrorUnsupportedSnapshotFeature ErrorCode = 6
	ErrorLimitExceeded              ErrorCode = 7
	ErrorRender                     ErrorCode = 8
	ErrorPanic                      ErrorCode = 9
	ErrorUnsupported                ErrorCode = 10
	ErrorInvalidState               ErrorCode = 11

	// ErrorABIMismatch is local and covers unknown results or malformed native outputs.
	ErrorABIMismatch ErrorCode = ^ErrorCode(0)
)

// Error preserves the exact native result category.
type Error struct{ Code ErrorCode }

func (e *Error) Error() string {
	if e == nil {
		return "<nil>"
	}
	switch e.Code {
	case ErrorNullArgument:
		return "richclick: native null argument"
	case ErrorInvalidArgument:
		return "richclick: invalid argument"
	case ErrorInvalidConfig:
		return "richclick: invalid configuration"
	case ErrorSnapshot:
		return "richclick: invalid snapshot"
	case ErrorUnsupportedSnapshotVersion:
		return "richclick: unsupported snapshot version"
	case ErrorUnsupportedSnapshotFeature:
		return "richclick: unsupported snapshot feature"
	case ErrorLimitExceeded:
		return "richclick: limit exceeded"
	case ErrorRender:
		return "richclick: render failure"
	case ErrorPanic:
		return "richclick: native panic was contained"
	case ErrorUnsupported:
		return "richclick: unsupported operation"
	case ErrorInvalidState:
		return "richclick: invalid or closed state"
	case ErrorABIMismatch:
		return "richclick: ABI mismatch"
	default:
		return fmt.Sprintf("richclick: native error code %d", uint32(e.Code))
	}
}

func (e *Error) Is(target error) bool {
	t, ok := target.(*Error)
	return ok && e != nil && t != nil && e.Code == t.Code
}

var (
	ErrNullArgument               = &Error{ErrorNullArgument}
	ErrInvalidArgument            = &Error{ErrorInvalidArgument}
	ErrInvalidConfig              = &Error{ErrorInvalidConfig}
	ErrSnapshot                   = &Error{ErrorSnapshot}
	ErrUnsupportedSnapshotVersion = &Error{ErrorUnsupportedSnapshotVersion}
	ErrUnsupportedSnapshotFeature = &Error{ErrorUnsupportedSnapshotFeature}
	ErrLimitExceeded              = &Error{ErrorLimitExceeded}
	ErrRender                     = &Error{ErrorRender}
	ErrPanic                      = &Error{ErrorPanic}
	ErrUnsupported                = &Error{ErrorUnsupported}
	ErrInvalidState               = &Error{ErrorInvalidState}
	ErrABIMismatch                = &Error{ErrorABIMismatch}
)

func resultError(result uint32) error {
	if result == 0 {
		return nil
	}
	code := ErrorCode(result)
	if code >= ErrorNullArgument && code <= ErrorInvalidState {
		return &Error{code}
	}
	return ErrABIMismatch
}

// FailureError contains copied structured failure details and the native result.
type FailureError struct {
	Code           ErrorCode
	Domain         FailureDomain
	DetailCode     uint32
	SnapshotOffset *uint64
	FieldPath      string
	Diagnostic     string
}

func (e *FailureError) Error() string {
	if e == nil {
		return "<nil>"
	}
	if e.Diagnostic != "" {
		return fmt.Sprintf("%v: %s", &Error{e.Code}, e.Diagnostic)
	}
	return (&Error{e.Code}).Error()
}

func (e *FailureError) Unwrap() error {
	if e == nil {
		return nil
	}
	return &Error{e.Code}
}

// FailureDomain identifies which stage produced a structured failure.
type FailureDomain uint32

const (
	FailureNone FailureDomain = iota
	FailureArgument
	FailureConfig
	FailureSnapshot
	FailureRender
	FailurePanic
)
