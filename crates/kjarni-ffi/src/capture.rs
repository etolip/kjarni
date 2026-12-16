//! Audio capture over the C ABI: the microphone, what the computer plays, or
//! a file played back as a device would, read as mono samples at a chosen
//! rate.
//!
//! Each capture is its own stream, so a microphone and system audio can be
//! open at once and kept as separate tracks. Samples are pulled with
//! `kjarni_capture_read`; recording runs on threads of its own in between.

use std::ffi::{CStr, CString, c_char};
use std::path::PathBuf;
use std::ptr;
use std::time::Duration;

use kjarni::capture::{
    Capture, CaptureOptions, DEFAULT_SAMPLE_RATE, Device, Read, Source, WavError,
};

use crate::KjarniErrorCode;
use crate::error::set_last_error;

/// Where captured audio comes from.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KjarniAudioSource {
    /// A microphone or other input.
    Microphone = 0,
    /// What the computer plays: WASAPI loopback on Windows, a process tap on
    /// macOS 14.2 or newer, the PulseAudio or PipeWire monitor of the default
    /// output on Linux.
    SystemAudio = 1,
    /// An audio file played back at its own pace, as a device would deliver
    /// it. `device` is the file's path. Needs no audio hardware.
    File = 2,
}

/// How to open a capture. Start from `kjarni_capture_config_default`.
#[repr(C)]
pub struct KjarniCaptureConfig {
    pub source: KjarniAudioSource,
    /// The device by name or part of it, null for the system's default; for
    /// `KJARNI_AUDIO_SOURCE_FILE`, the file's path.
    pub device: *const c_char,
    /// The rate samples are delivered at, resampled from the device's.
    /// 0 = 16000.
    pub sample_rate: u32,
    /// Null, or a path to also write what is captured to, as 16-bit mono WAV
    /// at `sample_rate`.
    pub wav_path: *const c_char,
}

/// The default configuration: the default microphone at 16 kHz, no WAV file.
#[unsafe(no_mangle)]
pub extern "C" fn kjarni_capture_config_default() -> KjarniCaptureConfig {
    KjarniCaptureConfig {
        source: KjarniAudioSource::Microphone,
        device: ptr::null(),
        sample_rate: DEFAULT_SAMPLE_RATE,
        wav_path: ptr::null(),
    }
}

/// An audio device. Strings are owned by the enclosing [`KjarniAudioDevices`].
#[repr(C)]
pub struct KjarniAudioDevice {
    /// The name to open it by.
    pub name: *mut c_char,
    /// A longer description, empty when the system gives none.
    pub description: *mut c_char,
    pub is_default: bool,
}

/// A list of audio devices. Free with [`kjarni_audio_devices_free`].
#[repr(C)]
pub struct KjarniAudioDevices {
    pub devices: *mut KjarniAudioDevice,
    pub len: usize,
}

fn c_string(text: &str) -> *mut c_char {
    CString::new(text.replace('\0', ""))
        .expect("NULs removed")
        .into_raw()
}

impl KjarniAudioDevices {
    fn empty() -> Self {
        Self {
            devices: ptr::null_mut(),
            len: 0,
        }
    }

    fn from_devices(devices: Vec<Device>) -> Self {
        if devices.is_empty() {
            return Self::empty();
        }
        let devices: Box<[KjarniAudioDevice]> = devices
            .iter()
            .map(|d| KjarniAudioDevice {
                name: c_string(&d.name),
                description: c_string(&d.description),
                is_default: d.is_default,
            })
            .collect();
        let len = devices.len();
        Self {
            devices: Box::into_raw(devices) as *mut KjarniAudioDevice,
            len,
        }
    }
}

