//! Text to speech (Kokoro-82M) over the C ABI.
//!
//! A handle owns a loaded model. English text, or phonemes in any voice,
//! comes back as mono samples in -1..1 at the model's sample rate, 24 kHz.

use crate::callback::{KjarniCancelToken, is_cancelled};
use crate::error::set_last_error;
use crate::{
    KjarniDevice, KjarniErrorCode, KjarniStringArray, get_runtime, opt_str, owned_c_string,
};
use kjarni::common::KjarniError;
use kjarni::speaker::{
    DEFAULT_MODEL, DEFAULT_VOICE, SpeakOptions, Speaker, SpeakerError, SpeakerResult, Speech,
};
use std::ffi::{CStr, c_char, c_void};
use std::ptr;

/// Configuration for a Speaker.
#[repr(C)]
pub struct KjarniSpeakerConfig {
    /// On the GPU the decoder runs there; the prosody predictor stays on the CPU.
    pub device: KjarniDevice,
    pub cache_dir: *const c_char,
    /// Model name. Null for "kokoro-82m", the only one in the registry.
    pub model_name: *const c_char,
    /// Folder holding Kokoro, used instead of `model_name`: hexgrad/Kokoro-82M
    /// as it ships, or kjarni-ai/Kokoro-82M's layout. Text needs the English
    /// dictionaries only the latter has; phonemes do not. Null uses the registry.
    pub model_path: *const c_char,
    /// The voice a call without one speaks in. Null for "af_heart". Voices
    /// starting with `a` speak American English and `b` British; several
    /// separated by commas are mixed.
    pub voice: *const c_char,
    /// How fast a call without a speed speaks: above 1 is faster. 0 or below
    /// for 1.
    pub speed: f32,
    /// Non-zero reads words the dictionaries lack, names mostly, with
    /// byt5-g2p (1.2 GB, downloaded with the model). 0 leaves them out.
    pub fallback: i32,
    /// The seed of the noise the voice is made from. The same seed, text and
    /// voice give the same audio.
    pub seed: u64,
    /// Non-zero suppresses progress output.
    pub quiet: i32,
}

/// Get default speaker configuration.
#[unsafe(no_mangle)]
pub extern "C" fn kjarni_speaker_config_default() -> KjarniSpeakerConfig {
    KjarniSpeakerConfig {
        device: KjarniDevice::Cpu,
        cache_dir: ptr::null(),
        model_name: ptr::null(),
        model_path: ptr::null(),
        voice: ptr::null(),
        speed: 1.0,
        fallback: 1,
        seed: 0,
        quiet: 0,
    }
}

/// What one call may set differently from the speaker's configuration.
#[repr(C)]
pub struct KjarniSpeakOptions {
    /// A voice, such as "bm_george"; several separated by commas are mixed.
    /// Null for the speaker's.
    pub voice: *const c_char,
    /// Above 1 speaks faster. 0 or below for the speaker's.
    pub speed: f32,
}

/// Get default speak options: the speaker's voice and speed.
#[unsafe(no_mangle)]
pub extern "C" fn kjarni_speak_options_default() -> KjarniSpeakOptions {
    KjarniSpeakOptions {
        voice: ptr::null(),
        speed: 0.0,
    }
}

/// Mono audio. Free with [`kjarni_audio_free`] when Kjarni made it.
#[repr(C)]
pub struct KjarniAudio {
    /// Samples in -1..1.
    pub samples: *mut f32,
    pub len: usize,
    pub sample_rate: u32,
}

impl KjarniAudio {
    fn empty() -> Self {
        Self {
            samples: ptr::null_mut(),
            len: 0,
            sample_rate: 0,
        }
    }

    fn from_speech(speech: Speech) -> Self {
        let len = speech.samples.len();
        let samples = if len == 0 {
            ptr::null_mut()
        } else {
            Box::into_raw(speech.samples.into_boxed_slice()) as *mut f32
        };
        Self {
            samples,
            len,
            sample_rate: speech.sample_rate,
        }
    }
}

/// Receives one piece of speech as it is made: `len` samples at `sample_rate`,
/// valid only during the call, and the caller's `user_data`. Return false to
/// stop.
pub type KjarniSpeechCallbackFn = Option<
    extern "C" fn(
        samples: *const f32,
        len: usize,
        sample_rate: u32,
        user_data: *mut c_void,
    ) -> bool,
>;

/// Opaque handle to a Speaker.
pub struct KjarniSpeaker {
    inner: Speaker,
}

