//! Live speech to text over the C ABI: audio pushed as it is recorded, words
//! back as they are heard.
//!
//! The host records the microphone itself and pushes mono samples at the rate
//! it records at; the session resamples them. Any speech model works: Kyutai
//! hears as the audio comes, and Whisper and Qwen3-ASR hear the speech since
//! the last pause again as it grows.

use std::ffi::{CString, c_char};
use std::ptr;

use kjarni::transcriber::{LiveTranscription, LiveWord};

use crate::KjarniErrorCode;
use crate::error::set_last_error;
use crate::transcriber::{KjarniTranscriber, error_code};

/// Opaque handle to a live transcription. Free with [`kjarni_live_free`].
pub struct KjarniLiveTranscription {
    /// `None` once finished.
    inner: Option<LiveTranscription>,
}

/// A word heard. `text` is owned by the enclosing [`KjarniLiveWords`].
#[repr(C)]
pub struct KjarniLiveWord {
    /// When it was spoken, in seconds from the start of the session.
    pub start: f32,
    /// Whether the word is settled. The words that are not come last in a
    /// push and may still change: the next push's replace them.
    pub is_final: bool,
    /// Who said it, with `speakers` on: numbered from 0 in the order the
    /// session's words first name them. -1 without `speakers`, when no one
    /// was heard, and on a word not final that the diarizer has not heard to
    /// its end yet. A final word's speaker does not change. It sits in what
    /// was padding, so the struct's size and other fields are as in 0.9.2.
    pub speaker: i8,
    pub text: *mut c_char,
}

/// The words a push or finish completed, possibly none. Free with
/// [`kjarni_live_words_free`].
#[repr(C)]
pub struct KjarniLiveWords {
    pub words: *mut KjarniLiveWord,
    pub len: usize,
}

impl KjarniLiveWords {
    fn empty() -> Self {
        Self {
            words: ptr::null_mut(),
            len: 0,
        }
    }

    fn from_words(words: Vec<LiveWord>) -> Self {
        if words.is_empty() {
            return Self::empty();
        }
        let words: Box<[KjarniLiveWord]> = words
            .into_iter()
            .map(|w| KjarniLiveWord {
                start: w.start,
                is_final: w.is_final,
                speaker: w.speaker.map_or(-1, |s| i8::try_from(s).unwrap_or(i8::MAX)),
                // Interior NULs are dropped rather than ending the string early.
                text: CString::new(w.text.replace('\0', ""))
                    .expect("NULs removed")
                    .into_raw(),
            })
            .collect();
        let len = words.len();
        Self {
            words: Box::into_raw(words) as *mut KjarniLiveWord,
            len,
        }
    }
}

/// Free the words from a push or finish, and every string in them.
///
/// # Safety
///
/// - `words` must be a value written by `kjarni_live_push` or
///   `kjarni_live_finish`, passed here exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_live_words_free(words: KjarniLiveWords) {
    crate::panic::guard("kjarni_live_words_free", (), || unsafe {
        if words.words.is_null() {
            return;
        }
        let words = Box::from_raw(ptr::slice_from_raw_parts_mut(words.words, words.len));
        for word in words.iter() {
            if !word.text.is_null() {
                let _ = CString::from_raw(word.text);
            }
        }
    })
}

/// Start a live transcription: mono samples at `sample_rate`, pushed as they
/// are recorded. Kyutai's words are final as they come; Whisper's and
/// Qwen3-ASR's come tentative first, and final a second or more later. With
/// the transcriber's `speakers` on, each word gets a speaker, and a word stays
/// not final until the diarizer has heard to its end, about a second.
///
/// The session keeps the model loaded, so the transcriber may be freed first.
/// Each session is a stream of its own: sessions and other transcriptions on
/// the same transcriber run side by side. On the GPU a Kyutai model has room
/// for a set number of streams (one by default); starting a session when all
/// are in use is an error.
///
/// # Safety
///
/// - `transcriber` must be a live handle.
/// - `out` must be a valid, writable pointer. It receives a handle on success
///   and null on failure.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_transcriber_live(
    transcriber: *const KjarniTranscriber,
    sample_rate: u32,
    out: *mut *mut KjarniLiveTranscription,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_transcriber_live",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if transcriber.is_null() || out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *out = ptr::null_mut();
                match (*transcriber).inner.live(sample_rate) {
                    Ok(live) => {
                        *out =
                            Box::into_raw(Box::new(KjarniLiveTranscription { inner: Some(live) }));
                        KjarniErrorCode::Ok
                    }
                    Err(e) => {
                        set_last_error(e.to_string());
                        error_code(&e)
                    }
                }
            }
        },
    )
}

