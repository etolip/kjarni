"""High-level Speaker API."""

import array
import ctypes
import os
import queue
import threading
from typing import Iterator, List, Optional, Union
from ctypes import (
    CFUNCTYPE, c_bool, c_char_p, c_float, c_int, c_int32, c_size_t, c_uint32, c_uint64,
    c_void_p, byref, POINTER, Structure,
)

from ._ffi import _lib, check_error, take_string, encode_or_none, KjarniDevice
from .pronouncer import KjarniStringArray


class KjarniSpeakerConfig(Structure):
    _fields_ = [
        ("device", c_int),
        ("cache_dir", c_char_p),
        ("model_name", c_char_p),
        ("model_path", c_char_p),
        ("voice", c_char_p),
        ("speed", c_float),
        ("fallback", c_int32),
        ("seed", c_uint64),
        ("quiet", c_int32),
    ]


class KjarniSpeakOptions(Structure):
    _fields_ = [
        ("voice", c_char_p),
        ("speed", c_float),
    ]


class KjarniAudio(Structure):
    _fields_ = [
        ("samples", POINTER(c_float)),
        ("len", c_size_t),
        ("sample_rate", c_uint32),
    ]


_SPEECH_FN = CFUNCTYPE(c_bool, POINTER(c_float), c_size_t, c_uint32, c_void_p)

_lib.kjarni_speaker_config_default.restype = KjarniSpeakerConfig
_lib.kjarni_speaker_config_default.argtypes = []
_lib.kjarni_speaker_new.restype = c_int
_lib.kjarni_speaker_new.argtypes = [POINTER(KjarniSpeakerConfig), POINTER(c_void_p)]
_lib.kjarni_speaker_free.restype = None
_lib.kjarni_speaker_free.argtypes = [c_void_p]
_lib.kjarni_speaker_speak.restype = c_int
_lib.kjarni_speaker_speak.argtypes = [
    c_void_p, c_char_p, POINTER(KjarniSpeakOptions), POINTER(KjarniAudio)]
_lib.kjarni_speaker_speak_phonemes.restype = c_int
_lib.kjarni_speaker_speak_phonemes.argtypes = [
    c_void_p, c_char_p, POINTER(KjarniSpeakOptions), POINTER(KjarniAudio)]
_lib.kjarni_speaker_stream.restype = c_int
_lib.kjarni_speaker_stream.argtypes = [
    c_void_p, c_char_p, POINTER(KjarniSpeakOptions), _SPEECH_FN, c_void_p, c_void_p]
_lib.kjarni_speaker_phonemes.restype = c_int
_lib.kjarni_speaker_phonemes.argtypes = [c_void_p, c_char_p, c_char_p, POINTER(c_void_p)]
_lib.kjarni_speaker_pronounce.restype = c_int
_lib.kjarni_speaker_pronounce.argtypes = [c_void_p, c_char_p, c_char_p]
_lib.kjarni_speaker_load_lexicon.restype = c_int
_lib.kjarni_speaker_load_lexicon.argtypes = [c_void_p, c_char_p]
_lib.kjarni_speaker_voices.restype = c_int
_lib.kjarni_speaker_voices.argtypes = [c_void_p, POINTER(KjarniStringArray)]
_lib.kjarni_speaker_sample_rate.restype = c_uint32
_lib.kjarni_speaker_sample_rate.argtypes = [c_void_p]
_lib.kjarni_audio_free.restype = None
_lib.kjarni_audio_free.argtypes = [KjarniAudio]
_lib.kjarni_audio_to_wav.restype = c_int
_lib.kjarni_audio_to_wav.argtypes = [
    POINTER(KjarniAudio), POINTER(ctypes.c_uint8), c_size_t, POINTER(c_size_t)]


def _samples(ptr, length: int) -> "array.array":
    """`length` floats at `ptr`, copied into an array of float32."""
    out = array.array("f")
    if ptr and length:
        out.frombytes(ctypes.string_at(ptr, length * 4))
    return out


