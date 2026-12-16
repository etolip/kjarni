"""High-level Transcriber API."""

import os
from enum import IntEnum
from typing import Callable, List, NamedTuple, Optional, Sequence, Union
from ctypes import (
    CFUNCTYPE, c_bool, c_void_p, c_char_p, c_int, c_int8, c_int32, c_float, c_size_t, c_uint32, byref,
    POINTER, Structure,
)

from ._ffi import _lib, check_error, encode_or_none, take_string, KjarniDevice
from .indexer import CancelToken


class KjarniTranscriberConfig(Structure):
    _fields_ = [
        ("device", c_int),
        ("model_name", c_char_p),
        ("language", c_char_p),
        ("translate", c_int32),
        ("quiet", c_int32),
        ("model_path", c_char_p),
        ("word_timestamps", c_int32),
        ("speakers", c_int32),
        ("prompt", c_char_p),
        ("max_speakers", c_int32),
    ]


class KjarniTranscriptionSegment(Structure):
    _fields_ = [
        ("start", c_float),
        ("end", c_float),
        ("text", c_char_p),
        ("speaker", c_int32),
    ]


class KjarniTranscriptionWord(Structure):
    _fields_ = [
        ("start", c_float),
        ("end", c_float),
        ("text", c_char_p),
        ("speaker", c_int32),
        ("probability", c_float),
        ("segment", c_size_t),
    ]


class KjarniTranscription(Structure):
    _fields_ = [
        ("text", c_char_p),
        ("language", c_char_p),
        ("duration_secs", c_float),
        ("segments", POINTER(KjarniTranscriptionSegment)),
        ("len", c_size_t),
        ("words", POINTER(KjarniTranscriptionWord)),
        ("words_len", c_size_t),
    ]


_lib.kjarni_transcriber_config_default.restype = KjarniTranscriberConfig
_lib.kjarni_transcriber_config_default.argtypes = []
_lib.kjarni_transcriber_new.restype = c_int
_lib.kjarni_transcriber_new.argtypes = [POINTER(KjarniTranscriberConfig), POINTER(c_void_p)]
_lib.kjarni_transcriber_free.restype = None
_lib.kjarni_transcriber_free.argtypes = [c_void_p]
_lib.kjarni_transcriber_transcribe_file.restype = c_int
_lib.kjarni_transcriber_transcribe_file.argtypes = [c_void_p, c_char_p, POINTER(KjarniTranscription)]
_lib.kjarni_transcriber_transcribe_pcm.restype = c_int
_lib.kjarni_transcriber_transcribe_pcm.argtypes = [
    c_void_p, POINTER(c_float), c_size_t, c_uint32, POINTER(KjarniTranscription)
]
_PROGRESS_FN = CFUNCTYPE(None, c_int, c_size_t, c_size_t, c_void_p)
_lib.kjarni_transcriber_transcribe_file_with.restype = c_int
_lib.kjarni_transcriber_transcribe_file_with.argtypes = [
    c_void_p, c_char_p, _PROGRESS_FN, c_void_p, c_void_p, POINTER(KjarniTranscription)
]
_lib.kjarni_transcriber_transcribe_pcm_with.restype = c_int
_lib.kjarni_transcriber_transcribe_pcm_with.argtypes = [
    c_void_p, POINTER(c_float), c_size_t, c_uint32, _PROGRESS_FN, c_void_p, c_void_p,
    POINTER(KjarniTranscription),
]
_lib.kjarni_transcription_free.restype = None
_lib.kjarni_transcription_free.argtypes = [KjarniTranscription]
_lib.kjarni_transcription_to_srt.restype = c_int
_lib.kjarni_transcription_to_srt.argtypes = [
    POINTER(KjarniTranscriptionSegment), c_size_t, POINTER(c_void_p)
]
_lib.kjarni_transcription_to_vtt.restype = c_int
_lib.kjarni_transcription_to_vtt.argtypes = [
    POINTER(KjarniTranscriptionSegment), c_size_t, POINTER(c_void_p)
]


class KjarniLiveWord(Structure):
    _fields_ = [
        ("start", c_float),
        ("is_final", c_bool),
        ("speaker", c_int8),
        ("text", c_char_p),
    ]


class KjarniLiveWords(Structure):
    _fields_ = [
        ("words", POINTER(KjarniLiveWord)),
        ("len", c_size_t),
    ]


