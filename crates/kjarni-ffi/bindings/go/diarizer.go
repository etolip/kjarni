package kjarni

import (
	"errors"
	"runtime"
	"sync"
	"unsafe"

	"github.com/ebitengine/purego"
)

type ffiDiarizerConfig struct {
	MaxSpeakers uintptr
	Quiet       int32
	_           int32 // padding
}

type ffiSpeakerTurn struct {
	Start   float32
	End     float32
	Speaker uintptr
}

type ffiDiarization struct {
	Turns        uintptr
	Len          uintptr
	Speakers     uintptr
	DurationSecs float32
	_            int32 // padding
}

// SpeakerTurn is one stretch of speech by one speaker.
type SpeakerTurn struct {
	// Start and End are seconds from the start of the recording.
	Start, End float32
	// Speaker is numbered from 0 in the order speakers are first heard.
	Speaker int
}

// Diarization is who speaks when in a recording.
type Diarization struct {
	// Turns are sorted by start time, then speaker. Turns overlap where two
	// speakers talk at once.
	Turns []SpeakerTurn
	// Speakers is how many speakers are heard.
	Speakers int
	// Duration is the recording's length in seconds.
	Duration float32
}

// Diarizer says who speaks when in a recording, without a transcript, with
// NVIDIA's Nemotron 3 Diarization.
type Diarizer struct {
	handle uintptr
	mu     sync.Mutex
	closed bool
}

// NewDiarizer loads the speaker model, downloading it (about 400 MB) on first
// use. WithMaxSpeakers keeps the speakers heard longest; speech the model
// gives to anyone else goes to the kept speaker heard nearest it. WithQuiet
// hides download progress.
func NewDiarizer(opts ...Option) (*Diarizer, error) {
	if err := ensureInit(); err != nil {
		return nil, err
	}
	if _diarizerNewSym == 0 {
		return nil, errors.New("this Kjarni library has no diarization; update it")
	}
	o := applyOptions(opts)
	if o.maxSpeakers < 0 {
		return nil, errors.New("max speakers must be at least 1")
	}
	config := ffiDiarizerConfig{
		MaxSpeakers: uintptr(o.maxSpeakers),
		Quiet:       boolToInt(o.quiet),
	}
	var handle uintptr
	r1, _, _ := purego.SyscallN(_diarizerNewSym, uintptr(unsafe.Pointer(&config)), uintptr(unsafe.Pointer(&handle)))
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	return &Diarizer{handle: handle}, nil
}

// takeDiarization copies out and frees what the library wrote.
func takeDiarization(raw *ffiDiarization) *Diarization {
	defer callWithStruct(_diarizationFreeSym, unsafe.Pointer(raw), unsafe.Sizeof(*raw))
	d := &Diarization{
		Turns:    make([]SpeakerTurn, int(raw.Len)),
		Speakers: int(raw.Speakers),
		Duration: raw.DurationSecs,
	}
	if raw.Len == 0 || raw.Turns == 0 {
		return d
	}
	for i, t := range unsafe.Slice((*ffiSpeakerTurn)(unsafe.Pointer(raw.Turns)), int(raw.Len)) {
		d.Turns[i] = SpeakerTurn{Start: t.Start, End: t.End, Speaker: int(t.Speaker)}
	}
	return d
}

// DiarizeFile says who speaks when in an audio file (WAV, MP3, FLAC, OGG and
// others).
func (d *Diarizer) DiarizeFile(path string) (*Diarization, error) {
	d.mu.Lock()
	defer d.mu.Unlock()
	if d.closed {
		return nil, errors.New("diarizer is closed")
	}
	pathPtr, keepPath := cString(path)
	defer keepPath()
	var raw ffiDiarization
	r1, _, _ := purego.SyscallN(_diarizerDiarizeFileSym, d.handle, pathPtr, uintptr(unsafe.Pointer(&raw)))
	result := takeDiarization(&raw)
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	return result, nil
}

// Diarize says who speaks when in mono samples in -1..1 at any sample rate.
func (d *Diarizer) Diarize(samples []float32, sampleRate int) (*Diarization, error) {
	d.mu.Lock()
	defer d.mu.Unlock()
	if d.closed {
		return nil, errors.New("diarizer is closed")
	}
	if sampleRate <= 0 {
		return nil, errors.New("sample rate must be above 0")
	}
	var data uintptr
	if len(samples) > 0 {
		data = uintptr(unsafe.Pointer(&samples[0]))
	}
	var raw ffiDiarization
	r1, _, _ := purego.SyscallN(_diarizerDiarizeAudioSym, d.handle, data, uintptr(len(samples)),
		uintptr(sampleRate), uintptr(unsafe.Pointer(&raw)))
	runtime.KeepAlive(samples)
	result := takeDiarization(&raw)
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	return result, nil
}

// RTTM returns the turns as RTTM, the format pyannote and the DIHARD scoring
// tools read: one SPEAKER line a turn, fileID naming the recording, speakers
// as speaker_1, speaker_2 and so on.
func (r *Diarization) RTTM(fileID string) (string, error) {
	if err := ensureInit(); err != nil {
		return "", err
	}
	if _diarizationToRttmSym == 0 {
		return "", errors.New("this Kjarni library has no diarization; update it")
	}
	turns := make([]ffiSpeakerTurn, len(r.Turns))
	for i, t := range r.Turns {
		turns[i] = ffiSpeakerTurn{Start: t.Start, End: t.End, Speaker: uintptr(t.Speaker)}
	}
	raw := ffiDiarization{
		Len:          uintptr(len(turns)),
		Speakers:     uintptr(r.Speakers),
		DurationSecs: r.Duration,
	}
	if len(turns) > 0 {
		raw.Turns = uintptr(unsafe.Pointer(&turns[0]))
	}
	idPtr, keepID := cString(fileID)
	defer keepID()
	out, _, _ := purego.SyscallN(_diarizationToRttmSym, uintptr(unsafe.Pointer(&raw)), idPtr)
	runtime.KeepAlive(turns)
	if out == 0 {
		return "", errors.New("fileID is not valid UTF-8")
	}
	return takeString(out), nil
}

// Close releases the model. Safe to call more than once.
func (d *Diarizer) Close() error {
	d.mu.Lock()
	defer d.mu.Unlock()
	if d.closed {
		return nil
	}
	d.closed = true
	purego.SyscallN(_diarizerFreeSym, d.handle)
	d.handle = 0
	return nil
}
