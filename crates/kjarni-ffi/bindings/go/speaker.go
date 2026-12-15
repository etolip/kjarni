package kjarni

import (
	"errors"
	"os"
	"runtime"
	"sync"
	"time"
	"unsafe"

	"github.com/ebitengine/purego"
)

type ffiSpeakerConfig struct {
	Device    int32
	_         int32 // padding
	CacheDir  uintptr
	ModelName uintptr
	ModelPath uintptr
	Voice     uintptr
	Speed     float32
	Fallback  int32
	Seed      uint64
	Quiet     int32
	_2        int32 // padding
}

type ffiSpeakOptions struct {
	Voice uintptr
	Speed float32
	_     int32 // padding
}

type ffiAudio struct {
	Samples    uintptr
	Len        uintptr
	SampleRate uint32
	_          uint32 // padding
}

// Speech is mono audio from a Speaker.
type Speech struct {
	// Samples are in -1..1.
	Samples    []float32
	SampleRate int
}

// Duration is how long the audio lasts.
func (s *Speech) Duration() time.Duration {
	if s.SampleRate <= 0 {
		return 0
	}
	return time.Duration(float64(len(s.Samples)) / float64(s.SampleRate) * float64(time.Second))
}

// WAV returns the audio as a mono 16-bit PCM WAV file.
func (s *Speech) WAV() ([]byte, error) {
	if err := ensureInit(); err != nil {
		return nil, err
	}
	if _audioToWavSym == 0 {
		return nil, errors.New("this Kjarni library has no text to speech; update it")
	}
	audio := ffiAudio{Len: uintptr(len(s.Samples)), SampleRate: uint32(s.SampleRate)}
	if len(s.Samples) > 0 {
		audio.Samples = uintptr(unsafe.Pointer(&s.Samples[0]))
	}
	out := make([]byte, 44+2*len(s.Samples))
	var written uintptr
	r1, _, _ := purego.SyscallN(_audioToWavSym, uintptr(unsafe.Pointer(&audio)),
		uintptr(unsafe.Pointer(&out[0])), uintptr(len(out)), uintptr(unsafe.Pointer(&written)))
	runtime.KeepAlive(s.Samples)
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	return out[:written], nil
}

// Save writes the audio to path as a mono 16-bit PCM WAV file.
func (s *Speech) Save(path string) error {
	wav, err := s.WAV()
	if err != nil {
		return err
	}
	return os.WriteFile(path, wav, 0o644)
}

// Speaker speaks English text with Kokoro-82M, at 24 kHz. af_heart and the
// other a… voices speak American English, and the b… voices British; voices
// in other languages speak phonemes.
type Speaker struct {
	handle uintptr
	mu     sync.Mutex
	closed bool
}

// NewSpeaker loads a text-to-speech model, downloading it on first use, with
// byt5-g2p unless WithFallback(false). Pass "" for kokoro-82m, the only one in
// the registry. WithModelPath loads Kokoro from a folder instead; text needs
// the English dictionaries kjarni-ai/Kokoro-82M has, phonemes do not.
// WithVoice, WithSpeed and WithSeed set what a call without its own uses.
func NewSpeaker(model string, opts ...Option) (*Speaker, error) {
	if err := ensureInit(); err != nil {
		return nil, err
	}
	if _speakerNewSym == 0 {
		return nil, errors.New("this Kjarni library has no text to speech; update it")
	}
	o := applyOptions(opts)

	modelPtr, keepModel := cStringOrNull(model)
	defer keepModel()
	cacheDir, keepCacheDir := cStringOrNull(o.cacheDir)
	defer keepCacheDir()
	modelPath, keepModelPath := cStringOrNull(o.modelPath)
	defer keepModelPath()
	voice, keepVoice := cStringOrNull(o.voice)
	defer keepVoice()

	config := ffiSpeakerConfig{
		Device:    deviceCode(o.device),
		CacheDir:  cacheDir,
		ModelName: modelPtr,
		ModelPath: modelPath,
		Voice:     voice,
		Speed:     o.speed,
		Fallback:  boolToInt(!o.noFallback),
		Seed:      o.seed,
		Quiet:     boolToInt(o.quiet),
	}
	var handle uintptr
	r1, _, _ := purego.SyscallN(_speakerNewSym, uintptr(unsafe.Pointer(&config)), uintptr(unsafe.Pointer(&handle)))
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	return &Speaker{handle: handle}, nil
}

