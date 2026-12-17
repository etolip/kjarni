package kjarni

import (
	"encoding/binary"
	"errors"
	"io"
	"math"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
	"time"
)

// writeTone writes half a second of a 440 Hz tone at a quarter of full scale,
// as 16-bit mono WAV at 16 kHz.
func writeTone(t *testing.T, dir string) string {
	t.Helper()
	const rate, n = 16000, 8000
	buf := make([]byte, 44+2*n)
	copy(buf, "RIFF")
	binary.LittleEndian.PutUint32(buf[4:], uint32(36+2*n))
	copy(buf[8:], "WAVEfmt ")
	binary.LittleEndian.PutUint32(buf[16:], 16)
	binary.LittleEndian.PutUint16(buf[20:], 1)
	binary.LittleEndian.PutUint16(buf[22:], 1)
	binary.LittleEndian.PutUint32(buf[24:], rate)
	binary.LittleEndian.PutUint32(buf[28:], rate*2)
	binary.LittleEndian.PutUint16(buf[32:], 2)
	binary.LittleEndian.PutUint16(buf[34:], 16)
	copy(buf[36:], "data")
	binary.LittleEndian.PutUint32(buf[40:], 2*n)
	for i := 0; i < n; i++ {
		s := int16(math.Round(8192 * math.Sin(2*math.Pi*440*float64(i)/rate)))
		binary.LittleEndian.PutUint16(buf[44+2*i:], uint16(s))
	}
	path := filepath.Join(dir, "tone.wav")
	if err := os.WriteFile(path, buf, 0o644); err != nil {
		t.Fatal(err)
	}
	return path
}

func TestCaptureFilePlaysBackUntilItEnds(t *testing.T) {
	dir := t.TempDir()
	tone := writeTone(t, dir)
	wav := filepath.Join(dir, "out.wav")
	c, err := NewCapture(CaptureConfig{Source: SourceFile, Device: tone, SampleRate: 16000, WavPath: wav})
	if err != nil {
		t.Fatalf("NewCapture: %v", err)
	}
	defer c.Close()
	if c.SampleRate() != 16000 || c.DeviceName() != tone {
		t.Fatalf("rate %d, name %q", c.SampleRate(), c.DeviceName())
	}
	buf := make([]float32, 300)
	var got []float32
	for {
		n, err := c.Read(buf, 5*time.Second)
		if errors.Is(err, io.EOF) {
			break
		}
		if err != nil {
			t.Fatalf("Read: %v", err)
		}
		got = append(got, buf[:n]...)
	}
	if err := c.Stop(); err != nil {
		t.Fatalf("Stop: %v", err)
	}
	if len(got) != 8000 {
		t.Fatalf("%d samples, want 8000", len(got))
	}
	var peak float32
	for _, s := range got {
		peak = max(peak, s)
	}
	if math.Abs(float64(peak)-0.25) > 0.01 {
		t.Fatalf("peak %v, want 0.25", peak)
	}
	if info, err := os.Stat(wav); err != nil || info.Size() != 44+2*8000 {
		t.Fatalf("WAV file: %v %v", info, err)
	}
}

func TestCaptureStopsAndEnds(t *testing.T) {
	c, err := NewCapture(CaptureConfig{Source: SourceFile, Device: writeTone(t, t.TempDir()), SampleRate: 24000})
	if err != nil {
		t.Fatalf("NewCapture: %v", err)
	}
	buf := make([]float32, 24000)
	if n, err := c.Read(buf, 0); n != 0 || err != nil {
		t.Fatalf("first read: %d %v", n, err)
	}
	if err := c.Stop(); err != nil {
		t.Fatal(err)
	}
	for {
		_, err := c.Read(buf, time.Second)
		if errors.Is(err, io.EOF) {
			break
		}
		if err != nil {
			t.Fatal(err)
		}
	}
	c.Close()
	c.Close()
	if _, err := c.Read(buf, 0); err == nil {
		t.Fatal("a closed capture read")
	}
}

func TestCaptureRefusesBadSources(t *testing.T) {
	_, err := NewCapture(CaptureConfig{Source: SourceFile, Device: "/nonexistent/x.wav"})
	var ke *KjarniError
	if !errors.As(err, &ke) || ke.Code != ErrInvalidConfig || !strings.Contains(ke.Message, "could not read") {
		t.Fatalf("missing file: %v", err)
	}
	if runtime.GOOS == "linux" {
		_, err = NewCapture(CaptureConfig{Device: "no-such-microphone-anywhere"})
		if !errors.As(err, &ke) || ke.Code != ErrDeviceLost {
			t.Fatalf("missing microphone: %v", err)
		}
	}
	devices, err := AudioDevices(SourceFile)
	if err != nil || len(devices) != 0 {
		t.Fatalf("file devices: %v %v", devices, err)
	}
}
