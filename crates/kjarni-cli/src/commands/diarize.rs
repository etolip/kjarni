//! Who speaks when in a recording, without a transcript.

use std::path::Path;

use anyhow::{Result, anyhow};
use kjarni::diarizer::{Diarization, Diarizer};
use serde_json::json;

pub async fn run(file: &str, max_speakers: Option<usize>, format: &str, quiet: bool) -> Result<()> {
    check_format(format)?;
    let mut builder = Diarizer::builder();
    if let Some(n) = max_speakers {
        builder = builder.max_speakers(n);
    }
    if quiet {
        builder = builder.quiet();
    }
    let diarizer = builder.build().await?;
    let result = diarizer.diarize_file(file)?;
    print!("{}", format_diarization(&result, file, format)?);
    Ok(())
}

fn check_format(format: &str) -> Result<()> {
    match format {
        "text" | "json" | "rttm" => Ok(()),
        other => Err(anyhow!("Unknown format '{other}'. Use text, json or rttm.")),
    }
}

/// `HH:MM:SS.ss`.
fn clock(seconds: f32) -> String {
    let centis = (seconds.max(0.0) * 100.0).round() as u64;
    let (h, rest) = (centis / 360_000, centis % 360_000);
    let (m, rest) = (rest / 6_000, rest % 6_000);
    format!("{h:02}:{m:02}:{:02}.{:02}", rest / 100, rest % 100)
}

fn format_diarization(d: &Diarization, file: &str, format: &str) -> Result<String> {
    check_format(format)?;
    Ok(match format {
        "json" => {
            let turns: Vec<_> = d
                .turns
                .iter()
                .map(|t| json!({ "start": t.start, "end": t.end, "speaker": t.speaker }))
                .collect();
            let doc = json!({
                "speakers": d.speakers,
                "duration": d.duration_secs,
                "turns": turns,
            });
            format!("{}\n", serde_json::to_string_pretty(&doc)?)
        }
        "rttm" => {
            // The file's name without its folder or extension, as the
            // scoring tools name recordings.
            let id = Path::new(file)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("audio");
            d.to_rttm(id)
        }
        _ => d
            .turns
            .iter()
            .map(|t| {
                format!(
                    "{} - {}  Speaker {}\n",
                    clock(t.start),
                    clock(t.end),
                    t.speaker + 1
                )
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use kjarni::diarizer::SpeakerTurn;

    fn two() -> Diarization {
        Diarization {
            turns: vec![
                SpeakerTurn {
                    start: 1.2,
                    end: 4.85,
                    speaker: 0,
                },
                SpeakerTurn {
                    start: 3725.5,
                    end: 3730.0,
                    speaker: 1,
                },
            ],
            speakers: 2,
            duration_secs: 3731.0,
        }
    }

    #[test]
    fn text_prints_one_turn_a_line() {
        assert_eq!(
            format_diarization(&two(), "meeting.wav", "text").unwrap(),
            "00:00:01.20 - 00:00:04.85  Speaker 1\n01:02:05.50 - 01:02:10.00  Speaker 2\n"
        );
    }

    #[test]
    fn json_numbers_speakers_from_zero_and_rttm_from_one() {
        let json: serde_json::Value =
            serde_json::from_str(&format_diarization(&two(), "a.wav", "json").unwrap()).unwrap();
        assert_eq!(json["speakers"], 2);
        assert_eq!(json["turns"][1]["speaker"], 1);
        assert_eq!(json["turns"][0]["start"].as_f64().unwrap() as f32, 1.2);
        let rttm = format_diarization(&two(), "/recordings/team call.flac", "rttm").unwrap();
        assert!(
            rttm.starts_with("SPEAKER team_call 1 1.200 3.650 <NA> <NA> speaker_1 <NA> <NA>\n"),
            "{rttm}"
        );
    }

    #[test]
    fn an_unknown_format_is_refused() {
        assert!(format_diarization(&two(), "a.wav", "srt").is_err());
    }
}
