package kjarni

import (
	"errors"
	"os"
	"path/filepath"
	"slices"
	"testing"
	"unsafe"
)

func requireSpeaker(t *testing.T) {
	t.Helper()
	if err := ensureInit(); err != nil {
		t.Fatalf("ensureInit: %v", err)
	}
	if _speakerNewSym == 0 {
		t.Skip("embedded library lacks kjarni_speaker_new; stage freshly built kjarni_ffi to run")
	}
}

// tinySpeaker loads the tiny random Kokoro the engine's tests use: voices
// tiny_a and tiny_b, and no English dictionaries, so it speaks phonemes only.
func tinySpeaker(t *testing.T, voice string) (*Speaker, error) {
	t.Helper()
	requireSpeaker(t)
	dir := filepath.Join("..", "..", "..", "..", "crates", "kjarni-models", "src", "models", "kokoro", "testdata")
	if _, err := os.Stat(dir); err != nil {
		t.Skip("the tiny Kokoro is not in this checkout")
	}
	return NewSpeaker("", WithModelPath(dir), WithVoice(voice), WithFallback(false), WithQuiet(true))
}

func wantErrorCode(t *testing.T, err error, code ErrorCode) {
	t.Helper()
	var ke *KjarniError
	if !errors.As(err, &ke) || ke.Code != code {
		t.Fatalf("got %v, want a *KjarniError with code %d", err, code)
	}
}

func TestSpeakerStructSizes(t *testing.T) {
	if unsafe.Sizeof(uintptr(0)) != 8 {
		t.Skip("sizes are for 64-bit builds")
	}
	if got := unsafe.Sizeof(ffiSpeakerConfig{}); got != 64 {
		t.Errorf("ffiSpeakerConfig is %d bytes, want 64", got)
	}
	if got := unsafe.Offsetof(ffiSpeakerConfig{}.Seed); got != 48 {
		t.Errorf("Seed is at %d, want 48", got)
	}
	if got := unsafe.Sizeof(ffiSpeakOptions{}); got != 16 {
		t.Errorf("ffiSpeakOptions is %d bytes, want 16", got)
	}
	if got := unsafe.Sizeof(ffiAudio{}); got != 24 {
		t.Errorf("ffiAudio is %d bytes, want 24", got)
	}
}

func TestSpeakerSpeaksPhonemes(t *testing.T) {
	s, err := tinySpeaker(t, "tiny_a")
	if err != nil {
		t.Fatalf("NewSpeaker: %v", err)
	}
	defer s.Close()

	const hello = "həlˈO wˈɜɹld."
	speech, err := s.SpeakPhonemes(hello, "", 0)
	if err != nil {
		t.Fatalf("SpeakPhonemes: %v", err)
	}
	if speech.SampleRate != 24000 || s.SampleRate() != 24000 || len(speech.Samples) == 0 {
		t.Fatalf("got %d samples at %d Hz", len(speech.Samples), speech.SampleRate)
	}
	if speech.Duration() <= 0 {
		t.Errorf("Duration = %v", speech.Duration())
	}
	again, _ := s.SpeakPhonemes(hello, "", 0)
	if !slices.Equal(again.Samples, speech.Samples) {
		t.Error("the same phonemes gave different audio")
	}
	fast, _ := s.SpeakPhonemes(hello, "", 2)
	if len(fast.Samples) >= len(speech.Samples) {
		t.Errorf("speed 2 gave %d samples, speed 1 %d", len(fast.Samples), len(speech.Samples))
	}
	other, _ := s.SpeakPhonemes(hello, "tiny_b", 0)
	if slices.Equal(other.Samples, speech.Samples) {
		t.Error("another voice gave the same audio")
	}

	wav, err := speech.WAV()
	if err != nil || len(wav) != 44+2*len(speech.Samples) || string(wav[:4]) != "RIFF" {
		t.Fatalf("WAV = %d bytes, %v", len(wav), err)
	}
	path := filepath.Join(t.TempDir(), "hello.wav")
	if err := speech.Save(path); err != nil {
		t.Fatalf("Save: %v", err)
	}
	if saved, _ := os.ReadFile(path); !slices.Equal(saved, wav) {
		t.Error("the saved file is not the WAV")
	}

	voices, err := s.Voices()
	if err != nil || !slices.Equal(voices, []string{"tiny_a", "tiny_b"}) {
		t.Errorf("Voices = %q, %v", voices, err)
	}
}