_lib.kjarni_transcriber_live.restype = c_int
_lib.kjarni_transcriber_live.argtypes = [c_void_p, c_uint32, POINTER(c_void_p)]
_lib.kjarni_live_push.restype = c_int
_lib.kjarni_live_push.argtypes = [c_void_p, POINTER(c_float), c_size_t, POINTER(KjarniLiveWords)]
_lib.kjarni_live_finish.restype = c_int
_lib.kjarni_live_finish.argtypes = [c_void_p, POINTER(KjarniLiveWords)]
_lib.kjarni_live_free.restype = None
_lib.kjarni_live_free.argtypes = [c_void_p]
_lib.kjarni_live_words_free.restype = None
_lib.kjarni_live_words_free.argtypes = [KjarniLiveWords]
_lib.kjarni_transcription_srt.restype = c_int
_lib.kjarni_transcription_srt.argtypes = [POINTER(KjarniTranscription), POINTER(c_void_p)]
_lib.kjarni_transcription_vtt.restype = c_int
_lib.kjarni_transcription_vtt.argtypes = [POINTER(KjarniTranscription), POINTER(c_void_p)]


class TranscriptionStage(IntEnum):
    """What a transcription is doing."""
    #: Reading and resampling the file.
    LOADING_AUDIO = 0
    #: Encoding 30-second window ``current`` of ``total``.
    ENCODING = 1
    #: Decoding from window ``current``, of ``total``; most of the time goes here.
    DECODING = 2
    #: Joining the windows' text.
    STITCHING = 3
    #: Finding who speaks, chunk ``current`` of ``total``, with ``speakers=True``.
    FINDING_SPEAKERS = 4


class TranscriptionProgress(NamedTuple):
    """How far a transcription has got."""
    stage: TranscriptionStage
    #: Items of this stage done, counted from 0.
    current: int
    #: Items in this stage; 0 when not known.
    total: int


class LiveWord(NamedTuple):
    """A word heard live, and when it was spoken, in seconds from the session's start."""
    text: str
    start: float
    #: Whether the word is settled. Words that are not come last in a push and
    #: may still change: the next push's replace them.
    is_final: bool = True
    #: Who said it, with ``speakers=True``: numbered from 0 in the order the
    #: session's words first name them. None without speakers, when no one was
    #: heard, and on a word not final the diarizer has not heard to its end.
    speaker: Optional[int] = None


class Word(NamedTuple):
    """A word of a transcript and when it was spoken, in seconds from the start."""
    #: The word with its leading space and attached punctuation.
    text: str
    start: float
    end: float
    #: Who said it, as in :attr:`Segment.speaker`.
    speaker: Optional[int] = None
    #: How sure the model was of the word, 0 to 1: Whisper's mean probability
    #: of its tokens. None for models that give none (Kyutai).
    probability: Optional[float] = None


class Segment(NamedTuple):
    """One timed piece of a transcript, in seconds from the start."""
    start: float
    end: float
    text: str
    #: Who said it, numbered from 0 in the order speakers are first heard, with
    #: ``speakers=True``; otherwise None. Subtitles label a segment with a
    #: speaker as ``Speaker 1``, numbered from 1.
    speaker: Optional[int] = None
    #: Its words, with ``word_timestamps=True`` or ``speakers=True``.
    words: Sequence[Word] = ()


class Transcript(NamedTuple):
    """The result of transcribing audio."""
    text: str
    #: ISO code of the language transcribed: the one given, or the one detected.
    language: str
    duration_secs: float
    segments: List[Segment]

    def to_srt(self) -> str:
        """Format this transcript as SubRip (.srt) subtitle text.

        Without segments, the whole text is one cue from 0 to the duration.
        """
        return _format_transcript(self, _lib.kjarni_transcription_srt)

    def to_vtt(self) -> str:
        """Format this transcript as WebVTT (.vtt) subtitle text.

        Without segments, the whole text is one cue from 0 to the duration.
        """
        return _format_transcript(self, _lib.kjarni_transcription_vtt)


def segments_to_srt(segments: Sequence[Segment]) -> str:
    """Format timed segments as SubRip (.srt) subtitle text.

    Long segments are split on word boundaries into lines of at most 42
    characters and 2 lines per cue, with timestamps distributed proportionally.
    """
    return _format_subtitles(segments, _lib.kjarni_transcription_to_srt)