fn kjarni_error_code(e: &KjarniError) -> KjarniErrorCode {
    match e {
        KjarniError::UnknownModel(_) => KjarniErrorCode::ModelNotFound,
        KjarniError::ModelNotDownloaded(_) => KjarniErrorCode::ModelNotDownloaded,
        KjarniError::IncompatibleModel { .. }
        | KjarniError::InvalidConfig(_)
        | KjarniError::NoLabels => KjarniErrorCode::InvalidConfig,
        KjarniError::DownloadFailed { .. } | KjarniError::LoadFailed { .. } => {
            KjarniErrorCode::LoadFailed
        }
        KjarniError::InferenceFailed(_) => KjarniErrorCode::InferenceFailed,
        KjarniError::GpuUnavailable => KjarniErrorCode::GpuUnavailable,
    }
}

fn error_code(e: &SpeakerError) -> KjarniErrorCode {
    match e {
        SpeakerError::UnknownModel(_) => KjarniErrorCode::ModelNotFound,
        SpeakerError::IncompatibleModel { .. }
        | SpeakerError::UnknownVoice { .. }
        | SpeakerError::UnsupportedLanguage(_)
        | SpeakerError::InvalidSpeed(_)
        | SpeakerError::EmptyText
        | SpeakerError::NoDictionaries(_)
        | SpeakerError::Pronunciation(_)
        | SpeakerError::Io(_) => KjarniErrorCode::InvalidConfig,
        SpeakerError::Kjarni(e) => kjarni_error_code(e),
        SpeakerError::Synthesis(_) => KjarniErrorCode::InferenceFailed,
    }
}

fn fail(e: SpeakerError) -> KjarniErrorCode {
    set_last_error(e.to_string());
    error_code(&e)
}

/// The Rust options `options` points at; null is the speaker's own.
///
/// # Safety
///
/// `options` must be null or point to valid options whose voice is null or
/// nul-terminated.
unsafe fn speak_options(
    options: *const KjarniSpeakOptions,
) -> Result<SpeakOptions, KjarniErrorCode> {
    let Some(options) = (unsafe { options.as_ref() }) else {
        return Ok(SpeakOptions::default());
    };
    let voice = unsafe { opt_str(options.voice) }?;
    Ok(SpeakOptions {
        voice: voice.map(str::to_string),
        // NaN is passed on, to be refused as a speed.
        speed: (options.speed > 0.0 || options.speed.is_nan()).then_some(options.speed),
    })
}

/// Create a new Speaker. Downloads the model on first use, and byt5-g2p with
/// it when `fallback` is set.
///
/// # Safety
///
/// - `config` must be null (defaults) or point to a valid config whose strings
///   are null or nul-terminated.
/// - `out` must be a valid, writable pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_new(
    config: *const KjarniSpeakerConfig,
    out: *mut *mut KjarniSpeaker,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_speaker_new",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *out = ptr::null_mut();
                let default_config = kjarni_speaker_config_default();
                let config = if config.is_null() {
                    &default_config
                } else {
                    &*config
                };
                let (model, cache_dir, model_path, voice) = match (
                    opt_str(config.model_name),
                    opt_str(config.cache_dir),
                    opt_str(config.model_path),
                    opt_str(config.voice),
                ) {
                    (Ok(m), Ok(c), Ok(p), Ok(v)) => (m, c, p, v),
                    _ => return KjarniErrorCode::InvalidUtf8,
                };
                // A folder is Kokoro whatever it is named.
                let model = model.unwrap_or(if model_path.is_some() {
                    ""
                } else {
                    DEFAULT_MODEL
                });

                let mut builder = Speaker::builder(model)
                    .voice(voice.unwrap_or(DEFAULT_VOICE))
                    .fallback(config.fallback != 0)
                    .seed(config.seed);
                if config.speed > 0.0 || config.speed.is_nan() {
                    builder = builder.speed(config.speed);
                }
                if let Some(path) = model_path {
                    builder = builder.model_path(path);
                }
                builder = match config.device {
                    KjarniDevice::Gpu => builder.gpu(),
                    KjarniDevice::Cpu => builder.cpu(),
                };
                if let Some(dir) = cache_dir {
                    builder = builder.cache_dir(dir);
                }
                if config.quiet != 0 {
                    builder = builder.quiet();
                }

                match get_runtime().block_on(builder.build()) {
                    Ok(inner) => {
                        *out = Box::into_raw(Box::new(KjarniSpeaker { inner }));
                        KjarniErrorCode::Ok
                    }
                    Err(e) => fail(e),
                }
            }
        },
    )
}

/// Free a Speaker.
///
/// # Safety
///
/// - `speaker` must be null, or a handle from `kjarni_speaker_new` not already
///   freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_free(speaker: *mut KjarniSpeaker) {
    crate::panic::guard("kjarni_speaker_free", (), || unsafe {
        if !speaker.is_null() {
            let _ = Box::from_raw(speaker);
        }
    })
}

