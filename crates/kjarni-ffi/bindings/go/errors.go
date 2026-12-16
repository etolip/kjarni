package kjarni

import "fmt"

// ErrorCode represents error codes returned by the kjarni engine.
type ErrorCode int32

const (
	ErrOk              ErrorCode = 0
	ErrNullPointer     ErrorCode = 1
	ErrInvalidUtf8     ErrorCode = 2
	ErrModelNotFound   ErrorCode = 3
	ErrLoadFailed      ErrorCode = 4
	ErrInferenceFailed ErrorCode = 5
	ErrGpuUnavailable  ErrorCode = 6
	ErrInvalidConfig   ErrorCode = 7
	ErrCancelled       ErrorCode = 8
	ErrTimeout         ErrorCode = 9
	ErrStreamEnded     ErrorCode = 10
	// ErrPanic reports a panic in the native engine caught at the ABI boundary. The
	// operation failed and its outputs are undefined; the handle stays valid to Close.
	ErrPanic ErrorCode = 11
	// ErrModelNotDownloaded reports a model that is not in the cache while
	// automatic downloads are off (SetAutoDownload); download it first.
	ErrModelNotDownloaded ErrorCode = 12
	// ErrModelInUse reports a model loaded in this process, which cannot be
	// deleted or replaced until it is closed.
	ErrModelInUse ErrorCode = 13
	// ErrDeviceLost reports an audio device that could not be found or
	// opened, or that failed or went away while recording.
	ErrDeviceLost ErrorCode = 14
	ErrUnknown    ErrorCode = 255
)

// KjarniError is an error returned by the kjarni engine.
type KjarniError struct {
	Code    ErrorCode
	Message string
}

// Error returns the engine's message and error code.
func (e *KjarniError) Error() string {
	return fmt.Sprintf("kjarni: %s (code %d)", e.Message, e.Code)
}
