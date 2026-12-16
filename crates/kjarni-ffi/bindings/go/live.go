package kjarni

import (
	"errors"
	"runtime"
	"sync"
	"unsafe"

	"github.com/ebitengine/purego"
)

// LiveWord is a word heard live, and when it was spoken, in seconds from the
// start of the session.
type LiveWord struct {
	Text  string
	Start float32
	// IsFinal tells whether the word is settled. Words that are not come
	// last in a push and may still change: the next push's replace them.
	IsFinal bool
	// Speaker says who said it, with WithSpeakers: numbered from 0 in the
	// order the session's words first name them. Nil without speakers, when
	// no one was heard, and on a word not final that the speaker model has
	// not heard to its end. A word stays not final until it has, about a
	// second, and its speaker then does not change.
	Speaker *int
}

type ffiLiveWord struct {
	Start   float32
	IsFinal bool
	Speaker int8
	_       [2]byte // padding
	Text    uintptr
}

type ffiLiveWords struct {
	Words uintptr
	Len   uintptr
}

// LiveTranscription is a transcription fed audio as it is recorded, from
// Transcriber.Live. Close it when done; call Finish first for the words after
// the last of the audio.
type LiveTranscription struct {
	handle uintptr
	mu     sync.Mutex
	closed bool
}

// Live starts transcribing audio as it is recorded, such as from a microphone:
// push mono samples at sampleRate as they arrive and get back the words they
// complete. A Kyutai model, such as "kyutai-stt-1b-en-fr", gives each word
// once, final, about half a second behind the speech. Whisper and Qwen3-ASR
// give words tentative first and final a second or more later: a push returns
// the newly final words, then the tentative ones, which replace the previous
// push's.
//
// The session keeps the model loaded, so the transcriber may be closed first.
func (t *Transcriber) Live(sampleRate int) (*LiveTranscription, error) {
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.closed {
		return nil, errors.New("transcriber is closed")
	}
	if sampleRate <= 0 {
		return nil, errors.New("sample rate must be positive")
	}
	if _transcriberLiveSym == 0 {
		return nil, errors.New("this build of the kjarni library has no live transcription; update it")
	}
	var handle uintptr
	r1, _, _ := purego.SyscallN(_transcriberLiveSym, t.handle, uintptr(sampleRate), uintptr(unsafe.Pointer(&handle)))
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	l := &LiveTranscription{handle: handle}
	runtime.SetFinalizer(l, (*LiveTranscription).Close)
	return l, nil
}

// Push adds mono samples in -1..1 at the session's sample rate, any number at a
// time, and returns the words they complete, possibly none.
func (l *LiveTranscription) Push(samples []float32) ([]LiveWord, error) {
	l.mu.Lock()
	defer l.mu.Unlock()
	if l.closed {
		return nil, errors.New("live transcription is closed")
	}
	var data uintptr
	if len(samples) > 0 {
		data = uintptr(unsafe.Pointer(&samples[0]))
	}
	var raw ffiLiveWords
	r1, _, _ := purego.SyscallN(_livePushSym, l.handle, data, uintptr(len(samples)), uintptr(unsafe.Pointer(&raw)))
	runtime.KeepAlive(samples)
	words := takeLiveWords(raw)
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	return words, nil
}

// Finish ends the session and returns the words still to come. Pushing
// afterwards is an error.
func (l *LiveTranscription) Finish() ([]LiveWord, error) {
	l.mu.Lock()
	defer l.mu.Unlock()
	if l.closed {
		return nil, errors.New("live transcription is closed")
	}
	var raw ffiLiveWords
	r1, _, _ := purego.SyscallN(_liveFinishSym, l.handle, uintptr(unsafe.Pointer(&raw)))
	words := takeLiveWords(raw)
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	return words, nil
}

// Close releases the session. Safe to call more than once.
func (l *LiveTranscription) Close() error {
	l.mu.Lock()
	defer l.mu.Unlock()
	if l.closed {
		return nil
	}
	l.closed = true
	purego.SyscallN(_liveFreeSym, l.handle)
	l.handle = 0
	runtime.SetFinalizer(l, nil)
	return nil
}

// takeLiveWords copies the words out and frees them.
func takeLiveWords(raw ffiLiveWords) []LiveWord {
	defer callWithStruct(_liveWordsFreeSym, unsafe.Pointer(&raw), unsafe.Sizeof(raw))
	out := make([]LiveWord, raw.Len)
	if raw.Len > 0 {
		words := unsafe.Slice((*ffiLiveWord)(unsafe.Pointer(raw.Words)), raw.Len)
		for i, w := range words {
			out[i] = LiveWord{Text: goString(w.Text), Start: w.Start, IsFinal: w.IsFinal}
			if w.Speaker >= 0 {
				speaker := int(w.Speaker)
				out[i].Speaker = &speaker
			}
		}
	}
	return out
}