// Speak returns English text spoken in the speaker's voice and speed. Long
// text is spoken a few sentences at a time and joined.
func (s *Speaker) Speak(text string) (*Speech, error) {
	return s.SpeakWith(text, "", 0)
}

// SpeakWith returns English text spoken in voice's English, American for a…
// voices and British for b…, at speed, above 1 faster. "" and 0 are the
// speaker's own. A voice in another language, empty text or an unknown voice
// fail with ErrInvalidConfig.
func (s *Speaker) SpeakWith(text, voice string, speed float32) (*Speech, error) {
	return s.speak(_speakerSpeakSym, text, voice, speed)
}

// SpeakPhonemes returns phonemes, as Phonemes gives them or in another
// language's symbols Kokoro knows, spoken in any voice. "" and 0 are the
// speaker's voice and speed.
func (s *Speaker) SpeakPhonemes(phonemes, voice string, speed float32) (*Speech, error) {
	return s.speak(_speakerSpeakPhonemesSym, phonemes, voice, speed)
}

func (s *Speaker) speak(sym uintptr, input, voice string, speed float32) (*Speech, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return nil, errors.New("speaker is closed")
	}

	inputPtr, keepInput := cString(input)
	defer keepInput()
	voicePtr, keepVoice := cStringOrNull(voice)
	defer keepVoice()
	options := ffiSpeakOptions{Voice: voicePtr, Speed: speed}
	var audio ffiAudio
	r1, _, _ := purego.SyscallN(sym, s.handle, inputPtr, uintptr(unsafe.Pointer(&options)),
		uintptr(unsafe.Pointer(&audio)))
	defer callWithStruct(_audioFreeSym, unsafe.Pointer(&audio), unsafe.Sizeof(audio))
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	return &Speech{Samples: copyFloats(audio.Samples, audio.Len), SampleRate: int(audio.SampleRate)}, nil
}

// Stream speaks English text a few sentences at a time, as SpeakWith does,
// calling onPiece with each piece as soon as it is made, so playing can start
// before the rest is made. Return false from onPiece to stop. A panic in
// onPiece stops the speaking and is raised again here.
func (s *Speaker) Stream(text, voice string, speed float32, onPiece func(*Speech) bool) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return errors.New("speaker is closed")
	}

	textPtr, keepText := cString(text)
	defer keepText()
	voicePtr, keepVoice := cStringOrNull(voice)
	defer keepVoice()
	options := ffiSpeakOptions{Voice: voicePtr, Speed: speed}
	state := &speechState{fn: onPiece}
	cb, userData, release := registerSpeech(state)
	r1, _, _ := purego.SyscallN(_speakerStreamSym, s.handle, textPtr, uintptr(unsafe.Pointer(&options)),
		cb, userData, 0)
	release()
	if state.panicked {
		panic(state.panicValue)
	}
	if code := int32(r1); code != 0 {
		return lastError(code)
	}
	return nil
}

// Pronounce reads word as how says, ahead of the built-in dictionaries:
// phonemes between slashes, such as "/kjˈɑɹni/", or another spelling, such as
// "kyarnee". The word is found as dictionary words are, capitalised or not and
// with endings such as "'s". Phonemes with a symbol Kokoro has no sound for
// give ErrInvalidConfig.
//
// Text can also give a pronunciation where a word is used:
// "[Kjarni](/kjˈɑɹni/)", or "[read](+2)" for more stress.
func (s *Speaker) Pronounce(word, how string) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return errors.New("speaker is closed")
	}
	if _speakerPronounceSym == 0 {
		return errors.New("this Kjarni library cannot take pronunciations; update it")
	}
	wordPtr, keepWord := cString(word)
	defer keepWord()
	howPtr, keepHow := cString(how)
	defer keepHow()
	r1, _, _ := purego.SyscallN(_speakerPronounceSym, s.handle, wordPtr, howPtr)
	if code := int32(r1); code != 0 {
		return lastError(code)
	}
	return nil
}

