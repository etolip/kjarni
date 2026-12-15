//! Pronunciation over the C ABI.

use crate::error::set_last_error;
use crate::{
    KjarniDevice, KjarniErrorCode, KjarniStringArray, get_runtime, opt_str, owned_c_string,
    seq2seq_error_code,
};
use kjarni::pronouncer::{DEFAULT_MODEL, Pronouncer, PronouncerError};
use std::ffi::{CStr, c_char};
use std::ptr;

/// Configuration for a Pronouncer.
#[repr(C)]
pub struct KjarniPronouncerConfig {
    pub device: KjarniDevice,
    pub cache_dir: *const c_char,
    /// Model name. Null for "byt5-g2p"; "byt5-g2p-tiny" is its 29 MB version.
    pub model_name: *const c_char,
    /// Folder holding a ByT5 grapheme-to-phoneme model in the Hugging Face layout,
    /// used instead of `model_name`. Null uses the registry.
    pub model_path: *const c_char,
    /// Non-zero suppresses progress output.
    pub quiet: i32,
}

/// Get default pronouncer configuration.
#[unsafe(no_mangle)]
pub extern "C" fn kjarni_pronouncer_config_default() -> KjarniPronouncerConfig {
    KjarniPronouncerConfig {
        device: KjarniDevice::Cpu,
        cache_dir: ptr::null(),
        model_name: ptr::null(),
        model_path: ptr::null(),
        quiet: 0,
    }
}

/// Opaque handle to a Pronouncer.
pub struct KjarniPronouncer {
    inner: Pronouncer,
}

fn error_code(e: &PronouncerError) -> KjarniErrorCode {
    match e {
        PronouncerError::UnknownModel(_) => KjarniErrorCode::ModelNotFound,
        PronouncerError::IncompatibleModel { .. }
        | PronouncerError::InvalidLanguage(_)
        | PronouncerError::EmptyWord => KjarniErrorCode::InvalidConfig,
        PronouncerError::Seq2Seq(e) => seq2seq_error_code(e),
    }
}

/// Create a new Pronouncer. Downloads the model on first use.
///
/// # Safety
///
/// - `config` must be null (defaults) or point to a valid config whose strings
///   are null or nul-terminated.
/// - `out` must be a valid, writable pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_pronouncer_new(
    config: *const KjarniPronouncerConfig,
    out: *mut *mut KjarniPronouncer,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_pronouncer_new",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                let default_config = kjarni_pronouncer_config_default();
                let config = if config.is_null() {
                    &default_config
                } else {
                    &*config
                };
                let (model, cache_dir, model_path) = match (
                    opt_str(config.model_name),
                    opt_str(config.cache_dir),
                    opt_str(config.model_path),
                ) {
                    (Ok(m), Ok(c), Ok(p)) => (m, c, p),
                    _ => return KjarniErrorCode::InvalidUtf8,
                };
                // A folder's config says what the model is.
                let model = model.unwrap_or(if model_path.is_some() {
                    ""
                } else {
                    DEFAULT_MODEL
                });

                let mut builder = Pronouncer::builder(model);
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
                        *out = Box::into_raw(Box::new(KjarniPronouncer { inner }));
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

/// Free a Pronouncer.
///
/// # Safety
///
/// - `pronouncer` must be null, or a handle from `kjarni_pronouncer_new` not
///   already freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_pronouncer_free(pronouncer: *mut KjarniPronouncer) {
    crate::panic::guard("kjarni_pronouncer_free", (), || unsafe {
        if !pronouncer.is_null() {
            let _ = Box::from_raw(pronouncer);
        }
    })
}

