import ctypes
import unittest

from _support import ROOT, TempDir
from kjarni import KjarniException, Speaker, Speech, models
from kjarni._ffi import KjarniError

#: The tiny random Kokoro the engine's tests use: voices tiny_a and tiny_b, and
#: no English dictionaries, so it speaks phonemes only. No download.
TINY = ROOT / "crates" / "kjarni-models" / "src" / "models" / "kokoro" / "testdata"
HELLO = "həlˈO wˈɜɹld."


class SpeakerLayoutTest(unittest.TestCase):
    """The structs' layout; no model needed."""

    def test_layout_matches_the_c_structs(self):
        from kjarni.speaker import KjarniAudio, KjarniSpeakerConfig, KjarniSpeakOptions
        if ctypes.sizeof(ctypes.c_void_p) != 8:
            self.skipTest("sizes are for 64-bit builds")
        self.assertEqual(ctypes.sizeof(KjarniSpeakerConfig), 64)
        self.assertEqual(KjarniSpeakerConfig.seed.offset, 48)
        self.assertEqual(ctypes.sizeof(KjarniSpeakOptions), 16)
        self.assertEqual(ctypes.sizeof(KjarniAudio), 24)


class TinySpeakerTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.speaker = Speaker(model_path=TINY, voice="tiny_a", fallback=False, quiet=True)

    def test_phonemes_are_spoken_the_same_each_time(self):
        speech = self.speaker.speak_phonemes(HELLO)
        self.assertEqual(speech.sample_rate, 24000)
        self.assertEqual(self.speaker.sample_rate, 24000)
        self.assertGreater(speech.duration, 0)
        self.assertEqual(list(self.speaker.speak_phonemes(HELLO).samples), list(speech.samples))
        self.assertLess(len(self.speaker.speak_phonemes(HELLO, speed=2).samples), len(speech.samples))
        self.assertNotEqual(
            list(self.speaker.speak_phonemes(HELLO, voice="tiny_b").samples), list(speech.samples))

    def test_a_wav_file_is_written(self):
        speech = self.speaker.speak_phonemes(HELLO)
        wav = speech.to_wav()
        self.assertEqual(len(wav), 44 + 2 * len(speech.samples))
        self.assertEqual(wav[:4], b"RIFF")
        with TempDir() as d:
            path = d / "hello.wav"
            speech.save(path)
            self.assertEqual(path.read_bytes(), wav)

    def test_voices(self):
        self.assertEqual(self.speaker.voices, ["tiny_a", "tiny_b"])

    def test_bad_input_is_invalid_config(self):
        for call in (
            lambda: self.speaker.speak_phonemes("ɐ", voice="af_nobody"),
            lambda: self.speaker.speak_phonemes("  "),
            # tiny_a speaks no language Kjarni reads text in.
            lambda: self.speaker.speak("Hello."),
            lambda: self.speaker.phonemes("Hello."),
            lambda: list(self.speaker.stream("Hello.")),
        ):
            with self.assertRaises(KjarniException) as e:
                call()
            self.assertEqual(e.exception.code, KjarniError.INVALID_CONFIG)

    def test_pronunciations_are_checked(self):
        self.speaker.pronounce("Kjarni", "/kjˈɑɹni/")
        with self.assertRaises(KjarniException) as e:
            self.speaker.pronounce("Kjarni", "/kjˈɑɹnʏ/")
        self.assertEqual(e.exception.code, KjarniError.INVALID_CONFIG)
        self.assertIn("'ʏ'", str(e.exception))
        with TempDir() as d:
            bad = d / "bad.txt"
            bad.write_text("Kjarni\n", encoding="utf-8")
            with self.assertRaises(KjarniException) as e:
                self.speaker.load_lexicon(bad)
            self.assertEqual(e.exception.code, KjarniError.INVALID_CONFIG)
        with self.assertRaises(KjarniException):
            self.speaker.load_lexicon(TINY / "missing.txt")

    def test_an_unknown_default_voice_fails_at_once(self):
        with self.assertRaises(KjarniException) as e:
            Speaker(model_path=TINY, voice="af_nobody", fallback=False, quiet=True)
        self.assertEqual(e.exception.code, KjarniError.INVALID_CONFIG)


class Kokoro82mTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not models.is_downloaded("kokoro-82m"):
            raise unittest.SkipTest("skipping: kokoro-82m is not downloaded")
        cls.speaker = Speaker(fallback=False, quiet=True)

    def test_speaks_english(self):
        self.assertEqual(self.speaker.phonemes("Hello world."), "həlˈO wˈɜɹld.")
        speech = self.speaker.speak("Hello world.")
        self.assertIsInstance(speech, Speech)
        self.assertTrue(1.0 < speech.duration < 3.0, speech.duration)

    def test_words_are_read_as_given(self):
        with TempDir() as d:
            names = d / "names.txt"
            names.write_text("# names\nKokoro  /kˈOkəɹO/\nNguyen  win\n", encoding="utf-8")
            speaker = Speaker(fallback=False, quiet=True, lexicon=names)
        speaker.pronounce("Kjarni", "/kjˈɑɹni/")
        self.assertEqual(
            speaker.phonemes("Kokoro's voice reads Kjarni and Nguyen."),
            "kˈOkəɹOz vˈYs ɹˈidz kjˈɑɹni ænd wˈɪn.")
        self.assertEqual(self.speaker.phonemes("Kjarni"), "")
        self.assertEqual(
            self.speaker.phonemes("I [read](+2) about [Kokoro](/kˈOkəɹO/)."),
            "ˌI ɹˈɛd əbˈWt kˈOkəɹO.")

    def test_voices(self):
        voices = self.speaker.voices
        self.assertEqual(len(voices), 54)
        self.assertIn("af_heart", voices)
        self.assertIn("bm_george", voices)

    def test_a_stream_gives_pieces_and_stops_when_left(self):
        text = "The quick brown fox jumps over the lazy dog. " * 20
        pieces = []
        for piece in self.speaker.stream(text):
            pieces.append(piece)
            if len(pieces) == 2:
                break
        self.assertEqual(len(pieces), 2)
        self.assertTrue(all(p.sample_rate == 24000 and len(p) > 0 for p in pieces))


if __name__ == "__main__":
    unittest.main()
