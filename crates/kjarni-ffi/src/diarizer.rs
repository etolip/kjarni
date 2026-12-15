//! Who speaks when (Nemotron 3 Diarization) over the C ABI, without a
//! transcript.
//!
//! A handle owns the loaded model. A recording comes back as speaker turns:
//! start and end in seconds and a speaker numbered from 0 in the order
//! speakers are first heard.

use crate::error::set_last_error;
use crate::transcriber::error_code;
use crate::{KjarniErrorCode, get_runtime, owned_c_string};
use kjarni::diarizer::{Diarization, Diarizer, SpeakerTurn};
use kjarni::transcriber::TranscriberError;
use std::ffi::{CStr, c_char};
use std::ptr;

/// Configuration for a Diarizer.
#[repr(C)]
pub struct KjarniDiarizerConfig {
    /// At most this many speakers, the ones heard longest; speech the model
    /// gives to anyone else goes to the kept speaker heard nearest it. 0 for
    /// no limit.
    pub max_speakers: usize,
    /// Non-zero suppresses download progress.
    pub quiet: i32,
}

/// Get default diarizer configuration: no speaker limit.
#[unsafe(no_mangle)]
pub extern "C" fn kjarni_diarizer_config_default() -> KjarniDiarizerConfig {
    KjarniDiarizerConfig {
        max_speakers: 0,
        quiet: 0,
    }
}

/// One stretch of speech by one speaker.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KjarniSpeakerTurn {
    /// Seconds from the start of the recording.
    pub start: f32,
    pub end: f32,
    /// Numbered from 0 in the order speakers are first heard.
    pub speaker: usize,
}

/// Who speaks when. Free with [`kjarni_diarization_free`].
#[repr(C)]
pub struct KjarniDiarization {
    /// Sorted by start time, then speaker. Two speakers' turns overlap where
    /// they talk at once.
    pub turns: *mut KjarniSpeakerTurn,
    pub len: usize,
    /// How many speakers are heard.
    pub speakers: usize,
    /// The recording's length in seconds.
    pub duration_secs: f32,
}

impl KjarniDiarization {
    fn empty() -> Self {
        Self {
            turns: ptr::null_mut(),
            len: 0,
            speakers: 0,
            duration_secs: 0.0,
        }
    }

    fn from_result(d: Diarization) -> Self {
        let turns: Box<[KjarniSpeakerTurn]> = d
            .turns
            .iter()
            .map(|t| KjarniSpeakerTurn {
                start: t.start,
                end: t.end,
                speaker: t.speaker,
            })
            .collect();
        let len = turns.len();
        Self {
            turns: if len == 0 {
                ptr::null_mut()
            } else {
                Box::into_raw(turns) as *mut KjarniSpeakerTurn
            },
            len,
            speakers: d.speakers,
            duration_secs: d.duration_secs,
        }
    }

    /// The Rust value, borrowing nothing.
    ///
    /// # Safety
    ///
    /// `turns` must be null with `len` 0, or point to `len` turns.
    unsafe fn to_result(&self) -> Diarization {
        let turns = if self.turns.is_null() || self.len == 0 {
            &[][..]
        } else {
            unsafe { std::slice::from_raw_parts(self.turns, self.len) }
        };
        Diarization {
            turns: turns
                .iter()
                .map(|t| SpeakerTurn {
                    start: t.start,
                    end: t.end,
                    speaker: t.speaker,
                })
                .collect(),
            speakers: self.speakers,
            duration_secs: self.duration_secs,
        }
    }
}

/// Opaque handle to a Diarizer.
pub struct KjarniDiarizer {
    inner: Diarizer,
}

fn fail(e: TranscriberError) -> KjarniErrorCode {
    set_last_error(e.to_string());
    error_code(&e)
}

/// Create a new Diarizer. Downloads the model (about 400 MB) on first use.
///
/// # Safety
///
/// - `config` must be null (defaults) or point to a valid config.
/// - `out` must be a valid, writable pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_diarizer_new(
    config: *const KjarniDiarizerConfig,
    out: *mut *mut KjarniDiarizer,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_diarizer_new",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *out = ptr::null_mut();
                let default_config = kjarni_diarizer_config_default();
                let config = config.as_ref().unwrap_or(&default_config);
                let mut builder = Diarizer::builder();
                if config.max_speakers > 0 {
                    builder = builder.max_speakers(config.max_speakers);
                }
                if config.quiet != 0 {
                    builder = builder.quiet();
                }
                match get_runtime().block_on(builder.build()) {
                    Ok(inner) => {
                        *out = Box::into_raw(Box::new(KjarniDiarizer { inner }));
                        KjarniErrorCode::Ok
                    }
                    Err(e) => fail(e),
                }
            }
        },
    )
}