/// Push mono samples in -1..1 at the session's sample rate, any number at a
/// time, and get the words they complete.
///
/// # Safety
///
/// - `live` must be a live handle.
/// - `samples` must point to `len` readable floats (it may be null when `len`
///   is 0).
/// - `out` must be a valid, writable pointer. It is written on success and on
///   failure; free it with `kjarni_live_words_free` either way.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_live_push(
    live: *mut KjarniLiveTranscription,
    samples: *const f32,
    len: usize,
    out: *mut KjarniLiveWords,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_live_push",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if live.is_null() || out.is_null() || (samples.is_null() && len > 0) {
                    return KjarniErrorCode::NullPointer;
                }
                *out = KjarniLiveWords::empty();
                let Some(session) = (*live).inner.as_mut() else {
                    return finished();
                };
                let samples: &[f32] = if len == 0 {
                    &[]
                } else {
                    std::slice::from_raw_parts(samples, len)
                };
                words_or_error(session.push(samples), out)
            }
        },
    )
}

/// End the session and get the words still to come after the last of the
/// audio. The handle stays valid until freed; pushing to it again is an error.
///
/// # Safety
///
/// - `live` must be a live handle.
/// - `out` must be a valid, writable pointer. It is written on success and on
///   failure; free it with `kjarni_live_words_free` either way.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_live_finish(
    live: *mut KjarniLiveTranscription,
    out: *mut KjarniLiveWords,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_live_finish",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if live.is_null() || out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *out = KjarniLiveWords::empty();
                let Some(session) = (*live).inner.take() else {
                    return finished();
                };
                words_or_error(session.finish(), out)
            }
        },
    )
}

/// Free a live transcription, finished or not.
///
/// # Safety
///
/// - `live` must be null, or a handle from `kjarni_transcriber_live` not
///   already freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_live_free(live: *mut KjarniLiveTranscription) {
    crate::panic::guard("kjarni_live_free", (), || unsafe {
        if !live.is_null() {
            let _ = Box::from_raw(live);
        }
    })
}

fn finished() -> KjarniErrorCode {
    set_last_error("this live transcription has finished; start a new one".to_string());
    KjarniErrorCode::InvalidConfig
}