/// Runs `speak` with the speaker, the input as a string and the options,
/// writing the audio it gives to `out`.
unsafe fn speak_into(
    func: &'static str,
    speaker: *const KjarniSpeaker,
    input: *const c_char,
    options: *const KjarniSpeakOptions,
    out: *mut KjarniAudio,
    speak: fn(&Speaker, &str, &SpeakOptions) -> SpeakerResult<Speech>,
) -> KjarniErrorCode {
    crate::panic::guard(func, KjarniErrorCode::Panic, || -> KjarniErrorCode {
        unsafe {
            if speaker.is_null() || input.is_null() || out.is_null() {
                return KjarniErrorCode::NullPointer;
            }
            *out = KjarniAudio::empty();
            let Ok(input) = CStr::from_ptr(input).to_str() else {
                return KjarniErrorCode::InvalidUtf8;
            };
            let options = match speak_options(options) {
                Ok(o) => o,
                Err(code) => return code,
            };
            match speak(&(*speaker).inner, input, &options) {
                Ok(speech) => {
                    *out = KjarniAudio::from_speech(speech);
                    KjarniErrorCode::Ok
                }
                Err(e) => fail(e),
            }
        }
    })
}

/// English text spoken in a voice's English: American for `a…` voices, British
/// for `b…`. Long text is spoken a few sentences at a time and joined. A voice
/// in another language, empty text, an unknown voice or a speed that is not a
/// number fail with `KJARNI_ERROR_INVALID_CONFIG`.
///
/// # Safety
///
/// - `speaker` must be a live handle; `text` a nul-terminated string.
/// - `options` must be null (the speaker's voice and speed) or point to valid
///   options whose voice is null or nul-terminated.
/// - `out` must be a valid, writable pointer. It is written on success and on
///   failure; free it with `kjarni_audio_free` either way.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_speak(
    speaker: *const KjarniSpeaker,
    text: *const c_char,
    options: *const KjarniSpeakOptions,
    out: *mut KjarniAudio,
) -> KjarniErrorCode {
    unsafe {
        speak_into(
            "kjarni_speaker_speak",
            speaker,
            text,
            options,
            out,
            Speaker::speak_with,
        )
    }
}

/// Phonemes, as `kjarni_speaker_phonemes` gives them or in another language's
/// symbols Kokoro knows, spoken in any voice.
///
/// # Safety
///
/// As for `kjarni_speaker_speak`, with `phonemes` for `text`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_speak_phonemes(
    speaker: *const KjarniSpeaker,
    phonemes: *const c_char,
    options: *const KjarniSpeakOptions,
    out: *mut KjarniAudio,
) -> KjarniErrorCode {
    unsafe {
        speak_into(
            "kjarni_speaker_speak_phonemes",
            speaker,
            phonemes,
            options,
            out,
            Speaker::speak_phonemes,
        )
    }
}

/// English text spoken a few sentences at a time: `callback` gets each piece
/// as soon as it is made, on the calling thread, so playing can start before
/// the rest is made. Returning false from it stops, and the call returns
/// `KJARNI_OK`. Once `cancel_token` is cancelled, from any thread, the call
/// returns `KJARNI_ERROR_CANCELLED` before the next piece.
///
/// # Safety
///
/// - As for `kjarni_speaker_speak`.
/// - `callback` must be safe to call with `user_data` for the length of the
///   call.
/// - `cancel_token` must be null, or a live handle from
///   `kjarni_cancel_token_new` that is not freed during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_stream(
    speaker: *const KjarniSpeaker,
    text: *const c_char,
    options: *const KjarniSpeakOptions,
    callback: KjarniSpeechCallbackFn,
    user_data: *mut c_void,
    cancel_token: *const KjarniCancelToken,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_speaker_stream",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                let Some(callback) = callback else {
                    return KjarniErrorCode::NullPointer;
                };
                if speaker.is_null() || text.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                let Ok(text) = CStr::from_ptr(text).to_str() else {
                    return KjarniErrorCode::InvalidUtf8;
                };
                let options = match speak_options(options) {
                    Ok(o) => o,
                    Err(code) => return code,
                };
                let mut pieces = match (*speaker).inner.stream_with(text, &options) {
                    Ok(pieces) => pieces,
                    Err(e) => return fail(e),
                };
                loop {
                    if is_cancelled(cancel_token) {
                        set_last_error("Speaking was cancelled.".to_string());
                        return KjarniErrorCode::Cancelled;
                    }
                    match pieces.next() {
                        None => return KjarniErrorCode::Ok,
                        Some(Ok(piece)) => {
                            let more = callback(
                                piece.samples.as_ptr(),
                                piece.samples.len(),
                                piece.sample_rate,
                                user_data,
                            );
                            if !more {
                                return KjarniErrorCode::Ok;
                            }
                        }
                        Some(Err(e)) => return fail(e),
                    }
                }
            }
        },
    )
}