class Speech:
    """Mono audio from a Speaker.

    `samples` is an ``array.array`` of float32 in -1..1, which NumPy reads
    without copying: ``numpy.frombuffer(speech.samples, dtype=numpy.float32)``.
    """

    def __init__(self, samples: "array.array", sample_rate: int):
        self.samples = samples
        self.sample_rate = sample_rate

    @property
    def duration(self) -> float:
        """Length in seconds."""
        return len(self.samples) / self.sample_rate if self.sample_rate else 0.0

    def to_wav(self) -> bytes:
        """The audio as a mono 16-bit PCM WAV file."""
        address, length = self.samples.buffer_info()
        audio = KjarniAudio(ctypes.cast(address, POINTER(c_float)), length, self.sample_rate)
        size = c_size_t()
        check_error(_lib.kjarni_audio_to_wav(byref(audio), None, 0, byref(size)))
        out = (ctypes.c_uint8 * size.value)()
        check_error(_lib.kjarni_audio_to_wav(byref(audio), out, size.value, byref(size)))
        return bytes(out)

    def save(self, path: Union[str, os.PathLike]) -> None:
        """Write the audio to `path` as a mono 16-bit PCM WAV file."""
        with open(path, "wb") as f:
            f.write(self.to_wav())

    def __len__(self) -> int:
        return len(self.samples)

    def __repr__(self) -> str:
        return f"Speech({self.duration:.2f} s at {self.sample_rate} Hz)"


def _options(voice: Optional[str], speed: Optional[float]):
    options = KjarniSpeakOptions()
    options.voice = encode_or_none(voice)
    options.speed = speed if speed is not None else 0.0
    return options


