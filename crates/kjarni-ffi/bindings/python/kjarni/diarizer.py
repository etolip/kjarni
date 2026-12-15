"""High-level Diarizer API: who speaks when, without a transcript."""

import os
from typing import List, NamedTuple, Optional, Sequence, Union
from ctypes import c_void_p, c_char_p, c_int, c_int32, c_float, c_size_t, c_uint32, byref, POINTER, Structure

from ._ffi import _lib, check_error, take_string
from .transcriber import _float_buffer


class KjarniDiarizerConfig(Structure):
    _fields_ = [
        ("max_speakers", c_size_t),
        ("quiet", c_int32),
    ]


class KjarniSpeakerTurn(Structure):
    _fields_ = [
        ("start", c_float),
        ("end", c_float),
        ("speaker", c_size_t),
    ]


class KjarniDiarization(Structure):
    _fields_ = [
        ("turns", POINTER(KjarniSpeakerTurn)),
        ("len", c_size_t),
        ("speakers", c_size_t),
        ("duration_secs", c_float),
    ]


_lib.kjarni_diarizer_config_default.restype = KjarniDiarizerConfig
_lib.kjarni_diarizer_config_default.argtypes = []
_lib.kjarni_diarizer_new.restype = c_int
_lib.kjarni_diarizer_new.argtypes = [POINTER(KjarniDiarizerConfig), POINTER(c_void_p)]
_lib.kjarni_diarizer_free.restype = None
_lib.kjarni_diarizer_free.argtypes = [c_void_p]
_lib.kjarni_diarizer_diarize_file.restype = c_int
_lib.kjarni_diarizer_diarize_file.argtypes = [c_void_p, c_char_p, POINTER(KjarniDiarization)]
_lib.kjarni_diarizer_diarize_audio.restype = c_int
_lib.kjarni_diarizer_diarize_audio.argtypes = [
    c_void_p, POINTER(c_float), c_size_t, c_uint32, POINTER(KjarniDiarization)]
_lib.kjarni_diarization_to_rttm.restype = c_void_p
_lib.kjarni_diarization_to_rttm.argtypes = [POINTER(KjarniDiarization), c_char_p]
_lib.kjarni_diarization_free.restype = None
_lib.kjarni_diarization_free.argtypes = [KjarniDiarization]


class SpeakerTurn(NamedTuple):
    """One stretch of speech by one speaker."""

    start: float
    """Seconds from the start of the recording."""
    end: float
    speaker: int
    """Numbered from 0 in the order speakers are first heard."""


class Diarization(NamedTuple):
    """Who speaks when in a recording."""

    turns: List[SpeakerTurn]
    """Sorted by start time, then speaker. Turns overlap where two talk at once."""
    speakers: int
    """How many speakers are heard."""
    duration: float
    """The recording's length in seconds."""

    def to_rttm(self, file_id: str = "audio") -> str:
        """The turns as RTTM, the format pyannote and the DIHARD scoring tools read."""
        turns = (KjarniSpeakerTurn * len(self.turns))(
            *[KjarniSpeakerTurn(t.start, t.end, t.speaker) for t in self.turns])
        d = KjarniDiarization(turns, len(self.turns), self.speakers, self.duration)
        out = c_void_p(_lib.kjarni_diarization_to_rttm(byref(d), file_id.encode("utf-8")))
        return take_string(out)


def _take(d: KjarniDiarization) -> Diarization:
    try:
        turns = [SpeakerTurn(d.turns[i].start, d.turns[i].end, d.turns[i].speaker)
                 for i in range(d.len)]
        return Diarization(turns, d.speakers, d.duration_secs)
    finally:
        _lib.kjarni_diarization_free(d)


class Diarizer:
    """Who speaks when in a recording, with NVIDIA's Nemotron 3 Diarization.

    Example:
        >>> diarizer = Diarizer()
        >>> for turn in diarizer.diarize("meeting.wav").turns:
        ...     print(f"{turn.start:.2f} - {turn.end:.2f}  Speaker {turn.speaker + 1}")
    """

    def __init__(self, max_speakers: Optional[int] = None, quiet: bool = False):
        """Load the model, downloading it (about 400 MB) on first use.

        Args:
            max_speakers: At most this many speakers, the ones heard longest; speech
                the model gives to anyone else goes to the kept speaker heard nearest it
            quiet: Suppress download progress
        """
        if max_speakers is not None and max_speakers < 1:
            raise ValueError("max_speakers must be at least 1")
        config = _lib.kjarni_diarizer_config_default()
        config.max_speakers = max_speakers or 0
        config.quiet = 1 if quiet else 0
        self._handle = c_void_p()
        check_error(_lib.kjarni_diarizer_new(byref(config), byref(self._handle)))

    def __del__(self):
        if getattr(self, "_handle", None):
            _lib.kjarni_diarizer_free(self._handle)
            self._handle = None

    def diarize(self, path: Union[str, os.PathLike]) -> Diarization:
        """Who speaks when in an audio file (WAV, MP3, FLAC, OGG and others)."""
        out = KjarniDiarization()
        code = _lib.kjarni_diarizer_diarize_file(
            self._handle, os.fspath(path).encode("utf-8"), byref(out))
        result = _take(out)
        check_error(code)
        return result

    def diarize_audio(self, samples: Sequence[float], sample_rate: int) -> Diarization:
        """Who speaks when in mono samples in -1..1 at any sample rate."""
        buf = _float_buffer(samples)
        out = KjarniDiarization()
        code = _lib.kjarni_diarizer_diarize_audio(
            self._handle, buf, len(buf), sample_rate, byref(out))
        result = _take(out)
        check_error(code)
        return result