/// List the devices `source` can capture from. Linux lists ALSA's devices for
/// the microphone and the default output's monitor for system audio. A file
/// source has none.
///
/// # Safety
///
/// - `out` must be a valid, writable pointer. It is written on success and on
///   failure; free it with `kjarni_audio_devices_free` either way.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_audio_devices(
    source: KjarniAudioSource,
    out: *mut KjarniAudioDevices,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_audio_devices",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            if out.is_null() {
                return KjarniErrorCode::NullPointer;
            }
            let source = match source {
                KjarniAudioSource::Microphone => Source::Microphone,
                KjarniAudioSource::SystemAudio => Source::SystemAudio,
                KjarniAudioSource::File => Source::File(PathBuf::new()),
            };
            match kjarni::capture::devices(&source) {
                Ok(devices) => {
                    unsafe { *out = KjarniAudioDevices::from_devices(devices) };
                    KjarniErrorCode::Ok
                }
                Err(e) => {
                    unsafe { *out = KjarniAudioDevices::empty() };
                    set_last_error(e.to_string());
                    KjarniErrorCode::DeviceLost
                }
            }
        },
    )
}

/// Free a device list and every string in it.
///
/// # Safety
///
/// - `devices` must be a value written by `kjarni_audio_devices`, passed here
///   exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_audio_devices_free(devices: KjarniAudioDevices) {
    crate::panic::guard("kjarni_audio_devices_free", (), || unsafe {
        if devices.devices.is_null() {
            return;
        }
        let devices = Box::from_raw(ptr::slice_from_raw_parts_mut(devices.devices, devices.len));
        for device in devices.iter() {
            for text in [device.name, device.description] {
                if !text.is_null() {
                    let _ = CString::from_raw(text);
                }
            }
        }
    })
}

/// Opaque handle to a capture. Free with [`kjarni_capture_free`].
pub struct KjarniCapture {
    inner: Capture,
    device_name: CString,
}

/// # Safety
///
/// `text` must be null or a valid C string.
unsafe fn optional_str(text: *const c_char, what: &str) -> Result<Option<String>, KjarniErrorCode> {
    if text.is_null() {
        return Ok(None);
    }
    match unsafe { CStr::from_ptr(text) }.to_str() {
        Ok(s) => Ok(Some(s.to_string())),
        Err(_) => {
            set_last_error(format!("{what} is not valid UTF-8"));
            Err(KjarniErrorCode::InvalidUtf8)
        }
    }
}

/// Open a source and start recording. It records until stopped or freed,
/// keeping up to ten minutes of what has not been read.
///
/// Fails with `KJARNI_ERROR_CODE_DEVICE_LOST` when the device cannot be found
/// or opened (no microphone, a name that matches none, system audio the
/// platform cannot record), and `KJARNI_ERROR_CODE_INVALID_CONFIG` when a file
/// cannot be read or a WAV file cannot be created.
///
/// # Safety
///
/// - `config` must point to a valid configuration; its strings must be null or
///   valid C strings, and need not outlive the call.
/// - `out` must be a valid, writable pointer. It receives a handle on success
///   and null on failure.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_capture_open(
    config: *const KjarniCaptureConfig,
    out: *mut *mut KjarniCapture,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_capture_open",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if config.is_null() || out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *out = ptr::null_mut();
                let config = &*config;
                let device = match optional_str(config.device, "the device") {
                    Ok(d) => d,
                    Err(code) => return code,
                };
                let wav = match optional_str(config.wav_path, "the WAV path") {
                    Ok(w) => w,
                    Err(code) => return code,
                };
                let source = match config.source {
                    KjarniAudioSource::Microphone => Source::Microphone,
                    KjarniAudioSource::SystemAudio => Source::SystemAudio,
                    KjarniAudioSource::File => match &device {
                        Some(path) => Source::File(PathBuf::from(path)),
                        None => {
                            set_last_error("a file source needs the file's path as its device");
                            return KjarniErrorCode::InvalidConfig;
                        }
                    },
                };
                let is_device = config.source != KjarniAudioSource::File;
                let mut options =
                    CaptureOptions::new(source).sample_rate(if config.sample_rate == 0 {
                        DEFAULT_SAMPLE_RATE
                    } else {
                        config.sample_rate
                    });
                if is_device && let Some(device) = device {
                    options = options.device(device);
                }
                if let Some(wav) = wav {
                    options = options.wav(wav);
                }
                match Capture::open(options) {
                    Ok(capture) => {
                        let device_name = CString::new(capture.device_name().replace('\0', ""))
                            .expect("NULs removed");
                        *out = Box::into_raw(Box::new(KjarniCapture {
                            inner: capture,
                            device_name,
                        }));
                        KjarniErrorCode::Ok
                    }
                    Err(e) => {
                        set_last_error(e.to_string());
                        if is_device && e.downcast_ref::<WavError>().is_none() {
                            KjarniErrorCode::DeviceLost
                        } else {
                            KjarniErrorCode::InvalidConfig
                        }
                    }
                }
            }
        },
    )
}

