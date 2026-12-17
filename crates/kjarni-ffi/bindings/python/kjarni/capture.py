"""Audio capture: the microphone, what the computer plays, or a file played back
as a device would, read as mono float32 samples at a chosen rate.

    from kjarni import Capture, Transcriber

    t = Transcriber("kyutai-stt-1b-en-fr")
    with Capture(sample_rate=24000) as mic, t.live(24000) as live:
        for samples in mic:
            for word in live.push(samples):
                print(word.text, end=" ", flush=True)

Each Capture is its own stream, so the microphone and system audio can be
open at once and kept as separate tracks.
"""

from array import array
from ctypes import (
    POINTER, Structure, byref, c_bool, c_char_p, c_float, c_int, c_size_t, c_uint32, c_void_p,
    string_at,
)
from enum import IntEnum
from typing import Iterator, List, NamedTuple, Optional, Union
import os

from ._ffi import _lib, check_error, encode_or_none, KjarniError


class AudioSource(IntEnum):
    """Where captured audio comes from."""

    MICROPHONE = 0
    """A microphone or other input."""
    SYSTEM_AUDIO = 1
    """What the computer plays: WASAPI loopback on Windows, a process tap on
    macOS 14.2 or newer, the PulseAudio or PipeWire monitor on Linux."""
    FILE = 2
    """An audio file played back at its own pace, as a device would deliver it.
    The device is the file's path. Needs no audio hardware."""


class AudioDevice(NamedTuple):
    """A device that can be captured from."""

    name: str
    """The name to open it by."""
    description: str
    is_default: bool


class _KjarniCaptureConfig(Structure):
    _fields_ = [
        ("source", c_int),
        ("device", c_char_p),
        ("sample_rate", c_uint32),
        ("wav_path", c_char_p),
    ]


class _KjarniAudioDevice(Structure):
    _fields_ = [
        ("name", c_char_p),
        ("description", c_char_p),
        ("is_default", c_bool),
    ]


class _KjarniAudioDevices(Structure):
    _fields_ = [
        ("devices", POINTER(_KjarniAudioDevice)),
        ("len", c_size_t),
    ]


_lib.kjarni_capture_config_default.restype = _KjarniCaptureConfig
_lib.kjarni_capture_config_default.argtypes = []
_lib.kjarni_audio_devices.restype = c_int
_lib.kjarni_audio_devices.argtypes = [c_int, POINTER(_KjarniAudioDevices)]
_lib.kjarni_audio_devices_free.restype = None
_lib.kjarni_audio_devices_free.argtypes = [_KjarniAudioDevices]
_lib.kjarni_capture_open.restype = c_int
_lib.kjarni_capture_open.argtypes = [POINTER(_KjarniCaptureConfig), POINTER(c_void_p)]
_lib.kjarni_capture_sample_rate.restype = c_uint32
_lib.kjarni_capture_sample_rate.argtypes = [c_void_p]
_lib.kjarni_capture_device_name.restype = c_char_p
_lib.kjarni_capture_device_name.argtypes = [c_void_p]
_lib.kjarni_capture_read.restype = c_int
_lib.kjarni_capture_read.argtypes = [
    c_void_p, POINTER(c_float), c_size_t, c_uint32, POINTER(c_size_t),
]
_lib.kjarni_capture_stop.restype = c_int
_lib.kjarni_capture_stop.argtypes = [c_void_p]
_lib.kjarni_capture_free.restype = None
_lib.kjarni_capture_free.argtypes = [c_void_p]


def _decode(raw: Optional[bytes]) -> str:
    return raw.decode("utf-8", errors="replace") if raw else ""


def audio_devices(source: AudioSource = AudioSource.MICROPHONE) -> List[AudioDevice]:
    """The devices `source` can capture from. On Linux, ALSA's devices for the
    microphone and the default output's monitor for system audio."""
    raw = _KjarniAudioDevices()
    try:
        check_error(_lib.kjarni_audio_devices(int(source), byref(raw)))
        return [
            AudioDevice(_decode(d.name), _decode(d.description), bool(d.is_default))
            for d in (raw.devices[i] for i in range(raw.len))
        ]
    finally:
        _lib.kjarni_audio_devices_free(raw)


class Capture:
    """Records a source until stopped or closed, keeping up to ten minutes of
    what has not been read.

    Usable as a context manager, and iterable: iterating yields each read's
    samples until the source ends.

    Args:
        source: Where the audio comes from.
        device: The device by name or part of it, or None for the default. For
            `AudioSource.FILE`, the file's path.
        sample_rate: The rate samples are delivered at, resampled from the
            device's.
        wav_path: Also write what is captured here, as 16-bit mono WAV.

    Raises:
        KjarniException: with code `KjarniError.DEVICE_LOST` when the device
            cannot be found or opened.
    """

    def __init__(
        self,
        source: AudioSource = AudioSource.MICROPHONE,
        device: Optional[Union[str, os.PathLike]] = None,
        sample_rate: int = 16000,
        wav_path: Optional[Union[str, os.PathLike]] = None,
    ):
        self._handle = None
        config = _lib.kjarni_capture_config_default()
        config.source = int(source)
        config.device = encode_or_none(os.fspath(device) if device is not None else None)
        config.sample_rate = sample_rate
        config.wav_path = encode_or_none(os.fspath(wav_path) if wav_path is not None else None)
        handle = c_void_p()
        check_error(_lib.kjarni_capture_open(byref(config), byref(handle)))
        self._handle = handle
        self._buffer = (c_float * max(sample_rate, 1))()

    @property
    def sample_rate(self) -> int:
        """The rate samples are delivered at."""
        return _lib.kjarni_capture_sample_rate(self._handle)

    @property
    def device_name(self) -> str:
        """The name of the device being recorded, or the file's path."""
        return _decode(_lib.kjarni_capture_device_name(self._handle))

    def read(self, timeout: float = 0.1) -> Optional[array]:
        """Everything captured since the last read, up to a second of it, waiting
        up to `timeout` seconds for something.

        Returns an `array('f')` of mono samples in -1..1, empty when nothing came
        in time, or None once the capture has stopped or a file has played to its
        end and everything has been read.

        Raises:
            KjarniException: with code `KjarniError.DEVICE_LOST` once the device
                has failed or gone away; samples from before that are read
                first.
        """
        self._check_open()
        n = c_size_t()
        code = _lib.kjarni_capture_read(
            self._handle, self._buffer, len(self._buffer), int(timeout * 1000), byref(n)
        )
        if code == KjarniError.TIMEOUT:
            return array("f")
        if code == KjarniError.STREAM_ENDED:
            return None
        check_error(code)
        out = array("f")
        out.frombytes(string_at(self._buffer, n.value * 4))
        return out

    def __iter__(self) -> Iterator[array]:
        while True:
            samples = self.read()
            if samples is None:
                return
            if samples:
                yield samples

    def stop(self) -> None:
        """Stop recording and finish the WAV file. Samples not yet read can still
        be read. Raises if writing the WAV file failed."""
        self._check_open()
        check_error(_lib.kjarni_capture_stop(self._handle))

    def close(self) -> None:
        """Stop recording and free the capture. Safe to call more than once."""
        if getattr(self, "_handle", None):
            _lib.kjarni_capture_free(self._handle)
            self._handle = None

    def _check_open(self) -> None:
        if not self._handle:
            raise ValueError("this capture is closed")

    def __enter__(self) -> "Capture":
        return self

    def __exit__(self, *exc) -> None:
        self.close()

    def __del__(self):
        self.close()