// LoadLexicon is Pronounce for each word in a dictionary file: one word per
// line, then "/phonemes/" or another spelling; a line starting with "#" is
// skipped. A bad line adds none of the file's words.
func (s *Speaker) LoadLexicon(path string) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return errors.New("speaker is closed")
	}
	if _speakerLoadLexiconSym == 0 {
		return errors.New("this Kjarni library cannot load a lexicon; update it")
	}
	pathPtr, keepPath := cString(path)
	defer keepPath()
	r1, _, _ := purego.SyscallN(_speakerLoadLexiconSym, s.handle, pathPtr)
	if code := int32(r1); code != 0 {
		return lastError(code)
	}
	return nil
}

// Phonemes returns the phonemes Kokoro reads for English text in voice's
// English: American for a… voices, British for b…. "" is the speaker's voice.
func (s *Speaker) Phonemes(text, voice string) (string, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return "", errors.New("speaker is closed")
	}

	textPtr, keepText := cString(text)
	defer keepText()
	voicePtr, keepVoice := cStringOrNull(voice)
	defer keepVoice()
	var out uintptr
	r1, _, _ := purego.SyscallN(_speakerPhonemesSym, s.handle, textPtr, voicePtr, uintptr(unsafe.Pointer(&out)))
	if code := int32(r1); code != 0 {
		return "", lastError(code)
	}
	return takeString(out), nil
}

// Voices returns the speaker's voices, by name: "af_heart", "bm_george" and
// the rest.
func (s *Speaker) Voices() ([]string, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return nil, errors.New("speaker is closed")
	}

	var arr ffiStringArray
	r1, _, _ := purego.SyscallN(_speakerVoicesSym, s.handle, uintptr(unsafe.Pointer(&arr)))
	if code := int32(r1); code != 0 {
		return nil, lastError(code)
	}
	defer callWithStruct(_stringArrayFreeSym, unsafe.Pointer(&arr), unsafe.Sizeof(arr))

	out := make([]string, int(arr.Len))
	if arr.Len == 0 || arr.Strings == 0 {
		return out, nil
	}
	for i, p := range unsafe.Slice((*uintptr)(unsafe.Pointer(arr.Strings)), int(arr.Len)) {
		out[i] = goString(p)
	}
	return out, nil
}

// SampleRate returns the samples per second of the speaker's audio.
func (s *Speaker) SampleRate() int {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return 0
	}
	r1, _, _ := purego.SyscallN(_speakerSampleRateSym, s.handle)
	return int(uint32(r1))
}

// Close releases the model. Safe to call more than once.
func (s *Speaker) Close() error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return nil
	}
	s.closed = true
	purego.SyscallN(_speakerFreeSym, s.handle)
	s.handle = 0
	return nil
}

// copyFloats copies n floats the engine owns into Go memory.
func copyFloats(ptr, n uintptr) []float32 {
	out := make([]float32, int(n))
	if ptr != 0 && n > 0 {
		copy(out, unsafe.Slice((*float32)(unsafe.Pointer(ptr)), int(n)))
	}
	return out
}

// speechState is one Stream call's handler, and the panic it raised.
type speechState struct {
	fn         func(*Speech) bool
	panicked   bool
	panicValue any
}

// Speech callbacks share one trampoline, as streaming does: purego never
// releases a callback, and allows about two thousand per process.
var (
	speechOnce sync.Once
	speechCB   uintptr
	speechMu   sync.Mutex
	speechFns  = map[uintptr]*speechState{}
	speechNext uintptr
)

func registerSpeech(state *speechState) (cb uintptr, userData uintptr, release func()) {
	speechOnce.Do(func() {
		speechCB = purego.NewCallback(func(samples, n, sampleRate, userData uintptr) (more uintptr) {
			speechMu.Lock()
			s := speechFns[userData]
			speechMu.Unlock()
			if s == nil || s.panicked {
				return 0
			}
			// A panic cannot unwind through the C frames below; it is kept,
			// the speaking stopped, and raised again once the call returns.
			defer func() {
				if v := recover(); v != nil {
					s.panicked, s.panicValue = true, v
					more = 0
				}
			}()
			// The sample rate is 32 bits; the rest of its register is not defined.
			piece := &Speech{Samples: copyFloats(samples, n), SampleRate: int(uint32(sampleRate))}
			if s.fn(piece) {
				return 1
			}
			return 0
		})
	})
	speechMu.Lock()
	speechNext++
	id := speechNext
	speechFns[id] = state
	speechMu.Unlock()
	return speechCB, id, func() {
		speechMu.Lock()
		delete(speechFns, id)
		speechMu.Unlock()
	}
}
