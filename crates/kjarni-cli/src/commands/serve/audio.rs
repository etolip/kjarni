//! `/v1/audio/transcriptions` and `/v1/audio/translations` in OpenAI's format:
//! a multipart upload in, the text out as JSON, plain text, SRT or WebVTT.
//! `/v1/audio/speech` is the reverse: text in as JSON, audio out.

use std::io::Write;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Multipart, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use kjarni::speaker::SpeakOptions;
use kjarni::transcriber::{Task, TranscriptionResult};
use serde::Deserialize;
use serde_json::json;

use super::AppState;
use super::error::{ApiError, ApiJson};
use super::models::{compute, resolve};

use kjarni::transcriber::AUDIO_EXTENSIONS as FORMATS;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Format {
    Json,
    Text,
    VerboseJson,
    Srt,
    Vtt,
}

impl Format {
    pub fn parse(name: &str) -> Result<Self, ApiError> {
        Ok(match name {
            "json" => Self::Json,
            "text" => Self::Text,
            "verbose_json" => Self::VerboseJson,
            "srt" => Self::Srt,
            "vtt" => Self::Vtt,
            other => {
                return Err(ApiError::invalid(
                    "response_format",
                    format!(
                        "response_format must be json, text, verbose_json, srt or vtt, not '{other}'"
                    ),
                ));
            }
        })
    }

    fn needs_timestamps(self) -> bool {
        matches!(self, Self::VerboseJson | Self::Srt | Self::Vtt)
    }
}

/// The audio format from the upload's file name, or failing that from the
/// first bytes of the file.
pub fn audio_format(file_name: Option<&str>, bytes: &[u8]) -> Result<&'static str, ApiError> {
    let extension = file_name
        .and_then(|n| n.rsplit_once('.'))
        .map(|(_, ext)| ext.to_ascii_lowercase());
    if let Some(ext) = &extension
        && let Some(known) = FORMATS.iter().find(|f| *f == ext)
    {
        return Ok(known);
    }
    let sniffed = if bytes.starts_with(b"RIFF") {
        Some("wav")
    } else if bytes.starts_with(b"fLaC") {
        Some("flac")
    } else if bytes.starts_with(b"OggS") {
        Some("ogg")
    } else if bytes.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        // EBML: WebM and Matroska, as browsers' MediaRecorder writes them.
        Some("webm")
    } else if bytes.len() > 8 && &bytes[4..8] == b"ftyp" {
        Some("m4a")
    } else if bytes.len() > 1 && bytes[0] == 0xFF && bytes[1] & 0xF6 == 0xF0 {
        // ADTS: an MPEG sync word with layer 0, which MP3 frames never have.
        Some("aac")
    } else if bytes.starts_with(b"ID3")
        || (bytes.len() > 1 && bytes[0] == 0xFF && bytes[1] & 0xE0 == 0xE0)
    {
        Some("mp3")
    } else {
        None
    };
    sniffed.ok_or_else(|| {
        ApiError::invalid(
            "file",
            format!(
                "unsupported audio format{}: send {}",
                extension.map(|e| format!(" '{e}'")).unwrap_or_default(),
                FORMATS.join(", ")
            ),
        )
    })
}

pub fn srt(result: &TranscriptionResult) -> String {
    result.to_srt()
}

pub fn vtt(result: &TranscriptionResult) -> String {
    result.to_vtt()
}

/// A form field that is `true` or `false`.
fn flag(name: &'static str, value: &str) -> Result<bool, ApiError> {
    match value.trim() {
        "true" | "1" => Ok(true),
        "false" | "0" | "" => Ok(false),
        other => Err(ApiError::invalid(
            name,
            format!("{name} must be true or false, not '{other}'"),
        )),
    }
}

/// Whether `timestamp_granularities` asks for words: one granularity per
/// field, as OpenAI's clients send them, or several separated by commas.
fn wants_words(value: &str) -> Result<bool, ApiError> {
    let mut words = false;
    for granularity in value.split(',').map(str::trim) {
        match granularity {
            "word" => words = true,
            "segment" | "" => {}
            other => {
                return Err(ApiError::invalid(
                    "timestamp_granularities",
                    format!("timestamp_granularities takes word and segment, not '{other}'"),
                ));
            }
        }
    }
    Ok(words)
}