/// # Safety
///
/// `out` must be valid and writable.
unsafe fn words_or_error(
    result: kjarni::transcriber::TranscriberResult<Vec<LiveWord>>,
    out: *mut KjarniLiveWords,
) -> KjarniErrorCode {
    match result {
        Ok(words) => {
            unsafe { *out = KjarniLiveWords::from_words(words) };
            KjarniErrorCode::Ok
        }
        Err(e) => {
            set_last_error(e.to_string());
            error_code(&e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_arguments_are_errors_not_crashes() {
        unsafe {
            let mut handle = ptr::dangling_mut::<KjarniLiveTranscription>();
            assert_eq!(
                kjarni_transcriber_live(ptr::null(), 24_000, &mut handle),
                KjarniErrorCode::NullPointer
            );
            let mut words = KjarniLiveWords::empty();
            assert_eq!(
                kjarni_live_push(ptr::null_mut(), ptr::null(), 0, &mut words),
                KjarniErrorCode::NullPointer
            );
            assert_eq!(
                kjarni_live_finish(ptr::null_mut(), &mut words),
                KjarniErrorCode::NullPointer
            );
            kjarni_live_free(ptr::null_mut());
            kjarni_live_words_free(KjarniLiveWords::empty());
        }
    }

    /// `is_final` sits in the padding after `start`: a word is as big as it
    /// was without it, and `text` is where it was, so a binding that does not
    /// read the flag still reads the rest.
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn the_final_flag_and_speaker_leave_the_word_layout_as_it_was() {
        assert_eq!(std::mem::size_of::<KjarniLiveWord>(), 16);
        assert_eq!(std::mem::offset_of!(KjarniLiveWord, start), 0);
        assert_eq!(std::mem::offset_of!(KjarniLiveWord, is_final), 4);
        assert_eq!(std::mem::offset_of!(KjarniLiveWord, speaker), 5);
        assert_eq!(std::mem::offset_of!(KjarniLiveWord, text), 8);
    }

    /// Words cross as C strings with their times and speakers, and free
    /// cleanly.
    #[test]
    fn words_cross_with_their_times() {
        let words = KjarniLiveWords::from_words(vec![
            LiveWord {
                text: "Bonjour,".into(),
                start: 0.5,
                is_final: true,
                speaker: Some(1),
            },
            LiveWord {
                text: "crê\0pes.".into(),
                start: 1.25,
                is_final: false,
                speaker: None,
            },
        ]);
        unsafe {
            assert_eq!(words.len, 2);
            let got = std::slice::from_raw_parts(words.words, words.len);
            assert_eq!(got[0].start, 0.5);
            assert!(got[0].is_final);
            assert!(!got[1].is_final);
            assert_eq!((got[0].speaker, got[1].speaker), (1, -1));
            assert_eq!(
                std::ffi::CStr::from_ptr(got[0].text).to_str(),
                Ok("Bonjour,")
            );
            assert_eq!(
                std::ffi::CStr::from_ptr(got[1].text).to_str(),
                Ok("crêpes.")
            );
            kjarni_live_words_free(words);
        }
        assert!(KjarniLiveWords::from_words(Vec::new()).words.is_null());
    }

    /// With Kyutai's model: the Kennedy clip pushed in pieces through the C
    /// ABI gives the reference transcript; a finished session refuses pushes.
    #[test]
    #[ignore = "downloads kyutai-stt-1b-en-fr (2.4 GB)"]
    fn a_live_session_transcribes_pushed_audio() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../kjarni/tests/fixtures/speech.wav");
        let config = kjarni_transformers::audio::AudioLoaderConfig {
            target_sample_rate: 48_000,
            normalize: false,
            ..Default::default()
        };
        let audio = kjarni_transformers::audio::load_audio(&fixture, &config)
            .unwrap()
            .samples;
        let model = CString::new("kyutai-stt-1b-en-fr").unwrap();
        unsafe {
            let mut config = crate::kjarni_transcriber_config_default();
            config.model_name = model.as_ptr();
            config.quiet = 1;
            let mut transcriber = ptr::null_mut();
            assert_eq!(
                crate::kjarni_transcriber_new(&config, &mut transcriber),
                KjarniErrorCode::Ok
            );
            let mut live = ptr::null_mut();
            assert_eq!(
                kjarni_transcriber_live(transcriber, 48_000, &mut live),
                KjarniErrorCode::Ok
            );
            // The session keeps the model.
            crate::kjarni_transcriber_free(transcriber);

            let mut text = Vec::new();
            let mut collect = |words: KjarniLiveWords| {
                if words.len > 0 {
                    for w in std::slice::from_raw_parts(words.words, words.len) {
                        text.push(
                            std::ffi::CStr::from_ptr(w.text)
                                .to_str()
                                .unwrap()
                                .to_owned(),
                        );
                    }
                }
                kjarni_live_words_free(words);
            };
            for piece in audio.chunks(960) {
                let mut words = KjarniLiveWords::empty();
                assert_eq!(
                    kjarni_live_push(live, piece.as_ptr(), piece.len(), &mut words),
                    KjarniErrorCode::Ok
                );
                collect(words);
            }
            let mut words = KjarniLiveWords::empty();
            assert_eq!(kjarni_live_finish(live, &mut words), KjarniErrorCode::Ok);
            collect(words);
            assert_eq!(
                text.join(" "),
                "And so, my fellow Americans, ask not what your country can do for you. \
                 Ask what you can do for your country."
            );

            let mut words = KjarniLiveWords::empty();
            assert_eq!(
                kjarni_live_push(live, audio.as_ptr(), 10, &mut words),
                KjarniErrorCode::InvalidConfig
            );
            kjarni_live_free(live);
        }
    }
}