func TestSpeakerRefusesBadInput(t *testing.T) {
	s, err := tinySpeaker(t, "tiny_a")
	if err != nil {
		t.Fatalf("NewSpeaker: %v", err)
	}
	defer s.Close()

	_, err = s.SpeakPhonemes("ɐ", "af_nobody", 0)
	wantErrorCode(t, err, ErrInvalidConfig)
	_, err = s.SpeakPhonemes("  ", "", 0)
	wantErrorCode(t, err, ErrInvalidConfig)
	// tiny_a speaks no language Kjarni reads text in.
	_, err = s.Speak("Hello.")
	wantErrorCode(t, err, ErrInvalidConfig)
	_, err = s.Phonemes("Hello.", "")
	wantErrorCode(t, err, ErrInvalidConfig)
	err = s.Stream("Hello.", "", 0, func(*Speech) bool { return true })
	wantErrorCode(t, err, ErrInvalidConfig)

	_, err = tinySpeaker(t, "af_nobody")
	wantErrorCode(t, err, ErrInvalidConfig)

	s.Close()
	if _, err := s.Speak("Hello."); err == nil {
		t.Error("a closed speaker spoke")
	}
}

func TestSpeakerPronunciationsAreChecked(t *testing.T) {
	s, err := tinySpeaker(t, "tiny_a")
	if err != nil {
		t.Fatalf("NewSpeaker: %v", err)
	}
	defer s.Close()
	if err := s.Pronounce("Kjarni", "/kjˈɑɹni/"); err != nil {
		t.Fatalf("Pronounce: %v", err)
	}
	err = s.Pronounce("Kjarni", "/kjˈɑɹnʏ/")
	wantErrorCode(t, err, ErrInvalidConfig)
	err = s.LoadLexicon(filepath.Join(t.TempDir(), "missing.txt"))
	wantErrorCode(t, err, ErrInvalidConfig)
}

func TestSpeakerReadsWordsAsGiven(t *testing.T) {
	requireSpeaker(t)
	if ok, _ := IsModelDownloaded("kokoro-82m"); !ok {
		t.Skip("skipping: kokoro-82m is not downloaded")
	}
	file := filepath.Join(t.TempDir(), "names.txt")
	if err := os.WriteFile(file, []byte("# names\nKokoro  /kˈOkəɹO/\nNguyen  win\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	s, err := NewSpeaker("", WithFallback(false), WithQuiet(true))
	if err != nil {
		t.Fatalf("NewSpeaker: %v", err)
	}
	defer s.Close()
	if err := s.LoadLexicon(file); err != nil {
		t.Fatalf("LoadLexicon: %v", err)
	}
	if err := s.Pronounce("Kjarni", "/kjˈɑɹni/"); err != nil {
		t.Fatalf("Pronounce: %v", err)
	}
	for text, want := range map[string]string{
		"Kokoro's voice reads Kjarni and Nguyen.": "kˈOkəɹOz vˈYs ɹˈidz kjˈɑɹni ænd wˈɪn.",
		"I [read](+2) about [Kokoro](/kˈOkəɹO/).": "ˌI ɹˈɛd əbˈWt kˈOkəɹO.",
	} {
		if p, err := s.Phonemes(text, ""); err != nil || p != want {
			t.Errorf("Phonemes(%q) = %q, %v; want %q", text, p, err, want)
		}
	}
}

func TestSpeakerKokoro82m(t *testing.T) {
	requireSpeaker(t)
	if ok, _ := IsModelDownloaded("kokoro-82m"); !ok {
		t.Skip("skipping: kokoro-82m is not downloaded")
	}
	s, err := NewSpeaker("", WithFallback(false), WithQuiet(true))
	if err != nil {
		t.Fatalf("NewSpeaker: %v", err)
	}
	defer s.Close()

	if p, err := s.Phonemes("Hello world.", ""); err != nil || p != "həlˈO wˈɜɹld." {
		t.Errorf("Phonemes = %q, %v", p, err)
	}
	speech, err := s.Speak("Hello world.")
	if err != nil {
		t.Fatalf("Speak: %v", err)
	}
	if d := speech.Duration().Seconds(); d < 1 || d > 3 {
		t.Errorf("Hello world. lasts %.2f s", d)
	}
	voices, err := s.Voices()
	if err != nil || len(voices) != 54 || !slices.Contains(voices, "af_heart") || !slices.Contains(voices, "bm_george") {
		t.Errorf("Voices = %d voices, %v", len(voices), err)
	}

	var pieces []*Speech
	text := "The quick brown fox jumps over the lazy dog. "
	for range 4 {
		text += text
	}
	err = s.Stream(text, "", 0, func(p *Speech) bool {
		pieces = append(pieces, p)
		return len(pieces) < 2
	})
	if err != nil || len(pieces) != 2 || pieces[0].SampleRate != 24000 || len(pieces[1].Samples) == 0 {
		t.Errorf("Stream gave %d pieces, %v", len(pieces), err)
	}
}
