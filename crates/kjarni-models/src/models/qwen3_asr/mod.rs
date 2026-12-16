//! Qwen3-ASR speech recognition: a Whisper-shaped audio encoder feeding a
//! dense Qwen 3 decoder.

pub mod aligner;
pub mod config;
pub mod encoder;
#[cfg(not(target_arch = "wasm32"))]
pub mod gpu_encoder;
pub mod model;
pub mod repetition;
pub mod split;

#[cfg(not(target_arch = "wasm32"))]
pub use aligner::Qwen3ForcedAligner;
pub use aligner::{AlignedWord, aligns};
pub use config::{Qwen3AsrAudioConfig, Qwen3AsrConfig};
pub use model::{AsrOptions, AsrOutput, LANGUAGES, Qwen3AsrModel, language_name, parse_output};
pub use repetition::fix_repetitions;
pub use split::split_at_pauses;
