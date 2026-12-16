import math
import platform
import struct
import unittest
import wave

from _support import TempDir
from kjarni import AudioDevice, AudioSource, Capture, KjarniException, audio_devices
from kjarni._ffi import KjarniError


def write_tone(path, rate=16000, secs=0.5):
    """A 440 Hz tone at a quarter of full scale, as 16-bit mono WAV."""
    n = int(rate * secs)
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(b"".join(
            struct.pack("<h", round(8192 * math.sin(2 * math.pi * 440 * i / rate)))
            for i in range(n)
        ))
    return n


class CaptureTest(unittest.TestCase):
    def test_a_file_plays_back_until_it_ends(self):
        with TempDir() as d:
            n = write_tone(d / "tone.wav")
            with Capture(AudioSource.FILE, d / "tone.wav", sample_rate=16000,
                         wav_path=d / "out.wav") as cap:
                self.assertEqual(cap.sample_rate, 16000)
                self.assertEqual(cap.device_name, str(d / "tone.wav"))
                got = []
                for samples in cap:
                    got.extend(samples)
                self.assertIsNone(cap.read())
                cap.stop()
            self.assertEqual(len(got), n)
            self.assertAlmostEqual(max(got), 0.25, delta=0.01)
            rms = math.sqrt(sum(x * x for x in got[800:-800]) / len(got[800:-800]))
            self.assertAlmostEqual(rms, 0.25 / math.sqrt(2), delta=0.005)
            with wave.open(str(d / "out.wav")) as w:
                self.assertEqual((w.getnchannels(), w.getframerate(), w.getnframes()), (1, 16000, n))

    def test_samples_come_at_the_rate_asked_for(self):
        with TempDir() as d:
            write_tone(d / "tone.wav")
            with Capture(AudioSource.FILE, d / "tone.wav", sample_rate=24000) as cap:
                self.assertEqual(sum(len(s) for s in cap), 12000)

    def test_a_stopped_capture_ends(self):
        with TempDir() as d:
            write_tone(d / "tone.wav")
            with Capture(AudioSource.FILE, d / "tone.wav") as cap:
                self.assertEqual(len(cap.read(timeout=0)), 0)
                cap.stop()
                while cap.read(timeout=1) is not None:
                    pass

    def test_bad_sources_raise_with_a_reason(self):
        with self.assertRaises(KjarniException) as e:
            Capture(AudioSource.FILE, "/nonexistent/x.wav")
        self.assertEqual(e.exception.code, KjarniError.INVALID_CONFIG)
        self.assertIn("could not read", str(e.exception))
        if platform.system() == "Linux":
            with self.assertRaises(KjarniException) as e:
                Capture(AudioSource.MICROPHONE, "no-such-microphone-anywhere")
            self.assertEqual(e.exception.code, KjarniError.DEVICE_LOST)
        cap = Capture.__new__(Capture)
        cap._handle = None
        with self.assertRaises(ValueError):
            cap.read()

    def test_device_lists(self):
        self.assertEqual(audio_devices(AudioSource.FILE), [])
        for device in audio_devices(AudioSource.SYSTEM_AUDIO) if platform.system() == "Linux" else []:
            self.assertIsInstance(device, AudioDevice)
            self.assertTrue(device.name)


if __name__ == "__main__":
    unittest.main()