def segments_to_vtt(segments: Sequence[Segment]) -> str:
    """Format timed segments as WebVTT (.vtt) subtitle text.

    Always begins with the ``WEBVTT`` header. Long segments are split on word
    boundaries into lines of at most 42 characters and 2 lines per cue, with
    timestamps distributed proportionally.
    """
    return _format_subtitles(segments, _lib.kjarni_transcription_to_vtt)


def _c_segments(segments: Sequence[Segment]):
    """The segments as a C array, and the encoded texts it points into, which
    must stay alive for the call."""
    encoded = [("" if seg.text is None else seg.text).encode("utf-8") for seg in segments]
    c_segments = (KjarniTranscriptionSegment * len(segments))()
    for i, (seg, text_bytes) in enumerate(zip(segments, encoded)):
        c_segments[i].start = seg.start
        c_segments[i].end = seg.end
        c_segments[i].text = text_bytes
        c_segments[i].speaker = -1 if seg.speaker is None else seg.speaker
    return c_segments, encoded


def _format_subtitles(segments: Sequence[Segment], c_fn) -> str:
    seg_list = list(segments)
    out = c_void_p()
    if not seg_list:
        check_error(c_fn(None, 0, byref(out)))
        return take_string(out)
    c_segments, _keep = _c_segments(seg_list)
    check_error(c_fn(c_segments, len(seg_list), byref(out)))
    return take_string(out)


def _format_transcript(transcript: "Transcript", c_fn) -> str:
    seg_list = list(transcript.segments)
    c_segments, _keep = _c_segments(seg_list)
    text = (transcript.text or "").encode("utf-8")
    c_transcript = KjarniTranscription(
        text=text,
        language=None,
        duration_secs=transcript.duration_secs,
        segments=c_segments if seg_list else None,
        len=len(seg_list),
    )
    out = c_void_p()
    check_error(c_fn(byref(c_transcript), byref(out)))
    return take_string(out)


def _decode(b: Optional[bytes]) -> str:
    return b.decode("utf-8") if b else ""