/// Free a Diarizer.
///
/// # Safety
///
/// `diarizer` must be null, or a handle from `kjarni_diarizer_new` not
/// already freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_diarizer_free(diarizer: *mut KjarniDiarizer) {
    crate::panic::guard("kjarni_diarizer_free", (), || unsafe {
        if !diarizer.is_null() {
            let _ = Box::from_raw(diarizer);
        }
    })
}

/// Runs `diarize` with the diarizer, writing what it gives to `out`.
unsafe fn diarize_into(
    func: &'static str,
    diarizer: *const KjarniDiarizer,
    out: *mut KjarniDiarization,
    diarize: impl FnOnce(&Diarizer) -> Result<Diarization, KjarniErrorCode>,
) -> KjarniErrorCode {
    crate::panic::guard(func, KjarniErrorCode::Panic, || -> KjarniErrorCode {
        unsafe {
            if diarizer.is_null() || out.is_null() {
                return KjarniErrorCode::NullPointer;
            }
            *out = KjarniDiarization::empty();
            match diarize(&(*diarizer).inner) {
                Ok(d) => {
                    *out = KjarniDiarization::from_result(d);
                    KjarniErrorCode::Ok
                }
                Err(code) => code,
            }
        }
    })
}

/// Who speaks when in an audio file (WAV, MP3, FLAC, OGG and the other
/// formats the transcriber reads).
///
/// # Safety
///
/// - `diarizer` must be a live handle; `path` a nul-terminated string.
/// - `out` must be a valid, writable pointer. It is written on success and
///   on failure; free it with `kjarni_diarization_free` either way.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_diarizer_diarize_file(
    diarizer: *const KjarniDiarizer,
    path: *const c_char,
    out: *mut KjarniDiarization,
) -> KjarniErrorCode {
    unsafe {
        diarize_into("kjarni_diarizer_diarize_file", diarizer, out, |d| {
            if path.is_null() {
                return Err(KjarniErrorCode::NullPointer);
            }
            let Ok(path) = CStr::from_ptr(path).to_str() else {
                return Err(KjarniErrorCode::InvalidUtf8);
            };
            d.diarize_file(path).map_err(fail)
        })
    }
}

/// Who speaks when in `len` mono samples at `sample_rate`.
///
/// # Safety
///
/// - `diarizer` must be a live handle; `samples` must point to `len` floats
///   (or be null with `len` 0).
/// - `out` as for `kjarni_diarizer_diarize_file`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_diarizer_diarize_audio(
    diarizer: *const KjarniDiarizer,
    samples: *const f32,
    len: usize,
    sample_rate: u32,
    out: *mut KjarniDiarization,
) -> KjarniErrorCode {
    unsafe {
        diarize_into("kjarni_diarizer_diarize_audio", diarizer, out, |d| {
            let samples = if len == 0 {
                &[][..]
            } else if samples.is_null() {
                return Err(KjarniErrorCode::NullPointer);
            } else {
                std::slice::from_raw_parts(samples, len)
            };
            d.diarize_audio(samples, sample_rate).map_err(fail)
        })
    }
}

/// The turns as RTTM, the format pyannote and the DIHARD scoring tools read:
/// one `SPEAKER` line a turn, `file_id` naming the recording (null for
/// "audio"), speakers as `speaker_1`, `speaker_2` and so on. Free with
/// `kjarni_string_free`. Null if `diarization` is null or `file_id` is not
/// UTF-8.
///
/// # Safety
///
/// `diarization` must be null or point to a diarization Kjarni wrote;
/// `file_id` null or nul-terminated.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_diarization_to_rttm(
    diarization: *const KjarniDiarization,
    file_id: *const c_char,
) -> *mut c_char {
    crate::panic::guard("kjarni_diarization_to_rttm", ptr::null_mut(), || unsafe {
        let Some(d) = diarization.as_ref() else {
            return ptr::null_mut();
        };
        let file_id = if file_id.is_null() {
            "audio"
        } else {
            match CStr::from_ptr(file_id).to_str() {
                Ok(s) => s,
                Err(_) => return ptr::null_mut(),
            }
        };
        owned_c_string(&d.to_result().to_rttm(file_id))
    })
}

