//! Text to speech with Kokoro-82M.
//!
//! English text becomes the phonemes Kokoro was trained on, with misaki's
//! dictionaries and byt5-g2p for words they lack, and Kokoro speaks them at
//! 24 kHz in one of its voices: `af_heart` and the other `a…` voices in
//! American English, the `b…` voices in British.
//!
//! # Quick Start
//!
//! ```ignore
//! use kjarni::speaker::{self, Speaker};
//!
//! // One-liner
//! speaker::speak("Hello from Kjarni.").await?.write_wav("hello.wav")?;
//!
//! // Reusable instance
//! let speaker = Speaker::builder("kokoro-82m").voice("bm_george").build().await?;
//! let speech = speaker.speak("The train leaves at 6:45.")?;
//! for piece in speaker.stream("A long text, spoken as it is made.")? {
//!     play(&piece?.samples);
//! }
//! ```

mod builder;
mod model;
mod text;
mod types;

pub use builder::SpeakerBuilder;
pub use model::{Speaker, SpeechStream};
pub use text::MAX_PHONEMES;
pub use types::{SpeakOptions, SpeakerError, SpeakerResult, Speech};

/// The model a Speaker loads when none is named.
pub const DEFAULT_MODEL: &str = "kokoro-82m";

/// The voice a Speaker speaks in when none is named: Kokoro's best rated.
pub const DEFAULT_VOICE: &str = "af_heart";

/// `text` spoken with the default model and voice.
pub async fn speak(text: &str) -> SpeakerResult<Speech> {
    Speaker::new(DEFAULT_MODEL).await?.speak(text)
}

#[cfg(test)]
mod tests;