/// The phonemes Kokoro reads for English `text` in a voice's English. `voice`
/// is null for the speaker's.
///
/// # Safety
///
/// - `speaker` must be a live handle; `text` a nul-terminated string; `voice`
///   null or a nul-terminated string.
/// - `out` must be a valid, writable pointer. On success it receives a string the
///   caller frees with `kjarni_string_free`; on failure it is set to null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_phonemes(
    speaker: *const KjarniSpeaker,
    text: *const c_char,
    voice: *const c_char,
    out: *mut *mut c_char,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_speaker_phonemes",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if speaker.is_null() || text.is_null() || out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *out = ptr::null_mut();
                let (text, voice) = match (CStr::from_ptr(text).to_str(), opt_str(voice)) {
                    (Ok(t), Ok(v)) => (t, v),
                    _ => return KjarniErrorCode::InvalidUtf8,
                };
                match (*speaker).inner.phonemes(text, voice) {
                    Ok(phonemes) => {
                        *out = owned_c_string(&phonemes);
                        KjarniErrorCode::Ok
                    }
                    Err(e) => fail(e),
                }
            }
        },
    )
}

/// Read `word` as `how` says, ahead of the built-in dictionaries: phonemes
/// between slashes, such as "/kjˈɑɹni/", or another spelling, such as
/// "kyarnee". The word is found as dictionary words are, capitalised or not
/// and with endings such as "'s". Phonemes with a symbol Kokoro has no sound
/// for give `KJARNI_ERROR_INVALID_CONFIG`.
///
/// Text can also give a pronunciation where a word is used:
/// "[Kjarni](/kjˈɑɹni/)", or "[read](+2)" for more stress.
///
/// # Safety
///
/// - `speaker` must be a live handle that no other thread is using.
/// - `word` and `how` must be nul-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_pronounce(
    speaker: *mut KjarniSpeaker,
    word: *const c_char,
    how: *const c_char,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_speaker_pronounce",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if speaker.is_null() || word.is_null() || how.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                let (word, how) =
                    match (CStr::from_ptr(word).to_str(), CStr::from_ptr(how).to_str()) {
                        (Ok(w), Ok(h)) => (w, h),
                        _ => return KjarniErrorCode::InvalidUtf8,
                    };
                match (*speaker).inner.pronounce(word, how) {
                    Ok(()) => KjarniErrorCode::Ok,
                    Err(e) => fail(e),
                }
            }
        },
    )
}

/// `kjarni_speaker_pronounce` for each word in a dictionary file: one word
/// per line, then "/phonemes/" or another spelling; a line starting with "#"
/// is skipped. A file that cannot be read, or a line that cannot be used,
/// gives `KJARNI_ERROR_INVALID_CONFIG` and adds none of the file's words.
///
/// # Safety
///
/// - `speaker` must be a live handle that no other thread is using.
/// - `path` must be a nul-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_load_lexicon(
    speaker: *mut KjarniSpeaker,
    path: *const c_char,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_speaker_load_lexicon",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if speaker.is_null() || path.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                let Ok(path) = CStr::from_ptr(path).to_str() else {
                    return KjarniErrorCode::InvalidUtf8;
                };
                match (*speaker).inner.load_lexicon(path) {
                    Ok(()) => KjarniErrorCode::Ok,
                    Err(e) => fail(e),
                }
            }
        },
    )
}

/// The speaker's voices, by name: "af_heart", "bm_george" and the rest.
///
/// # Safety
///
/// - `speaker` must be a live handle.
/// - `out` must be a valid, writable pointer. On `KJARNI_OK` it receives an array
///   the caller frees with `kjarni_string_array_free`; on failure it is set empty.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_voices(
    speaker: *const KjarniSpeaker,
    out: *mut KjarniStringArray,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_speaker_voices",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if speaker.is_null() || out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                let strings: Box<[*mut c_char]> = (*speaker)
                    .inner
                    .voices()
                    .iter()
                    .map(|v| owned_c_string(v))
                    .collect();
                let len = strings.len();
                *out = KjarniStringArray {
                    strings: if len == 0 {
                        ptr::null_mut()
                    } else {
                        Box::into_raw(strings) as *mut *mut c_char
                    },
                    len,
                };
                KjarniErrorCode::Ok
            }
        },
    )
}

/// Samples per second of the speaker's audio; 0 for a null handle.
///
/// # Safety
///
/// - `speaker` must be null or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_speaker_sample_rate(speaker: *const KjarniSpeaker) -> u32 {
    crate::panic::guard("kjarni_speaker_sample_rate", 0, || unsafe {
        speaker.as_ref().map_or(0, |s| s.inner.sample_rate())
    })
}