/// Free a diarization's turns.
///
/// # Safety
///
/// `diarization` must be one Kjarni wrote and not already freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_diarization_free(diarization: KjarniDiarization) {
    crate::panic::guard("kjarni_diarization_free", (), || unsafe {
        if !diarization.turns.is_null() && diarization.len > 0 {
            let _ = Box::from_raw(std::ptr::slice_from_raw_parts_mut(
                diarization.turns,
                diarization.len,
            ));
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn path(name: &str) -> CString {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../kjarni/tests/fixtures")
            .join(name);
        CString::new(p.to_str().unwrap()).unwrap()
    }

    #[test]
    fn null_handles_and_outputs_are_refused() {
        unsafe {
            assert_eq!(
                kjarni_diarizer_new(ptr::null(), ptr::null_mut()),
                KjarniErrorCode::NullPointer
            );
            let mut out = KjarniDiarization::empty();
            assert_eq!(
                kjarni_diarizer_diarize_file(ptr::null(), path("speech.wav").as_ptr(), &mut out),
                KjarniErrorCode::NullPointer
            );
            assert!(kjarni_diarization_to_rttm(ptr::null(), ptr::null()).is_null());
            kjarni_diarization_free(KjarniDiarization::empty());
            kjarni_diarizer_free(ptr::null_mut());
        }
    }

    #[test]
    fn rttm_comes_from_the_turns() {
        let turns = [
            KjarniSpeakerTurn {
                start: 0.32,
                end: 2.35,
                speaker: 0,
            },
            KjarniSpeakerTurn {
                start: 11.75,
                end: 13.4,
                speaker: 1,
            },
        ];
        let d = KjarniDiarization::from_result(Diarization {
            turns: turns
                .iter()
                .map(|t| SpeakerTurn {
                    start: t.start,
                    end: t.end,
                    speaker: t.speaker,
                })
                .collect(),
            speakers: 2,
            duration_secs: 35.0,
        });
        unsafe {
            assert_eq!(std::slice::from_raw_parts(d.turns, d.len), &turns[..]);
            let id = CString::new("call").unwrap();
            let rttm = kjarni_diarization_to_rttm(&d, id.as_ptr());
            assert_eq!(
                CStr::from_ptr(rttm).to_str().unwrap(),
                "SPEAKER call 1 0.320 2.030 <NA> <NA> speaker_1 <NA> <NA>\n\
                 SPEAKER call 1 11.750 1.650 <NA> <NA> speaker_2 <NA> <NA>\n"
            );
            crate::kjarni_string_free(rttm);
            kjarni_diarization_free(d);
        }
    }

    /// The handle gives what the library gives, from a file and from
    /// samples, and a limit of one speaker names one.
    #[test]
    #[ignore = "requires model weights"]
    fn the_handle_diarizes_as_the_library_does() {
        let want = get_runtime()
            .block_on(Diarizer::builder().quiet().build())
            .unwrap()
            .diarize_file(path("two_speakers.flac").to_str().unwrap())
            .unwrap();
        unsafe {
            let mut config = kjarni_diarizer_config_default();
            config.quiet = 1;
            let mut handle = ptr::null_mut();
            assert_eq!(
                kjarni_diarizer_new(&config, &mut handle),
                KjarniErrorCode::Ok
            );
            let mut out = KjarniDiarization::empty();
            assert_eq!(
                kjarni_diarizer_diarize_file(handle, path("two_speakers.flac").as_ptr(), &mut out),
                KjarniErrorCode::Ok
            );
            assert_eq!(out.to_result(), want);
            kjarni_diarization_free(out);

            let mut missing = KjarniDiarization::empty();
            assert_eq!(
                kjarni_diarizer_diarize_file(handle, path("nope.wav").as_ptr(), &mut missing),
                KjarniErrorCode::InvalidConfig
            );
            assert!(missing.turns.is_null());
            kjarni_diarizer_free(handle);

            config.max_speakers = 1;
            assert_eq!(
                kjarni_diarizer_new(&config, &mut handle),
                KjarniErrorCode::Ok
            );
            let audio = kjarni_transformers::audio::load_audio(
                path("two_speakers.flac").to_str().unwrap(),
                &kjarni_transformers::audio::AudioLoaderConfig {
                    target_sample_rate: 16_000,
                    mono: true,
                    normalize: false,
                    max_duration_secs: None,
                    target_duration_secs: None,
                },
            )
            .unwrap();
            let mut one = KjarniDiarization::empty();
            assert_eq!(
                kjarni_diarizer_diarize_audio(
                    handle,
                    audio.samples.as_ptr(),
                    audio.samples.len(),
                    16_000,
                    &mut one
                ),
                KjarniErrorCode::Ok
            );
            assert_eq!(one.speakers, 1);
            kjarni_diarization_free(one);
            kjarni_diarizer_free(handle);
        }
    }
}