/// The rate samples are delivered at, or 0 for a null handle.
///
/// # Safety
///
/// - `capture` must be null or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_capture_sample_rate(capture: *const KjarniCapture) -> u32 {
    crate::panic::guard("kjarni_capture_sample_rate", 0, || unsafe {
        if capture.is_null() {
            0
        } else {
            (*capture).inner.sample_rate()
        }
    })
}

/// The name of the device being recorded, or the file's path. Owned by the
/// capture and valid until it is freed; null for a null handle.
///
/// # Safety
///
/// - `capture` must be null or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_capture_device_name(
    capture: *const KjarniCapture,
) -> *const c_char {
    crate::panic::guard("kjarni_capture_device_name", ptr::null(), || unsafe {
        if capture.is_null() {
            ptr::null()
        } else {
            (*capture).device_name.as_ptr()
        }
    })
}

/// Read up to `len` mono samples in -1..1, waiting up to `timeout_ms` for
/// some to come. `*out_len` is how many were written.
///
/// Returns `KJARNI_ERROR_CODE_OK` with at least one sample,
/// `KJARNI_ERROR_CODE_TIMEOUT` when none came in time,
/// `KJARNI_ERROR_CODE_STREAM_ENDED` once the capture has been stopped or a
/// file has played to its end and every sample has been read, and
/// `KJARNI_ERROR_CODE_DEVICE_LOST` once the device has failed or gone away
/// (samples from before that are read first).
///
/// # Safety
///
/// - `capture` must be a live handle.
/// - `buffer` must point to `len` writable floats.
/// - `out_len` must be a valid, writable pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_capture_read(
    capture: *const KjarniCapture,
    buffer: *mut f32,
    len: usize,
    timeout_ms: u32,
    out_len: *mut usize,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_capture_read",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if capture.is_null() || out_len.is_null() || buffer.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *out_len = 0;
                if len == 0 {
                    set_last_error("the buffer must hold at least one sample");
                    return KjarniErrorCode::InvalidConfig;
                }
                let timeout = Duration::from_millis(timeout_ms as u64);
                match (*capture).inner.read_with(timeout, len) {
                    Ok(Read::Samples(samples)) => {
                        ptr::copy_nonoverlapping(samples.as_ptr(), buffer, samples.len());
                        *out_len = samples.len();
                        KjarniErrorCode::Ok
                    }
                    Ok(Read::Nothing) => KjarniErrorCode::Timeout,
                    Ok(Read::Ended) => KjarniErrorCode::StreamEnded,
                    Err(e) => {
                        set_last_error(e.to_string());
                        KjarniErrorCode::DeviceLost
                    }
                }
            }
        },
    )
}

/// Stop recording and finish the WAV file, if one is written. Samples not yet
/// read can still be read; after them reads end with
/// `KJARNI_ERROR_CODE_STREAM_ENDED`. Fails with
/// `KJARNI_ERROR_CODE_INVALID_CONFIG` if writing the WAV file failed.
/// Stopping twice does nothing.
///
/// # Safety
///
/// - `capture` must be a live handle, not used from another thread during the
///   call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_capture_stop(capture: *mut KjarniCapture) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_capture_stop",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if capture.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                match (*capture).inner.stop() {
                    Ok(()) => KjarniErrorCode::Ok,
                    Err(e) => {
                        set_last_error(e.to_string());
                        KjarniErrorCode::InvalidConfig
                    }
                }
            }
        },
    )
}

/// Stop recording if it has not been, and free the capture.
///
/// # Safety
///
/// - `capture` must be null, or a handle from `kjarni_capture_open` not
///   already freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_capture_free(capture: *mut KjarniCapture) {
    crate::panic::guard("kjarni_capture_free", (), || unsafe {
        if !capture.is_null() {
            let _ = Box::from_raw(capture);
        }
    })
}

#[cfg(test)]
mod tests;