/// Free audio Kjarni made.
///
/// # Safety
///
/// - `audio` must be a value written by a speak call, passed here exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_audio_free(audio: KjarniAudio) {
    crate::panic::guard("kjarni_audio_free", (), || unsafe {
        if !audio.samples.is_null() && audio.len > 0 {
            let _ = Box::from_raw(ptr::slice_from_raw_parts_mut(audio.samples, audio.len));
        }
    })
}

/// The audio `audio` points at as Rust speech, copied, or the error code for it.
///
/// # Safety
///
/// `audio` must be null or point to audio whose `samples` holds `len` floats.
unsafe fn read_audio(audio: *const KjarniAudio) -> Result<Speech, KjarniErrorCode> {
    let Some(audio) = (unsafe { audio.as_ref() }) else {
        return Err(KjarniErrorCode::NullPointer);
    };
    if audio.samples.is_null() && audio.len > 0 {
        return Err(KjarniErrorCode::NullPointer);
    }
    if audio.sample_rate == 0 {
        set_last_error("sample_rate must be greater than zero".to_string());
        return Err(KjarniErrorCode::InvalidConfig);
    }
    let samples = if audio.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(audio.samples, audio.len) }.to_vec()
    };
    Ok(Speech {
        samples,
        sample_rate: audio.sample_rate,
    })
}

/// Write audio as a mono 16-bit PCM WAV file of 44 + 2 × `len` bytes.
///
/// # Safety
///
/// - `audio` must point to audio whose `samples` holds `len` floats (null when
///   `len` is 0), such as one a speak call wrote.
/// - `path` must be a nul-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_audio_write_wav(
    audio: *const KjarniAudio,
    path: *const c_char,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_audio_write_wav",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if path.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                let Ok(path) = CStr::from_ptr(path).to_str() else {
                    return KjarniErrorCode::InvalidUtf8;
                };
                match read_audio(audio) {
                    Ok(speech) => match speech.write_wav(path) {
                        Ok(()) => KjarniErrorCode::Ok,
                        Err(e) => fail(e),
                    },
                    Err(code) => code,
                }
            }
        },
    )
}