/// A form field that is a whole number above zero.
fn count(name: &'static str, value: &str) -> Result<usize, ApiError> {
    value
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| {
            ApiError::invalid(
                name,
                format!("{name} must be a whole number above zero, not '{value}'"),
            )
        })
}

/// The transcript in `format`. `verbose_json` gives each segment's speaker
/// when speakers were asked for, and `words` (with each word's speaker and
/// probability where there is one) when `words` is set.
pub fn render(result: &TranscriptionResult, format: Format, task: Task, words: bool) -> Response {
    let text = |body: String| {
        ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], body).into_response()
    };
    match format {
        Format::Json => Json(json!({ "text": result.text.trim() })).into_response(),
        Format::Text => text(format!("{}\n", result.text.trim())),
        Format::Srt => text(srt(result)),
        Format::Vtt => text(vtt(result)),
        Format::VerboseJson => {
            let segments: Vec<_> = result
                .segments
                .iter()
                .enumerate()
                .map(|(id, s)| {
                    let mut segment =
                        json!({ "id": id, "start": s.start, "end": s.end, "text": s.text });
                    if let Some(speaker) = s.speaker {
                        segment["speaker"] = json!(speaker);
                    }
                    segment
                })
                .collect();
            let mut body = json!({
                "task": task.to_string(),
                "language": result.language,
                "duration": result.duration_secs,
                "text": result.text.trim(),
                "segments": segments,
            });
            if words {
                let words: Vec<_> = result
                    .segments
                    .iter()
                    .flat_map(|s| &s.words)
                    .map(|w| {
                        let mut word = json!({ "word": w.text, "start": w.start, "end": w.end });
                        if let Some(speaker) = w.speaker {
                            word["speaker"] = json!(speaker);
                        }
                        if let Some(p) = w.probability {
                            word["probability"] = json!(p);
                        }
                        word
                    })
                    .collect();
                body["words"] = json!(words);
            }
            Json(body).into_response()
        }
    }
}

pub async fn transcriptions(
    state: State<Arc<AppState>>,
    form: Multipart,
) -> Result<Response, ApiError> {
    run(state, form, Task::Transcribe).await
}

pub async fn translations(
    state: State<Arc<AppState>>,
    form: Multipart,
) -> Result<Response, ApiError> {
    run(state, form, Task::Translate).await
}

async fn run(
    State(app): State<Arc<AppState>>,
    mut form: Multipart,
    task: Task,
) -> Result<Response, ApiError> {
    let bad_form =
        |e: axum::extract::multipart::MultipartError| ApiError::bad_request(e.body_text());
    let mut file: Option<(Option<String>, Vec<u8>)> = None;
    let (mut model, mut language, mut prompt, mut format) = (None, None, None, Format::Json);
    let (mut speakers, mut max_speakers, mut words) = (false, None, false);
    while let Some(field) = form.next_field().await.map_err(bad_form)? {
        match field.name().unwrap_or_default() {
            "file" => {
                let name = field.file_name().map(str::to_string);
                file = Some((name, field.bytes().await.map_err(bad_form)?.to_vec()));
            }
            "model" => model = Some(field.text().await.map_err(bad_form)?),
            "language" => language = Some(field.text().await.map_err(bad_form)?),
            "prompt" => prompt = Some(field.text().await.map_err(bad_form)?),
            "response_format" => {
                format = Format::parse(field.text().await.map_err(bad_form)?.trim())?
            }
            "speakers" => speakers = flag("speakers", &field.text().await.map_err(bad_form)?)?,
            "max_speakers" => {
                max_speakers = Some(count(
                    "max_speakers",
                    &field.text().await.map_err(bad_form)?,
                )?)
            }
            "timestamp_granularities[]" | "timestamp_granularities" => {
                words |= wants_words(&field.text().await.map_err(bad_form)?)?
            }
            // temperature: accepted and not used. Whisper here decodes greedily.
            _ => {}
        }
    }
    let Some((file_name, bytes)) = file else {
        return Err(ApiError::invalid(
            "file",
            "send the audio as a 'file' field",
        ));
    };
    let extension = audio_format(file_name.as_deref(), &bytes)?;

    // A speaker limit asks for speakers, as `kjarni transcribe --max-speakers` does.
    let speakers = speakers || max_speakers.is_some();
    let model = resolve(model.as_deref(), &app.models.defaults.transcribe)?;
    let transcriber = app.models.transcriber(&model).await?;
    let diarizer = match speakers {
        true => Some(app.models.diarizer().await?),
        false => None,
    };
    let aligner = match (words || speakers) && transcriber.needs_aligner() {
        true => Some(app.models.aligner().await?),
        false => None,
    };
    // Translation is always into English; a language names the speech.
    let language = language.as_deref().map(str::trim).filter(|l| !l.is_empty());
    let job = transcriber
        .with_settings(language, task, format.needs_timestamps())
        .map_err(|e| ApiError::invalid("language", e.to_string()))?
        .with_prompt(prompt.as_deref())
        .map_err(|e| ApiError::invalid("prompt", e.to_string()))?
        .with_word_timestamps(words)
        .with_aligner(aligner.as_deref())
        .with_speakers(diarizer.as_deref(), max_speakers)
        .map_err(|e| ApiError::invalid("max_speakers", e.to_string()))?;

    let result = tokio::task::spawn_blocking(move || {
        let mut temp = tempfile::Builder::new()
            .suffix(&format!(".{extension}"))
            .tempfile()
            .map_err(ApiError::internal)?;
        temp.write_all(&bytes).map_err(ApiError::internal)?;
        job.transcribe_file(temp.path())
            .map_err(|e| ApiError::bad_request(format!("could not transcribe the audio: {e}")))
    })
    .await
    .map_err(ApiError::internal)??;

    Ok(render(&result, format, task, words))
}

