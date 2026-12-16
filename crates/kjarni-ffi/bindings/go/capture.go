package kjarni

import (
	"errors"
	"io"
	"runtime"
	"sync"
	"time"
	"unsafe"

	"github.com/ebitengine/purego"
)

// AudioSource says where captured audio comes from.
type AudioSource int32

const (
	// SourceMicrophone is a microphone or other input.
	SourceMicrophone AudioSource = 0
	// SourceSystemAudio is what the computer plays: WASAPI loopback on
	// Windows, a process tap on macOS 14.2 or newer, the PulseAudio or
	// PipeWire monitor on Linux.
	SourceSystemAudio AudioSource = 1
	// SourceFile is an audio file played back at its own pace, as a device
	// would deliver it. The device is the file's path. Needs no audio
	// hardware.
	SourceFile AudioSource = 2
)

// AudioDevice is a device that can be captured from.
type AudioDevice struct {
	// Name is the name to open it by.
	Name string
	// Description is a longer description, empty when the system gives none.
	Description string
	IsDefault   bool
}

type ffiAudioDevice struct {
	Name        uintptr
	Description uintptr
	IsDefault   bool
	_           [7]byte // padding
}

type ffiAudioDevices struct {
	Devices uintptr
	Len     uintptr
}

type ffiCaptureConfig struct {
	Source     int32
	_          [4]byte // padding
	Device     uintptr
	SampleRate uint32
	_          [4]byte // padding
	WavPath    uintptr
}

var errNoCapture = errors.New("this build of the kjarni library has no audio capture; update it")

// AudioDevices lists the devices source can capture from. On Linux, ALSA's
// devices for the microphone and the default output's monitor for system
// audio.
func AudioDevices(source AudioSource) ([]AudioDevice, error) {
	if err := ensureInit(); err != nil {
		return nil, err
	}
	if _audioDevicesSym == 0 {
		return nil, errNoCapture
	}
	var raw ffiAudioDevices
	r1, _, _ := purego.SyscallN(_audioDevicesSym, uintptr(source), uintptr(unsafe.Pointer(&raw)))
	defer callWithStruct(_audioDevicesFreeSym, unsafe.Pointer(&raw), unsafe.Sizeof(raw))
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	out := make([]AudioDevice, raw.Len)
	if raw.Len > 0 {
		devices := unsafe.Slice((*ffiAudioDevice)(unsafe.Pointer(raw.Devices)), raw.Len)
		for i, d := range devices {
			out[i] = AudioDevice{Name: goString(d.Name), Description: goString(d.Description), IsDefault: d.IsDefault}
		}
	}
	return out, nil
}

// CaptureConfig says what to record.
type CaptureConfig struct {
	Source AudioSource
	// Device is the device by name or part of it, or "" for the default. For
	// SourceFile, the file's path.
	Device string
	// SampleRate is the rate samples are delivered at, resampled from the
	// device's. 0 means 16000.
	SampleRate int
	// WavPath, if set, also writes what is captured there, as 16-bit mono WAV.
	WavPath string
}

// Capture records the microphone, what the computer plays, or a file,
// delivering mono samples in -1..1 at a chosen rate. It records until stopped
// or closed, keeping up to ten minutes of what has not been read. Each
// capture is its own stream, so the microphone and system audio can be open
// at once and kept as separate tracks.
type Capture struct {
	handle uintptr
	mu     sync.Mutex
	closed bool
}

// NewCapture opens a source and starts recording. It fails with ErrDeviceLost
// when the device cannot be found or opened.
func NewCapture(config CaptureConfig) (*Capture, error) {
	if err := ensureInit(); err != nil {
		return nil, err
	}
	if _captureOpenSym == 0 {
		return nil, errNoCapture
	}
	if config.SampleRate < 0 {
		return nil, errors.New("sample rate must not be negative")
	}
	device, freeDevice := cStringOrNull(config.Device)
	defer freeDevice()
	wav, freeWav := cStringOrNull(config.WavPath)
	defer freeWav()
	raw := ffiCaptureConfig{
		Source:     int32(config.Source),
		Device:     device,
		SampleRate: uint32(config.SampleRate),
		WavPath:    wav,
	}
	var handle uintptr
	r1, _, _ := purego.SyscallN(_captureOpenSym, uintptr(unsafe.Pointer(&raw)), uintptr(unsafe.Pointer(&handle)))
	runtime.KeepAlive(&raw)
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	c := &Capture{handle: handle}
	runtime.SetFinalizer(c, (*Capture).Close)
	return c, nil
}

// SampleRate is the rate samples are delivered at.
func (c *Capture) SampleRate() int {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.closed {
		return 0
	}
	r1, _, _ := purego.SyscallN(_captureSampleRateSym, c.handle)
	return int(uint32(r1))
}

// DeviceName is the name of the device being recorded, or the file's path.
func (c *Capture) DeviceName() string {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.closed {
		return ""
	}
	r1, _, _ := purego.SyscallN(_captureDeviceNameSym, c.handle)
	return goString(r1)
}

// Read fills buf with what has been captured since the last read, waiting up
// to timeout for something, and says how many samples it wrote: 0 when
// nothing came in time. It returns io.EOF once the capture has stopped or a
// file has played to its end and everything has been read, and an error with
// ErrDeviceLost once the device has failed or gone away (samples from before
// that are read first).
func (c *Capture) Read(buf []float32, timeout time.Duration) (int, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.closed {
		return 0, errors.New("capture is closed")
	}
	if len(buf) == 0 {
		return 0, errors.New("buffer must hold at least one sample")
	}
	ms := timeout.Milliseconds()
	if ms < 0 {
		ms = 0
	}
	var n uintptr
	r1, _, _ := purego.SyscallN(_captureReadSym, c.handle, uintptr(unsafe.Pointer(&buf[0])),
		uintptr(len(buf)), uintptr(uint32(min(ms, int64(^uint32(0))))), uintptr(unsafe.Pointer(&n)))
	runtime.KeepAlive(buf)
	switch ErrorCode(int32(r1)) {
	case ErrOk:
		return int(n), nil
	case ErrTimeout:
		return 0, nil
	case ErrStreamEnded:
		return 0, io.EOF
	default:
		return 0, lastError(int32(r1))
	}
}

// Stop stops recording and finishes the WAV file. Samples not yet read can
// still be read. It fails if writing the WAV file did.
func (c *Capture) Stop() error {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.closed {
		return errors.New("capture is closed")
	}
	r1, _, _ := purego.SyscallN(_captureStopSym, c.handle)
	if code := int32(r1); code != 0 {
		return lastError(code)
	}
	return nil
}

// Close stops recording and releases the capture. Safe to call more than
// once.
func (c *Capture) Close() error {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.closed {
		return nil
	}
	c.closed = true
	purego.SyscallN(_captureFreeSym, c.handle)
	c.handle = 0
	runtime.SetFinalizer(c, nil)
	return nil
}
