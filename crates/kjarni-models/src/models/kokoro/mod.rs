//! Kokoro-82M text to speech (hexgrad/Kokoro-82M, StyleTTS 2 with an
//! iSTFTNet vocoder): IPA phonemes and a voice to 24 kHz audio.

pub mod albert;
pub mod config;
pub mod decoder;
#[cfg(any(not(target_arch = "wasm32"), feature = "wasm-gpu"))]
pub mod gpu;
pub mod layers;
pub mod model;
pub mod predictor;
pub mod text_encoder;

pub use config::KokoroConfig;
pub use decoder::SAMPLE_RATE;
pub use model::{KokoroModel, Noise, Prosody, Synthesis, Voice, gaussian_noise};

#[cfg(test)]
mod tests;