class Speaker:
    """Speaks English text with Kokoro-82M, at 24 kHz.

    `af_heart` and the other `a…` voices speak American English, and the `b…`
    voices British. Voices in other languages speak phonemes.

    Example:
        >>> speaker = Speaker()
        >>> speaker.speak("Hello from Kjarni.").save("hello.wav")
        >>> for piece in speaker.stream("A long text, spoken as it is made."):
        ...     play(piece.samples)
    """

    def __init__(
        self,
        model: str = "kokoro-82m",
        voice: Optional[str] = None,
        speed: float = 1.0,
        device: str = "cpu",
        cache_dir: Optional[str] = None,
        quiet: bool = False,
        model_path: Optional[Union[str, os.PathLike]] = None,
        fallback: bool = True,
        seed: int = 0,
        lexicon: Optional[Union[str, os.PathLike]] = None,
    ):
        """Load Kokoro, downloading it on first use.

        Args:
            model: "kokoro-82m", the only text-to-speech model in the registry
            voice: The voice a call without one speaks in; "af_heart" when None.
                Several separated by commas are mixed.
            speed: How fast a call without a speed speaks; above 1 is faster
            device: "cpu" or "gpu"; on the GPU the decoder runs there
            cache_dir: Directory to cache models
            quiet: Suppress progress output
            model_path: A local folder holding Kokoro, used instead of `model`.
                Text needs the English dictionaries kjarni-ai/Kokoro-82M has;
                phonemes do not.
            fallback: Read words the dictionaries lack, names mostly, with
                byt5-g2p (1.2 GB, downloaded with the model). Off, they are
                left out.
            seed: The seed of the noise the voice is made from. The same seed,
                text and voice give the same audio.
            lexicon: A dictionary file of words to read as it says; see
                `load_lexicon`.
        """
        if not 0 <= seed < 2**64:
            raise ValueError("seed must be between 0 and 2**64 - 1")
        config = _lib.kjarni_speaker_config_default()
        config.device = KjarniDevice.GPU if device == "gpu" else KjarniDevice.CPU
        config.quiet = 1 if quiet else 0
        if model and not model_path:
            config.model_name = model.encode("utf-8")
        config.cache_dir = encode_or_none(cache_dir)
        if model_path:
            config.model_path = os.fspath(model_path).encode("utf-8")
        config.voice = encode_or_none(voice)
        config.speed = speed
        config.fallback = 1 if fallback else 0
        config.seed = seed

        self._handle = c_void_p()
        check_error(_lib.kjarni_speaker_new(byref(config), byref(self._handle)))
        if lexicon is not None:
            self.load_lexicon(lexicon)

    def pronounce(self, word: str, how: str) -> None:
        """Read `word` as `how` says, ahead of the built-in dictionaries:
        phonemes between slashes, such as "/kjˈɑɹni/", or another spelling,
        such as "kyarnee". The word is found as dictionary words are,
        capitalised or not and with endings such as "'s". Phonemes with a
        symbol Kokoro has no sound for raise KjarniException.

        Text can also give a pronunciation where a word is used:
        "[Kjarni](/kjˈɑɹni/)", or "[read](+2)" for more stress.
        """
        check_error(_lib.kjarni_speaker_pronounce(
            self._handle, word.encode("utf-8"), how.encode("utf-8")))

    def load_lexicon(self, path: Union[str, os.PathLike]) -> None:
        """`pronounce` for each word in a dictionary file: one word per line,
        then "/phonemes/" or another spelling; a line starting with "#" is
        skipped. A bad line adds none of the file's words.

            Kjarni   /kjˈɑɹni/
            Nguyen   win
        """
        check_error(_lib.kjarni_speaker_load_lexicon(
            self._handle, os.fspath(path).encode("utf-8")))

    def __del__(self):
        if getattr(self, "_handle", None):
            _lib.kjarni_speaker_free(self._handle)
            self._handle = None

    def speak(self, text: str, voice: Optional[str] = None, speed: Optional[float] = None) -> Speech:
        """English `text` spoken in a voice's English. Long text is spoken a
        few sentences at a time and joined.

        A voice in another language, empty text or an unknown voice raises
        KjarniException with code INVALID_CONFIG.
        """
        return self._speak(_lib.kjarni_speaker_speak, text, voice, speed)

    def speak_phonemes(self, phonemes: str, voice: Optional[str] = None,
                       speed: Optional[float] = None) -> Speech:
        """Phonemes, as `phonemes` gives them or in another language's symbols
        Kokoro knows, spoken in any voice."""
        return self._speak(_lib.kjarni_speaker_speak_phonemes, phonemes, voice, speed)

    def _speak(self, fn, text, voice, speed) -> Speech:
        options = _options(voice, speed)
        audio = KjarniAudio()
        code = fn(self._handle, text.encode("utf-8"), byref(options), byref(audio))
        try:
            check_error(code)
            return Speech(_samples(audio.samples, audio.len), audio.sample_rate)
        finally:
            _lib.kjarni_audio_free(audio)

    def stream(self, text: str, voice: Optional[str] = None,
               speed: Optional[float] = None) -> Iterator[Speech]:
        """English `text` spoken a few sentences at a time, each piece made
        while the one before it is played, so playing can start before the
        rest is made.

        Pieces are made on a thread of their own, one ahead of the one taken.
        Leaving the loop early stops making them.
        """
        options = _options(voice, speed)
        text_bytes = text.encode("utf-8")
        pieces: "queue.Queue" = queue.Queue(maxsize=1)
        stop = threading.Event()

        def put(item) -> bool:
            while not stop.is_set():
                try:
                    pieces.put(item, timeout=0.1)
                    return True
                except queue.Full:
                    pass
            return False

        def on_piece(samples, length, sample_rate, _user_data):
            return put((Speech(_samples(samples, length), sample_rate), None))

        callback = _SPEECH_FN(on_piece)

        def run():
            error = None
            try:
                check_error(_lib.kjarni_speaker_stream(
                    self._handle, text_bytes, byref(options), callback, None, None))
            except BaseException as e:  # noqa: BLE001 - raised by the reader
                error = e
            put((None, error))

        worker = threading.Thread(target=run, name="kjarni-speaker-stream", daemon=True)
        worker.start()
        try:
            while True:
                speech, error = pieces.get()
                if speech is None:
                    if error is not None:
                        raise error
                    return
                yield speech
        finally:
            stop.set()
            worker.join()

    def phonemes(self, text: str, voice: Optional[str] = None) -> str:
        """The phonemes Kokoro reads for English `text` in a voice's English:
        American for `a…` voices, British for `b…`."""
        out = c_void_p()
        check_error(_lib.kjarni_speaker_phonemes(
            self._handle, text.encode("utf-8"), encode_or_none(voice), byref(out)))
        return take_string(out)

    @property
    def voices(self) -> List[str]:
        """The voices, by name: "af_heart", "bm_george" and the rest."""
        arr = KjarniStringArray()
        check_error(_lib.kjarni_speaker_voices(self._handle, byref(arr)))
        try:
            return [arr.strings[i].decode("utf-8") for i in range(arr.len)]
        finally:
            _lib.kjarni_string_array_free(arr)

    @property
    def sample_rate(self) -> int:
        """Samples per second of the audio."""
        return _lib.kjarni_speaker_sample_rate(self._handle)