class Transcriber:
    """Speech to text with Whisper, Kyutai or Qwen3-ASR.

    Example:
        >>> transcriber = Transcriber(language="en")
        >>> print(transcriber.transcribe_file("meeting.wav").text)
    """

    def __init__(
        self,
        model: Optional[str] = None,
        language: Optional[str] = None,
        translate: bool = False,
        device: str = "cpu",
        quiet: bool = False,
        model_path: Optional[Union[str, os.PathLike]] = None,
        word_timestamps: bool = False,
        speakers: bool = False,
        prompt: Optional[str] = None,
        max_speakers: int = 0,
    ):
        """Load a speech-to-text model (Whisper, Kyutai or Qwen3-ASR), downloading it on first use.

        Args:
            model: e.g. "whisper-small" (the default), "whisper-large-v3-turbo",
                "whisper-large-v3", "kyutai-stt-1b-en-fr" or "qwen3-asr-0.6b"
            language: ISO code such as "en" or "is"; None detects it from the audio
            translate: Translate the speech into English instead of transcribing it
            device: "cpu" or "gpu"
            quiet: Suppress progress output
            model_path: A local folder holding a Whisper, Kyutai or Qwen3-ASR
                model, used instead of `model` (which is ignored when set). The
                folder's own config decides the model family:
                `config-moshi-server.toml` (in the folder or `model/`) or
                `config.json` with `"model_type": "stt"` loads Kyutai,
                `"whisper"` loads Whisper, and `"qwen3_asr"` loads Qwen3-ASR.
                For example, a local Icelandic Kyutai fine-tune loads with
                `Transcriber(model_path="/path/to/kyutai-icelandic")` and works
                with `live()`.
            word_timestamps: Time each word: segments then have `words`.
            speakers: Say who speaks: each segment and word gets a `speaker`,
                and a segment is split where its speaker changes. Loads NVIDIA's
                Nemotron 3 Diarization with the model (a 400 MB download on first
                use), and times words as `word_timestamps` does.
            prompt: Text the model should expect, such as the names, places and
                terms in the recording, spelled as they should be written. Whisper
                reads it as if it were said just before the recording; a
                sentence in the style of the transcript works better than a bare
                list. Qwen3-ASR reads it as its context. Kyutai takes no prompt.
            max_speakers: With `speakers`, at most this many speakers: the voices
                heard longest are kept, and the words of the others go to whoever
                is heard nearest them. 0 for no limit.
        """
        config = _lib.kjarni_transcriber_config_default()
        config.device = KjarniDevice.GPU if device == "gpu" else KjarniDevice.CPU
        config.translate = 1 if translate else 0
        config.quiet = 1 if quiet else 0
        config.word_timestamps = 1 if word_timestamps else 0
        config.speakers = 1 if speakers else 0
        config.max_speakers = max_speakers
        config.prompt = encode_or_none(prompt)
        if model:
            config.model_name = model.encode("utf-8")
        config.language = encode_or_none(language)
        if model_path:
            config.model_path = os.fspath(model_path).encode("utf-8")

        self._handle = c_void_p()
        check_error(_lib.kjarni_transcriber_new(byref(config), byref(self._handle)))

    def __del__(self):
        if getattr(self, "_handle", None):
            _lib.kjarni_transcriber_free(self._handle)
            self._handle = None

    def transcribe_file(
        self,
        path: str,
        *,
        on_progress: Optional[Callable[[TranscriptionProgress], None]] = None,
        cancel: Optional[CancelToken] = None,
    ) -> Transcript:
        """Transcribe a wav, mp3, flac, ogg, oga, opus, m4a, mp4, aac, webm, weba or mkv file.

        Args:
            on_progress: Told how far the transcription has got, on the calling
                thread. An exception from it stops the transcription, through
                ``cancel`` when given, and is raised.
            cancel: Cancelling it, from another thread, stops the transcription
                with a ``KjarniException``: within a token while Whisper
                decodes, and at the next chunk otherwise.
        """
        path_bytes = str(path).encode("utf-8")
        return self._controlled(
            on_progress, cancel,
            lambda cb, token, raw: _lib.kjarni_transcriber_transcribe_file_with(
                self._handle, path_bytes, cb, None, token, raw))

    def transcribe(
        self,
        samples: Sequence[float],
        sample_rate: int,
        *,
        on_progress: Optional[Callable[[TranscriptionProgress], None]] = None,
        cancel: Optional[CancelToken] = None,
    ) -> Transcript:
        """Transcribe mono samples in -1..1 at any sample rate.

        Accepts a list or any buffer of float32, such as a NumPy array, which is
        passed without copying. ``on_progress`` and ``cancel`` are as for
        :meth:`transcribe_file`.
        """
        if sample_rate <= 0:
            raise ValueError("sample_rate must be positive")
        buf = _float_buffer(samples)
        return self._controlled(
            on_progress, cancel,
            lambda cb, token, raw: _lib.kjarni_transcriber_transcribe_pcm_with(
                self._handle, buf, len(buf), sample_rate, cb, None, token, raw))

    def _controlled(self, on_progress, cancel, call) -> Transcript:
        """Runs ``call(callback, token, raw)`` with ``on_progress`` as the
        callback, kept alive for the call, and a token that ``cancel`` or an
        exception from ``on_progress`` cancels."""
        errors = []
        # An exception cannot cross into native code: it is kept, the work
        # cancelled through a token of our own, and raised afterwards.
        own = CancelToken() if on_progress is not None and cancel is None else None
        token = cancel or own

        def report(stage, current, total, _user_data):
            if errors:
                return
            try:
                on_progress(TranscriptionProgress(TranscriptionStage(stage), current, total))
            except BaseException as e:  # noqa: BLE001, raised after the call
                errors.append(e)
                if token is not None:
                    token.cancel()

        callback = _PROGRESS_FN(report) if on_progress is not None else _PROGRESS_FN()
        raw = KjarniTranscription()
        code = call(callback, token._handle if token is not None else None, byref(raw))
        if errors:
            _lib.kjarni_transcription_free(raw)
            raise errors[0]
        check_error(code)
        return self._take(raw)

    def live(self, sample_rate: int) -> "LiveTranscription":
        """Start transcribing audio as it is recorded, such as from a microphone.

        Push mono samples at `sample_rate` as they arrive and get back the words
        they complete. A Kyutai model, such as "kyutai-stt-1b-en-fr", gives each
        word once, final, about half a second behind the speech. Whisper and
        Qwen3-ASR give words tentative first and final a second or more later:
        a push returns the newly final words, then the tentative ones, which
        replace the previous push's.

        With ``speakers=True`` each word gets a ``speaker``. A word stays not
        final until the speaker model has heard to its end, about a second,
        and its speaker then does not change.

        Example:
            >>> transcriber = Transcriber("kyutai-stt-1b-en-fr")
            >>> with transcriber.live(48000) as live:
            ...     for block in microphone_blocks():
            ...         for word in live.push(block):
            ...             if word.is_final:
            ...                 print(word.text, end=" ", flush=True)
        """
        if sample_rate <= 0:
            raise ValueError("sample_rate must be positive")
        handle = c_void_p()
        check_error(_lib.kjarni_transcriber_live(self._handle, sample_rate, byref(handle)))
        return LiveTranscription(handle)

    @staticmethod
    def _take(raw: KjarniTranscription) -> Transcript:
        try:
            speaker = lambda s: s if s >= 0 else None
            words: List[List[Word]] = [[] for _ in range(raw.len)]
            for i in range(raw.words_len):
                w = raw.words[i]
                if w.segment < raw.len:
                    words[w.segment].append(Word(
                        _decode(w.text), w.start, w.end, speaker(w.speaker),
                        None if w.probability < 0 else w.probability,
                    ))
            segments = [
                Segment(s.start, s.end, _decode(s.text), speaker(s.speaker), words[i])
                for i, s in ((i, raw.segments[i]) for i in range(raw.len))
            ]
            return Transcript(_decode(raw.text), _decode(raw.language), raw.duration_secs, segments)
        finally:
            _lib.kjarni_transcription_free(raw)