/// Audio as the bytes of a mono 16-bit PCM WAV file, 44 + 2 × `len` of them.
///
/// `written` receives the size the file needs. With `out` null that is all,
/// so a caller can ask for the size first; otherwise the file is written to
/// `out` if `out_len` is at least that, and the call fails with
/// `KJARNI_ERROR_INVALID_CONFIG` if not.
///
/// # Safety
///
/// - `audio` must point to audio whose `samples` holds `len` floats (null when
///   `len` is 0).
/// - `out` must be null or point to `out_len` writable bytes.
/// - `written` must be a valid, writable pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_audio_to_wav(
    audio: *const KjarniAudio,
    out: *mut u8,
    out_len: usize,
    written: *mut usize,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_audio_to_wav",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if written.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *written = 0;
                let speech = match read_audio(audio) {
                    Ok(s) => s,
                    Err(code) => return code,
                };
                let needed = 44 + 2 * speech.samples.len();
                *written = needed;
                if out.is_null() {
                    return KjarniErrorCode::Ok;
                }
                if out_len < needed {
                    set_last_error(format!(
                        "The WAV file needs {needed} bytes, and the buffer has {out_len}"
                    ));
                    return KjarniErrorCode::InvalidConfig;
                }
                let wav = speech.to_wav();
                ptr::copy_nonoverlapping(wav.as_ptr(), out, wav.len());
                KjarniErrorCode::Ok
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    /// The tiny random Kokoro kjarni-models tests with: voices `tiny_a` and
    /// `tiny_b`, and no dictionaries, so it speaks phonemes only.
    fn tiny() -> CString {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../kjarni-models/src/models/kokoro/testdata");
        CString::new(dir.to_str().unwrap()).unwrap()
    }

    unsafe fn tiny_speaker(path: &CString) -> *mut KjarniSpeaker {
        unsafe {
            let mut config = kjarni_speaker_config_default();
            config.model_path = path.as_ptr();
            config.voice = c"tiny_a".as_ptr();
            config.fallback = 0;
            config.quiet = 1;
            let mut s = ptr::null_mut();
            assert_eq!(kjarni_speaker_new(&config, &mut s), KjarniErrorCode::Ok);
            s
        }
    }

    unsafe fn samples(audio: &KjarniAudio) -> Vec<f32> {
        unsafe { std::slice::from_raw_parts(audio.samples, audio.len).to_vec() }
    }

    unsafe fn speak_phonemes(
        s: *const KjarniSpeaker,
        phonemes: &CStr,
        options: *const KjarniSpeakOptions,
    ) -> (KjarniErrorCode, KjarniAudio) {
        let mut out = KjarniAudio::empty();
        let code =
            unsafe { kjarni_speaker_speak_phonemes(s, phonemes.as_ptr(), options, &mut out) };
        (code, out)
    }

    #[test]
    fn phonemes_are_spoken_the_same_each_time() {
        let path = tiny();
        unsafe {
            let s = tiny_speaker(&path);
            assert_eq!(kjarni_speaker_sample_rate(s), 24_000);

            let (code, first) = speak_phonemes(s, c"həlˈO wˈɜɹld.", ptr::null());
            assert_eq!(code, KjarniErrorCode::Ok);
            assert_eq!(first.sample_rate, 24_000);
            assert!(first.len > 0);
            let (_, again) = speak_phonemes(s, c"həlˈO wˈɜɹld.", ptr::null());
            assert_eq!(samples(&first), samples(&again));

            let mut fast = kjarni_speak_options_default();
            fast.speed = 2.0;
            let (code, quick) = speak_phonemes(s, c"həlˈO wˈɜɹld.", &fast);
            assert_eq!(code, KjarniErrorCode::Ok);
            assert!(quick.len < first.len);

            let mut other = kjarni_speak_options_default();
            other.voice = c"tiny_b".as_ptr();
            let (_, b) = speak_phonemes(s, c"həlˈO wˈɜɹld.", &other);
            assert_ne!(samples(&b), samples(&first));

            let mut size = 0;
            assert_eq!(
                kjarni_audio_to_wav(&first, ptr::null_mut(), 0, &mut size),
                KjarniErrorCode::Ok
            );
            assert_eq!(size, 44 + 2 * first.len);
            let mut wav = vec![0u8; size];
            assert_eq!(
                kjarni_audio_to_wav(&first, wav.as_mut_ptr(), wav.len() - 1, &mut size),
                KjarniErrorCode::InvalidConfig
            );
            assert_eq!(
                kjarni_audio_to_wav(&first, wav.as_mut_ptr(), wav.len(), &mut size),
                KjarniErrorCode::Ok
            );
            assert_eq!(&wav[..4], b"RIFF");

            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("hello.wav");
            let c_file = CString::new(file.to_str().unwrap()).unwrap();
            assert_eq!(
                kjarni_audio_write_wav(&first, c_file.as_ptr()),
                KjarniErrorCode::Ok
            );
            assert_eq!(std::fs::read(&file).unwrap(), wav);

            for audio in [first, again, quick, b] {
                kjarni_audio_free(audio);
            }

            let mut voices = KjarniStringArray {
                strings: ptr::null_mut(),
                len: 0,
            };
            assert_eq!(kjarni_speaker_voices(s, &mut voices), KjarniErrorCode::Ok);
            let names: Vec<&str> = (0..voices.len)
                .map(|i| CStr::from_ptr(*voices.strings.add(i)).to_str().unwrap())
                .collect();
            assert_eq!(names, ["tiny_a", "tiny_b"]);
            crate::kjarni_string_array_free(voices);
            kjarni_speaker_free(s);
        }
    }

    #[test]
    fn bad_voices_speeds_and_input_are_invalid_config() {
        let path = tiny();
        unsafe {
            let s = tiny_speaker(&path);
            let mut nobody = kjarni_speak_options_default();
            nobody.voice = c"af_nobody".as_ptr();
            let (code, out) = speak_phonemes(s, c"ɐ", &nobody);
            assert_eq!(code, KjarniErrorCode::InvalidConfig);
            assert!(out.samples.is_null() && out.len == 0);

            let mut nan = kjarni_speak_options_default();
            nan.speed = f32::NAN;
            assert_eq!(
                speak_phonemes(s, c"ɐ", &nan).0,
                KjarniErrorCode::InvalidConfig
            );
            assert_eq!(
                speak_phonemes(s, c"  ", ptr::null()).0,
                KjarniErrorCode::InvalidConfig
            );

            // tiny_a speaks no language Kjarni reads text in.
            let mut out = KjarniAudio::empty();
            assert_eq!(
                kjarni_speaker_speak(s, c"Hello.".as_ptr(), ptr::null(), &mut out),
                KjarniErrorCode::InvalidConfig
            );
            let mut phonemes = ptr::null_mut();
            assert_eq!(
                kjarni_speaker_phonemes(s, c"Hello.".as_ptr(), ptr::null(), &mut phonemes),
                KjarniErrorCode::InvalidConfig
            );
            assert!(phonemes.is_null());
            extern "C" fn never(_: *const f32, _: usize, _: u32, _: *mut c_void) -> bool {
                panic!("no piece is made")
            }
            assert_eq!(
                kjarni_speaker_stream(
                    s,
                    c"Hello.".as_ptr(),
                    ptr::null(),
                    Some(never),
                    ptr::null_mut(),
                    ptr::null()
                ),
                KjarniErrorCode::InvalidConfig
            );
            kjarni_speaker_free(s);

            let mut config = kjarni_speaker_config_default();
            config.model_path = path.as_ptr();
            config.voice = c"af_nobody".as_ptr();
            config.fallback = 0;
            config.quiet = 1;
            let mut none = ptr::null_mut();
            assert_eq!(
                kjarni_speaker_new(&config, &mut none),
                KjarniErrorCode::InvalidConfig
            );
            assert!(none.is_null());
        }
    }

    #[test]
    fn models_that_do_not_speak_are_refused() {
        unsafe {
            let mut config = kjarni_speaker_config_default();
            config.model_name = c"minilm-l6-v2".as_ptr();
            config.quiet = 1;
            let mut s = ptr::null_mut();
            assert_eq!(
                kjarni_speaker_new(&config, &mut s),
                KjarniErrorCode::InvalidConfig
            );
            config.model_name = c"kokoro-83m".as_ptr();
            assert_eq!(
                kjarni_speaker_new(&config, &mut s),
                KjarniErrorCode::ModelNotFound
            );
            assert!(s.is_null());
        }
    }

    #[test]
    fn null_arguments_are_errors_not_crashes() {
        unsafe {
            assert_eq!(
                kjarni_speaker_new(ptr::null(), ptr::null_mut()),
                KjarniErrorCode::NullPointer
            );
            let mut out = KjarniAudio::empty();
            assert_eq!(
                kjarni_speaker_speak(ptr::null(), ptr::null(), ptr::null(), &mut out),
                KjarniErrorCode::NullPointer
            );
            assert_eq!(
                kjarni_speaker_speak_phonemes(ptr::null(), ptr::null(), ptr::null(), &mut out),
                KjarniErrorCode::NullPointer
            );
            assert_eq!(
                kjarni_speaker_stream(
                    ptr::null(),
                    ptr::null(),
                    ptr::null(),
                    None,
                    ptr::null_mut(),
                    ptr::null()
                ),
                KjarniErrorCode::NullPointer
            );
            let mut text = ptr::null_mut();
            assert_eq!(
                kjarni_speaker_phonemes(ptr::null(), ptr::null(), ptr::null(), &mut text),
                KjarniErrorCode::NullPointer
            );
            assert_eq!(
                kjarni_speaker_voices(ptr::null(), ptr::null_mut()),
                KjarniErrorCode::NullPointer
            );
            assert_eq!(kjarni_speaker_sample_rate(ptr::null()), 0);
            let mut size = 0;
            assert_eq!(
                kjarni_audio_to_wav(ptr::null(), ptr::null_mut(), 0, &mut size),
                KjarniErrorCode::NullPointer
            );
            assert_eq!(
                kjarni_audio_write_wav(&out, ptr::null()),
                KjarniErrorCode::NullPointer
            );
            kjarni_speaker_free(ptr::null_mut());
            kjarni_audio_free(KjarniAudio::empty());
        }
    }

    /// The sizes the C#, Go and Python bindings mirror by hand.
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn struct_sizes_match_the_bindings() {
        use std::mem::size_of;
        assert_eq!(size_of::<KjarniSpeakerConfig>(), 64);
        assert_eq!(size_of::<KjarniSpeakOptions>(), 16);
        assert_eq!(size_of::<KjarniAudio>(), 24);
    }

    mod kokoro_82m {
        use super::*;

        fn available() -> bool {
            kjarni::registry::is_model_downloaded(DEFAULT_MODEL).unwrap_or(false)
        }

        unsafe fn load() -> *mut KjarniSpeaker {
            unsafe {
                let mut config = kjarni_speaker_config_default();
                config.fallback = 0;
                config.quiet = 1;
                let mut s = ptr::null_mut();
                assert_eq!(kjarni_speaker_new(&config, &mut s), KjarniErrorCode::Ok);
                s
            }
        }

        #[test]
        fn speaks_english_text() {
            if !available() {
                eprintln!("skipping: kokoro-82m is not downloaded");
                return;
            }
            unsafe {
                let s = load();
                let mut phonemes = ptr::null_mut();
                assert_eq!(
                    kjarni_speaker_phonemes(
                        s,
                        c"Hello world.".as_ptr(),
                        ptr::null(),
                        &mut phonemes
                    ),
                    KjarniErrorCode::Ok
                );
                assert_eq!(CStr::from_ptr(phonemes).to_str().unwrap(), "həlˈO wˈɜɹld.");
                crate::kjarni_string_free(phonemes);

                let mut out = KjarniAudio::empty();
                assert_eq!(
                    kjarni_speaker_speak(s, c"Hello world.".as_ptr(), ptr::null(), &mut out),
                    KjarniErrorCode::Ok
                );
                let seconds = out.len as f32 / out.sample_rate as f32;
                assert!((1.0..3.0).contains(&seconds), "{seconds}");
                kjarni_audio_free(out);

                let mut voices = KjarniStringArray {
                    strings: ptr::null_mut(),
                    len: 0,
                };
                assert_eq!(kjarni_speaker_voices(s, &mut voices), KjarniErrorCode::Ok);
                let names: Vec<&str> = (0..voices.len)
                    .map(|i| CStr::from_ptr(*voices.strings.add(i)).to_str().unwrap())
                    .collect();
                assert_eq!(names.len(), 54);
                assert!(names.contains(&"af_heart") && names.contains(&"bm_george"));
                crate::kjarni_string_array_free(voices);
                kjarni_speaker_free(s);
            }
        }

        #[test]
        fn a_stream_gives_pieces_until_told_to_stop() {
            if !available() {
                eprintln!("skipping: kokoro-82m is not downloaded");
                return;
            }
            extern "C" fn count(
                _samples: *const f32,
                len: usize,
                sample_rate: u32,
                user_data: *mut c_void,
            ) -> bool {
                let seen = unsafe { &mut *(user_data as *mut Vec<(usize, u32)>) };
                seen.push((len, sample_rate));
                seen.len() < 2
            }
            unsafe {
                let s = load();
                let text = CString::new("The quick brown fox jumps over the lazy dog. ".repeat(20))
                    .unwrap();
                let mut seen: Vec<(usize, u32)> = Vec::new();
                let code = kjarni_speaker_stream(
                    s,
                    text.as_ptr(),
                    ptr::null(),
                    Some(count),
                    &mut seen as *mut _ as *mut c_void,
                    ptr::null(),
                );
                assert_eq!(code, KjarniErrorCode::Ok);
                assert_eq!(seen.len(), 2);
                assert!(seen.iter().all(|&(len, rate)| len > 0 && rate == 24_000));

                let token = crate::callback::kjarni_cancel_token_new();
                crate::callback::kjarni_cancel_token_cancel(token);
                let code = kjarni_speaker_stream(
                    s,
                    text.as_ptr(),
                    ptr::null(),
                    Some(count),
                    ptr::null_mut(),
                    token,
                );
                assert_eq!(code, KjarniErrorCode::Cancelled);
                crate::callback::kjarni_cancel_token_free(token);
                kjarni_speaker_free(s);
            }
        }
    }

    #[test]
    fn pronunciations_are_checked() {
        unsafe {
            let path = tiny();
            let s = tiny_speaker(&path);
            assert_eq!(
                kjarni_speaker_pronounce(s, c"Kjarni".as_ptr(), c"/kjˈɑɹni/".as_ptr()),
                KjarniErrorCode::Ok
            );
            assert_eq!(
                kjarni_speaker_pronounce(s, c"Kjarni".as_ptr(), c"/kjˈɑɹnʏ/".as_ptr()),
                KjarniErrorCode::InvalidConfig
            );
            let msg = CStr::from_ptr(crate::error::kjarni_last_error_message());
            assert!(msg.to_str().unwrap().contains("'ʏ'"), "{msg:?}");
            assert_eq!(
                kjarni_speaker_pronounce(s, ptr::null(), c"win".as_ptr()),
                KjarniErrorCode::NullPointer
            );
            assert_eq!(
                kjarni_speaker_pronounce(ptr::null_mut(), c"a".as_ptr(), c"b".as_ptr()),
                KjarniErrorCode::NullPointer
            );

            let dir =
                std::env::temp_dir().join(format!("kjarni-ffi-lexicon-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let file = dir.join("names.txt");
            std::fs::write(&file, "Kjarni /kjˈɑɹni/\nNguyen win\n").unwrap();
            let c = CString::new(file.to_str().unwrap()).unwrap();
            assert_eq!(
                kjarni_speaker_load_lexicon(s, c.as_ptr()),
                KjarniErrorCode::Ok
            );
            std::fs::write(&file, "Kjarni\n").unwrap();
            assert_eq!(
                kjarni_speaker_load_lexicon(s, c.as_ptr()),
                KjarniErrorCode::InvalidConfig
            );
            std::fs::remove_file(&file).unwrap();
            std::fs::remove_dir(&dir).unwrap();
            assert_eq!(
                kjarni_speaker_load_lexicon(s, c.as_ptr()),
                KjarniErrorCode::InvalidConfig
            );
            assert_eq!(
                kjarni_speaker_load_lexicon(s, ptr::null()),
                KjarniErrorCode::NullPointer
            );
            // Phonemes are still spoken after all of it.
            let mut audio = KjarniAudio::empty();
            let opts = kjarni_speak_options_default();
            assert_eq!(
                kjarni_speaker_speak_phonemes(s, c"həlˈO.".as_ptr(), &opts, &mut audio),
                KjarniErrorCode::Ok
            );
            assert!(audio.len > 0);
            kjarni_audio_free(audio);
            kjarni_speaker_free(s);
        }
    }
}