/// Who speaks when, from the same upload `/v1/audio/transcriptions` takes:
/// `file`, and optionally `max_speakers` and `response_format` (`json`, the
/// default, or `rttm`). JSON numbers speakers from 0, as `verbose_json`
/// transcripts do.
pub async fn diarizations(
    State(app): State<Arc<AppState>>,
    mut form: Multipart,
) -> Result<Response, ApiError> {
    let bad_form =
        |e: axum::extract::multipart::MultipartError| ApiError::bad_request(e.body_text());
    let (mut file, mut max_speakers, mut rttm) = (None, None, false);
    while let Some(field) = form.next_field().await.map_err(bad_form)? {
        match field.name().unwrap_or_default() {
            "file" => {
                let name = field.file_name().map(str::to_string);
                file = Some((name, field.bytes().await.map_err(bad_form)?.to_vec()));
            }
            "max_speakers" => {
                max_speakers = Some(count(
                    "max_speakers",
                    &field.text().await.map_err(bad_form)?,
                )?)
            }
            "response_format" => {
                rttm = match field.text().await.map_err(bad_form)?.trim() {
                    "json" | "" => false,
                    "rttm" => true,
                    other => {
                        return Err(ApiError::invalid(
                            "response_format",
                            format!("response_format must be json or rttm, not '{other}'"),
                        ));
                    }
                }
            }
            // model: there is one speaker model.
            _ => {}
        }
    }
    let Some((file_name, bytes)) = file else {
        return Err(ApiError::invalid(
            "file",
            "send the audio as a 'file' field",
        ));
    };
    let extension = audio_format(file_name.as_deref(), &bytes)?;
    let diarizer = app
        .models
        .diarizer()
        .await?
        .with_max_speakers(max_speakers)
        .map_err(|e| ApiError::invalid("max_speakers", e.to_string()))?;

    let result = tokio::task::spawn_blocking(move || {
        let mut temp = tempfile::Builder::new()
            .suffix(&format!(".{extension}"))
            .tempfile()
            .map_err(ApiError::internal)?;
        temp.write_all(&bytes).map_err(ApiError::internal)?;
        diarizer
            .diarize_file(temp.path())
            .map_err(|e| ApiError::bad_request(format!("could not diarize the audio: {e}")))
    })
    .await
    .map_err(ApiError::internal)??;

    if rttm {
        let id = file_name
            .as_deref()
            .and_then(|n| std::path::Path::new(n).file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("audio");
        return Ok((
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            result.to_rttm(id),
        )
            .into_response());
    }
    let segments: Vec<_> = result
        .turns
        .iter()
        .map(|t| json!({ "start": t.start, "end": t.end, "speaker": t.speaker }))
        .collect();
    Ok(Json(json!({
        "duration": result.duration_secs,
        "speakers": result.speakers,
        "segments": segments,
    }))
    .into_response())
}

/// A `response_format` `/v1/audio/speech` can give. MP3, Opus, AAC and FLAC
/// come with kjarni-ai/kjarni#445.
fn speech_format(name: Option<&str>) -> Result<(&'static str, &'static str), ApiError> {
    match name.unwrap_or("wav") {
        "wav" => Ok(("wav", "audio/wav")),
        "pcm" => Ok(("pcm", "audio/pcm")),
        other => Err(ApiError::invalid(
            "response_format",
            format!(
                "response_format must be wav or pcm for now, not '{other}'; mp3, opus, \
                 aac and flac come with kjarni-ai/kjarni#445"
            ),
        )),
    }
}

#[derive(Debug, Deserialize)]
pub struct SpeechRequest {
    pub model: Option<String>,
    pub input: String,
    pub voice: Option<String>,
    pub speed: Option<f32>,
    pub response_format: Option<String>,
}

pub async fn speech(
    State(app): State<Arc<AppState>>,
    ApiJson(request): ApiJson<SpeechRequest>,
) -> Result<Response, ApiError> {
    if request.input.trim().is_empty() {
        return Err(ApiError::invalid("input", "input must not be empty"));
    }
    let (format, content_type) = speech_format(request.response_format.as_deref())?;
    let model = resolve(request.model.as_deref(), &app.models.defaults.speak)?;
    let speaker = app.models.speaker(&model).await?;
    let options = SpeakOptions {
        voice: request.voice,
        speed: request.speed,
    };
    let speech = compute(async { speaker.speak_with(&request.input, &options) })
        .await
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    let bytes = match format {
        "wav" => speech.to_wav(),
        _ => speech.to_pcm16(),
    };
    Ok(([(header::CONTENT_TYPE, content_type)], bytes).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_is_true_or_false() {
        for (value, want) in [
            ("true", true),
            ("1", true),
            (" true\n", true),
            ("false", false),
            ("0", false),
            ("", false),
        ] {
            assert_eq!(flag("speakers", value).unwrap(), want, "{value:?}");
        }
        for value in ["yes", "True", "2", "on"] {
            assert!(flag("speakers", value).is_err(), "{value:?}");
        }
    }

    #[test]
    fn a_count_is_a_whole_number_above_zero() {
        assert_eq!(count("max_speakers", "1").unwrap(), 1);
        assert_eq!(count("max_speakers", " 8 ").unwrap(), 8);
        for value in ["0", "-1", "two", "1.5", ""] {
            assert!(count("max_speakers", value).is_err(), "{value:?}");
        }
    }

    #[test]
    fn word_granularity_asks_for_words() {
        assert!(wants_words("word").unwrap());
        assert!(wants_words("segment,word").unwrap());
        assert!(wants_words(" word , segment ").unwrap());
        assert!(!wants_words("segment").unwrap());
        assert!(!wants_words("").unwrap());
        assert!(wants_words("words").is_err());
        assert!(wants_words("word,sentence").is_err());
    }

    #[test]
    fn speech_formats_default_to_wav_and_refuse_what_s_not_supported() {
        assert_eq!(speech_format(None).unwrap(), ("wav", "audio/wav"));
        assert_eq!(speech_format(Some("wav")).unwrap(), ("wav", "audio/wav"));
        assert_eq!(speech_format(Some("pcm")).unwrap(), ("pcm", "audio/pcm"));
        let err = speech_format(Some("mp3")).unwrap_err();
        assert_eq!(err.param, Some("response_format"));
        assert!(err.message.contains("#445"), "{}", err.message);
    }

    #[test]
    fn a_refusal_names_the_field() {
        assert_eq!(flag("speakers", "yes").unwrap_err().param, Some("speakers"));
        assert_eq!(
            count("max_speakers", "0").unwrap_err().param,
            Some("max_speakers")
        );
        assert_eq!(
            wants_words("line").unwrap_err().param,
            Some("timestamp_granularities")
        );
    }
}