def _float_buffer(samples):
    """A ctypes float array over `samples`, sharing memory when it is float32 already.

    Building one from a list unpacks every sample through Python, which for an hour
    of 16 kHz audio is 57 million calls, so buffers are used as they are.
    """
    if hasattr(samples, "astype") and hasattr(samples, "__array_interface__"):
        import numpy as np  # only reached when given an array, so numpy is present
        samples = np.ascontiguousarray(samples, dtype=np.float32)
    try:
        view = memoryview(samples)
    except TypeError:
        return (c_float * len(samples))(*samples)
    if view.format != "f" or not view.c_contiguous:
        return (c_float * len(samples))(*samples)
    array_type = c_float * (view.nbytes // 4)
    return array_type.from_buffer_copy(view) if view.readonly else array_type.from_buffer(view)


class LiveTranscription:
    """A transcription fed audio as it is recorded, from `Transcriber.live`.

    Usable as a context manager: leaving the block frees it. Call `finish` for
    the words after the last of the audio.
    """

    def __init__(self, handle: c_void_p):
        self._handle = handle

    def push(self, samples: Sequence[float]) -> List[LiveWord]:
        """Add mono samples in -1..1 at the session's sample rate, any number at a
        time, and return the words they complete, possibly none.

        Accepts a list or any buffer of float32, such as a NumPy array.
        """
        self._check_open()
        buf = _float_buffer(samples)
        raw = KjarniLiveWords()
        try:
            check_error(_lib.kjarni_live_push(self._handle, buf, len(buf), byref(raw)))
            return _live_words(raw)
        finally:
            _lib.kjarni_live_words_free(raw)

    def finish(self) -> List[LiveWord]:
        """End the session and return the words still to come. Pushing after this
        raises."""
        self._check_open()
        raw = KjarniLiveWords()
        try:
            check_error(_lib.kjarni_live_finish(self._handle, byref(raw)))
            return _live_words(raw)
        finally:
            _lib.kjarni_live_words_free(raw)

    def close(self) -> None:
        """Free the session. Safe to call more than once."""
        if getattr(self, "_handle", None):
            _lib.kjarni_live_free(self._handle)
            self._handle = None

    def _check_open(self) -> None:
        if not self._handle:
            raise ValueError("this live transcription is closed")

    def __enter__(self) -> "LiveTranscription":
        return self

    def __exit__(self, *exc) -> None:
        self.close()

    def __del__(self):
        self.close()


def _live_words(raw: KjarniLiveWords) -> List[LiveWord]:
    return [
        LiveWord(
            _decode(w.text),
            w.start,
            bool(w.is_final),
            w.speaker if w.speaker >= 0 else None,
        )
        for w in (raw.words[i] for i in range(raw.len))
    ]