/// The pronunciation of a word in IPA. `language` is a CharsiuG2P language code
/// such as "eng-us", "eng-uk", "ice" or "ger", with or without angle brackets;
/// an empty language or word fails with `KJARNI_ERROR_INVALID_CONFIG`.
///
/// # Safety
///
/// - `pronouncer` must be a live handle; `word` and `language` nul-terminated
///   strings.
/// - `out` must be a valid, writable pointer. On success it receives a string the
///   caller frees with `kjarni_string_free`; on failure it is set to null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_pronouncer_pronounce(
    pronouncer: *const KjarniPronouncer,
    word: *const c_char,
    language: *const c_char,
    out: *mut *mut c_char,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_pronouncer_pronounce",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if pronouncer.is_null() || word.is_null() || language.is_null() || out.is_null() {
                    return KjarniErrorCode::NullPointer;
                }
                *out = ptr::null_mut();
                let (word, language) = match (
                    CStr::from_ptr(word).to_str(),
                    CStr::from_ptr(language).to_str(),
                ) {
                    (Ok(w), Ok(l)) => (w, l),
                    _ => return KjarniErrorCode::InvalidUtf8,
                };
                match get_runtime().block_on((*pronouncer).inner.pronounce(word, language)) {
                    Ok(ipa) => {
                        *out = owned_c_string(&ipa);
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

/// The pronunciation of each word in IPA, in order, all in one language. Each is
/// the same as `kjarni_pronouncer_pronounce` gives for that word.
///
/// # Safety
///
/// - `pronouncer` must be a live handle; `language` a nul-terminated string.
/// - `words` must point to `num_words` valid, nul-terminated C strings, or be null
///   when `num_words` is 0.
/// - `out` must be a valid, writable pointer. On `KJARNI_OK` it receives an array the
///   caller frees with `kjarni_string_array_free`; on failure it is set empty.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kjarni_pronouncer_pronounce_batch(
    pronouncer: *const KjarniPronouncer,
    words: *const *const c_char,
    num_words: usize,
    language: *const c_char,
    out: *mut KjarniStringArray,
) -> KjarniErrorCode {
    crate::panic::guard(
        "kjarni_pronouncer_pronounce_batch",
        KjarniErrorCode::Panic,
        || -> KjarniErrorCode {
            unsafe {
                if pronouncer.is_null()
                    || language.is_null()
                    || out.is_null()
                    || (words.is_null() && num_words > 0)
                {
                    return KjarniErrorCode::NullPointer;
                }
                *out = KjarniStringArray {
                    strings: ptr::null_mut(),
                    len: 0,
                };
                let Ok(language) = CStr::from_ptr(language).to_str() else {
                    return KjarniErrorCode::InvalidUtf8;
                };
                if num_words == 0 {
                    return KjarniErrorCode::Ok;
                }

                let mut strs = Vec::with_capacity(num_words);
                for &p in std::slice::from_raw_parts(words, num_words) {
                    if p.is_null() {
                        return KjarniErrorCode::NullPointer;
                    }
                    match CStr::from_ptr(p).to_str() {
                        Ok(s) => strs.push(s),
                        Err(_) => return KjarniErrorCode::InvalidUtf8,
                    }
                }

                let inner = &(*pronouncer).inner;
                match get_runtime().block_on(inner.pronounce_batch(&strs, language)) {
                    Ok(all) => {
                        let strings: Box<[*mut c_char]> =
                            all.iter().map(|s| owned_c_string(s)).collect();
                        let len = strings.len();
                        *out = KjarniStringArray {
                            strings: Box::into_raw(strings) as *mut *mut c_char,
                            len,
                        };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder whose config.json says it holds a `model_type` model.
    fn folder_of(model_type: &str) -> (tempfile::TempDir, std::ffi::CString) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.json"),
            format!(r#"{{"model_type": "{model_type}"}}"#),
        )
        .unwrap();
        let path = std::ffi::CString::new(dir.path().to_str().unwrap()).unwrap();
        (dir, path)
    }

    /// Strings out of an array from `kjarni_pronouncer_pronounce_batch`, which is
    /// then freed.
    unsafe fn take_strings(arr: KjarniStringArray) -> Vec<String> {
        unsafe {
            let out = (0..arr.len)
                .map(|i| {
                    CStr::from_ptr(*arr.strings.add(i))
                        .to_str()
                        .unwrap()
                        .to_string()
                })
                .collect();
            crate::kjarni_string_array_free(arr);
            out
        }
    }

    #[test]
    fn a_folder_without_the_byt5_tokenizer_is_invalid_config() {
        let (_dir, path) = folder_of("t5");
        unsafe {
            let mut config = kjarni_pronouncer_config_default();
            config.model_path = path.as_ptr();
            config.quiet = 1;
            let mut p = ptr::null_mut();
            assert_eq!(
                kjarni_pronouncer_new(&config, &mut p),
                KjarniErrorCode::InvalidConfig
            );
            assert!(p.is_null());
        }
    }

    #[test]
    fn another_registry_model_is_invalid_config() {
        unsafe {
            let mut config = kjarni_pronouncer_config_default();
            config.model_name = c"flan-t5-base".as_ptr();
            config.quiet = 1;
            let mut p = ptr::null_mut();
            assert_eq!(
                kjarni_pronouncer_new(&config, &mut p),
                KjarniErrorCode::InvalidConfig
            );
            assert!(p.is_null());
        }
    }

    #[test]
    fn an_unknown_model_is_reported_as_such() {
        unsafe {
            let mut config = kjarni_pronouncer_config_default();
            config.model_name = c"no-such-model".as_ptr();
            config.quiet = 1;
            let mut p = ptr::null_mut();
            assert_eq!(
                kjarni_pronouncer_new(&config, &mut p),
                KjarniErrorCode::ModelNotFound
            );
            assert!(p.is_null());
        }
    }

    #[test]
    fn null_arguments_are_errors_not_crashes() {
        unsafe {
            assert_eq!(
                kjarni_pronouncer_new(ptr::null(), ptr::null_mut()),
                KjarniErrorCode::NullPointer
            );
            let mut out = ptr::null_mut();
            assert_eq!(
                kjarni_pronouncer_pronounce(ptr::null(), ptr::null(), ptr::null(), &mut out),
                KjarniErrorCode::NullPointer
            );
            let mut arr = KjarniStringArray {
                strings: ptr::null_mut(),
                len: 0,
            };
            assert_eq!(
                kjarni_pronouncer_pronounce_batch(
                    ptr::null(),
                    ptr::null(),
                    0,
                    ptr::null(),
                    &mut arr
                ),
                KjarniErrorCode::NullPointer
            );
            kjarni_pronouncer_free(ptr::null_mut());
        }
    }

    #[test]
    fn pronounces_when_the_model_is_present() {
        if !kjarni::registry::is_model_downloaded("byt5-g2p").unwrap_or(false) {
            eprintln!("skipping: byt5-g2p is not downloaded");
            return;
        }
        unsafe {
            let mut config = kjarni_pronouncer_config_default();
            config.quiet = 1;
            let mut p = ptr::null_mut();
            assert_eq!(kjarni_pronouncer_new(&config, &mut p), KjarniErrorCode::Ok);

            // transformers 4.57.3, greedy, as in kjarni's pronouncer tests.
            let mut out = ptr::null_mut();
            let code =
                kjarni_pronouncer_pronounce(p, c"barbecued".as_ptr(), c"eng-us".as_ptr(), &mut out);
            assert_eq!(code, KjarniErrorCode::Ok);
            let ipa = CStr::from_ptr(out).to_str().unwrap().to_string();
            crate::kjarni_string_free(out);
            assert_eq!(ipa, "ˈbɑɹbɪkˌjud");

            let code =
                kjarni_pronouncer_pronounce(p, c"barbecued".as_ptr(), c"".as_ptr(), &mut out);
            assert_eq!(code, KjarniErrorCode::InvalidConfig);
            assert!(out.is_null());

            let words = [c"þjóðvegur".as_ptr(), c"Reykjavík".as_ptr()];
            let mut arr = KjarniStringArray {
                strings: ptr::null_mut(),
                len: 0,
            };
            let code = kjarni_pronouncer_pronounce_batch(
                p,
                words.as_ptr(),
                words.len(),
                c"<ice>".as_ptr(),
                &mut arr,
            );
            assert_eq!(code, KjarniErrorCode::Ok);
            assert_eq!(take_strings(arr), ["θjouðvɛːɣʏr", "reiːcaviːk"]);

            let mut empty = KjarniStringArray {
                strings: ptr::null_mut(),
                len: 0,
            };
            let code =
                kjarni_pronouncer_pronounce_batch(p, ptr::null(), 0, c"ice".as_ptr(), &mut empty);
            assert_eq!(code, KjarniErrorCode::Ok);
            assert_eq!(empty.len, 0);
            kjarni_pronouncer_free(p);
        }
    }
}
