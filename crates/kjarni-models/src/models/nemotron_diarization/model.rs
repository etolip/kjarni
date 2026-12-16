//! Nemotron 3 Diarization on the CPU: who speaks when, for up to eight
//! speakers.
//!
//! Every eight log-mel frames (80 ms) are stacked and projected to one encoder
//! frame. A recording is split into chunks; each chunk, with a few frames of
//! look-ahead and the frames of the [`SpeakerCache`], goes through a
//! bidirectional transformer, and a small head gives every 10 ms frame a
//! probability for each speaker. Speakers are numbered in the order they first
//! speak.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use kjarni_transformers::{
    activations::gelu_scalar,
    audio::nemo_log_mel,
    cpu::normalization::LayerNorm,
    linear_layer::LinearLayer,
    models::registry::{
        ModelArchitecture, ModelType, WeightsFormat, download_model_files, get_default_cache_dir,
    },
    weights::ModelWeights,
};
use ndarray::{Array1, Array2, ArrayView2, Axis, concatenate, s};
use rayon::prelude::*;

use super::cache::SpeakerCache;
use super::config::NemotronDiarizationConfig;

const LAYER_NORM_EPS: f32 = 1e-5;
/// Seconds per output frame: one log-mel hop at 16 kHz.
pub const FRAME_SECONDS: f32 = 0.01;
/// The sample rate the model takes.
pub const SAMPLE_RATE: u32 = 16_000;

/// One stretch of speech by one speaker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeakerSegment {
    /// Seconds from the start of the audio.
    pub start: f32,
    pub end: f32,
    /// Speakers are numbered from 0 in the order they first speak.
    pub speaker: usize,
}

struct Layer {
    norm1: LayerNorm,
    q: LinearLayer,
    k: LinearLayer,
    v: LinearLayer,
    o: LinearLayer,
    norm2: LayerNorm,
    fc1: LinearLayer,
    fc2: LinearLayer,
}

pub struct NemotronDiarizer {
    config: NemotronDiarizationConfig,
    embedder: LinearLayer,
    input_norm: LayerNorm,
    layers: Vec<Layer>,
    final_norm: LayerNorm,
    proj: LinearLayer,
    /// The kernel-3 convolution that turns one encoder frame into
    /// `subsampling_factor` output frames, as a matrix over
    /// `[previous, current, next]` frames.
    upsampler: LinearLayer,
    dense: LinearLayer,
    out: LinearLayer,
    silence: Array1<f32>,
}

fn layer_norm(weights: &ModelWeights, name: &str) -> Result<LayerNorm> {
    LayerNorm::from_weights(
        weights,
        &format!("{name}.weight"),
        &format!("{name}.bias"),
        LAYER_NORM_EPS,
    )
    .with_context(|| format!("loading {name}"))
}

fn linear(weights: &ModelWeights, name: &str, bias: bool) -> Result<LinearLayer> {
    let w = weights
        .get_array2(&format!("{name}.weight"))
        .with_context(|| format!("loading {name}"))?;
    let b = if bias {
        Some(weights.get_array1(&format!("{name}.bias"))?)
    } else {
        None
    };
    Ok(LinearLayer::new_f32(w, b))
}

fn norm(layer: &LayerNorm, x: &Array2<f32>) -> Array2<f32> {
    let mut out = Array2::<f32>::zeros(x.dim());
    layer.forward_2d_noalloc(&x.view(), &mut out.view_mut());
    out
}

impl NemotronDiarizer {
    /// Loads a checkpoint in transformers' format from a folder.
    pub fn from_pretrained(path: &Path) -> Result<Self> {
        let weights = ModelWeights::new(path)?;
        let config = NemotronDiarizationConfig::from_json(weights.config_json())?;
        let a = &config.audio_config;
        let p = "model.audio_tower.";
        let layers = (0..a.num_hidden_layers)
            .map(|i| {
                let l = format!("{p}layers.{i}.");
                Ok(Layer {
                    norm1: layer_norm(&weights, &format!("{l}layer_norm1"))?,
                    q: linear(&weights, &format!("{l}self_attn.q_proj"), false)?,
                    k: linear(&weights, &format!("{l}self_attn.k_proj"), false)?,
                    v: linear(&weights, &format!("{l}self_attn.v_proj"), false)?,
                    o: linear(&weights, &format!("{l}self_attn.o_proj"), true)?,
                    norm2: layer_norm(&weights, &format!("{l}layer_norm2"))?,
                    fc1: linear(&weights, &format!("{l}mlp.fc1"), true)?,
                    fc2: linear(&weights, &format!("{l}mlp.fc2"), true)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        let h = &config.head_config;
        let name = "model.upsampler.conv.weight";
        let shape = weights.tensor_shape(name)?;
        let out_channels = h.hidden_size * h.subsampling_factor;
        ensure!(
            shape == [out_channels, h.hidden_size, 3],
            "{name} is {shape:?}; expected [{out_channels}, {}, 3]",
            h.hidden_size
        );
        let conv = weights
            .get_typed_tensor(name)?
            .to_array1_f32()?
            .into_shape_with_order((out_channels, h.hidden_size, 3))?
            .permuted_axes([0, 2, 1])
            .as_standard_layout()
            .into_shape_with_order((out_channels, 3 * h.hidden_size))?
            .to_owned();
        let upsampler =
            LinearLayer::new_f32(conv, weights.get_array1("model.upsampler.conv.bias")?);

        let silence = weights.get_array1("silence_embeds")?;
        ensure!(
            silence.len() == a.hidden_size,
            "silence_embeds has {} values; expected {}",
            silence.len(),
            a.hidden_size
        );

        Ok(Self {
            embedder: linear(&weights, &format!("{p}embedder.projection"), false)?,
            input_norm: layer_norm(&weights, &format!("{p}input_layer_norm"))?,
            layers,
            final_norm: layer_norm(&weights, &format!("{p}layer_norm"))?,
            proj: linear(&weights, "model.proj", true)?,
            upsampler,
            dense: linear(&weights, "classifier.dense", true)?,
            out: linear(&weights, "classifier.out_proj", true)?,
            silence,
            config,
        })
    }

    /// Downloads `model_type` into the cache if it is not there yet, then
    /// loads it.
    pub async fn from_registry(
        model_type: ModelType,
        cache_dir: Option<PathBuf>,
        quiet: bool,
    ) -> Result<Self> {
        ensure!(
            model_type.architecture() == ModelArchitecture::NemotronDiarization,
            "{} is not a speaker diarization model",
            model_type.cli_name()
        );
        let cache_dir = cache_dir.unwrap_or_else(get_default_cache_dir);
        let model_dir = model_type.cache_dir(&cache_dir);
        download_model_files(
            &model_dir,
            &model_type.info().paths,
            WeightsFormat::SafeTensors,
            quiet,
        )
        .await?;
        Self::from_pretrained(&model_dir)
    }

    pub fn config(&self) -> &NemotronDiarizationConfig {
        &self.config
    }

    /// The most speakers the model tells apart in one recording.
    pub fn max_speakers(&self) -> usize {
        self.config.head_config.num_speakers
    }

    /// Speaker probabilities for 16 kHz mono audio: `[frames, speakers]`, one
    /// row per 10 ms.
    pub fn speaker_probabilities(&self, audio: &[f32]) -> Result<Array2<f32>> {
        self.speaker_probabilities_with(audio, |_, _| Ok(()))
    }

    /// [`Self::speaker_probabilities`], calling `on_chunk(done, total)`
    /// before each chunk of the encoder's frames. An error from it stops the
    /// work and is returned, which is how a caller cancels.
    pub fn speaker_probabilities_with(
        &self,
        audio: &[f32],
        mut on_chunk: impl FnMut(usize, usize) -> Result<()>,
    ) -> Result<Array2<f32>> {
        let a = &self.config.audio_config;
        let factor = a.subsampling_factor;
        let (features, valid) = nemo_log_mel(audio, a.num_mel_bins)?;
        if valid == 0 {
            return Ok(Array2::zeros((0, self.max_speakers())));
        }
        let embeds = self.embed(&features.view())?;
        let groups = embeds.nrows();
        // An encoder frame counts if its first log-mel frame does.
        let embed_valid: Vec<bool> = (0..groups).map(|g| g * factor < valid).collect();

        let c = &self.config;
        let mut cache = self.speaker_cache(c.fifo_length, c.speaker_cache_update_period);
        let mut logits: Vec<Array2<f32>> = Vec::new();
        let chunks = groups.div_ceil(c.chunk_length);
        for start in (0..groups).step_by(c.chunk_length) {
            on_chunk(start / c.chunk_length, chunks)?;
            let end = (start + c.chunk_length).min(groups);
            let context_start = start.saturating_sub(c.chunk_left_context);
            let context_end = (end + c.chunk_right_context).min(groups);
            logits.push(self.chunk(
                &mut cache,
                embeds.slice(s![context_start..context_end, ..]),
                &embed_valid[context_start..context_end],
                start - context_start,
                end - start,
            )?);
        }
        let views: Vec<_> = logits.iter().map(|l| l.view()).collect();
        let logits = concatenate(Axis(0), &views)?;
        Ok(logits
            .slice(s![..valid, ..])
            .mapv(|x| 1.0 / (1.0 + (-x).exp())))
    }

    /// An empty speaker cache holding up to `fifo_length` recent frames,
    /// moving at least `update_period` of them to the cache when it overflows.
    pub(super) fn speaker_cache(&self, fifo_length: usize, update_period: usize) -> SpeakerCache {
        SpeakerCache::new(
            &self.config.streaming_config,
            self.config.audio_config.hidden_size,
            fifo_length,
            update_period,
        )
    }

    /// Encoder inputs from log-mel frames, `[frames, mels]`: every
    /// `subsampling_factor` frames, the last group zero-padded, projected to
    /// one input. Returns `[groups, hidden]`.
    pub(super) fn embed(&self, features: &ArrayView2<f32>) -> Result<Array2<f32>> {
        let a = &self.config.audio_config;
        let factor = a.subsampling_factor;
        let groups = features.nrows().div_ceil(factor);
        let mut stacked = Array2::<f32>::zeros((groups * factor, a.num_mel_bins));
        stacked
            .slice_mut(s![..features.nrows(), ..])
            .assign(features);
        let stacked = stacked.into_shape_with_order((groups, factor * a.num_mel_bins))?;
        Ok(self.embedder.matmul(&stacked.view()))
    }

    /// One chunk through the model. `embeds` are its encoder inputs:
    /// `lookback` frames from before it, its `chunk_frames` frames, then its
    /// look-ahead; `valid` is false for padding. Updates `cache` and returns
    /// the logits of the chunk's own frames, `[chunk_frames *
    /// subsampling_factor, speakers]`.
    pub(super) fn chunk(
        &self,
        cache: &mut SpeakerCache,
        embeds: ArrayView2<f32>,
        valid: &[bool],
        lookback: usize,
        chunk_frames: usize,
    ) -> Result<Array2<f32>> {
        let factor = self.config.audio_config.subsampling_factor;
        let cached = cache.context();
        let cached_len = cached.nrows();
        let input = concatenate(Axis(0), &[cached.view(), embeds.view()])?;
        let mut mask = vec![true; cached_len];
        mask.extend_from_slice(valid);

        let logits = self.forward(&input, &mask);
        cache.update(
            &input.view(),
            &logits.view(),
            &self.silence.view(),
            chunk_frames,
            Some(&mask),
            lookback,
        );
        let first = (cached_len + lookback) * factor;
        Ok(logits
            .slice(s![first..first + chunk_frames * factor, ..])
            .to_owned())
    }

    /// Who speaks when in 16 kHz mono audio, sorted by start time.
    pub fn diarize(&self, audio: &[f32]) -> Result<Vec<SpeakerSegment>> {
        Ok(segments(&self.speaker_probabilities(audio)?.view(), 0.5))
    }

    /// The encoder and head over one chunk's input, `[frames, hidden]`; keys
    /// where `mask` is false are not attended to. Returns logits at the
    /// output frame rate, `[frames * subsampling_factor, speakers]`.
    fn forward(&self, input: &Array2<f32>, mask: &[bool]) -> Array2<f32> {
        let a = &self.config.audio_config;
        let mut hidden = norm(&self.input_norm, input);
        let (cos, sin) = rope_tables(
            hidden.nrows(),
            a.hidden_size / a.num_attention_heads,
            a.rope_parameters.rope_theta,
        );
        for layer in &self.layers {
            hidden = self.layer_forward(layer, hidden, &cos, &sin, mask);
        }
        let hidden = norm(&self.final_norm, &hidden);
        let projected = self.proj.matmul(&hidden.view());

        let h = &self.config.head_config;
        let frames = projected.nrows();
        let width = projected.ncols();
        let mut patches = Array2::<f32>::zeros((frames, 3 * width));
        for t in 0..frames {
            for (tap, source) in [t.checked_sub(1), Some(t), Some(t + 1)]
                .into_iter()
                .enumerate()
            {
                if let Some(source) = source.filter(|&s| s < frames) {
                    patches
                        .slice_mut(s![t, tap * width..(tap + 1) * width])
                        .assign(&projected.row(source));
                }
            }
        }
        let upsampled = self
            .upsampler
            .matmul(&patches.view())
            .into_shape_with_order((frames * h.subsampling_factor, width))
            .expect("contiguous");
        let mut x = upsampled.mapv(|v| v.max(0.0));
        x = self.dense.matmul(&x.view());
        x.mapv_inplace(|v| v.max(0.0));
        self.out.matmul(&x.view())
    }

    fn layer_forward(
        &self,
        layer: &Layer,
        hidden: Array2<f32>,
        cos: &Array2<f32>,
        sin: &Array2<f32>,
        mask: &[bool],
    ) -> Array2<f32> {
        let a = &self.config.audio_config;
        let heads = a.num_attention_heads;
        let d = a.hidden_size / heads;
        let scale = (d as f32).powf(-0.5);

        let normed = norm(&layer.norm1, &hidden);
        let mut q = layer.q.matmul(&normed.view());
        let mut k = layer.k.matmul(&normed.view());
        let v = layer.v.matmul(&normed.view());
        apply_rope(&mut q, heads, cos, sin);
        apply_rope(&mut k, heads, cos, sin);

        let outputs: Vec<Array2<f32>> = (0..heads)
            .into_par_iter()
            .map(|h| {
                let cols = s![.., h * d..(h + 1) * d];
                let mut scores = q.slice(cols).dot(&k.slice(cols).t());
                for mut row in scores.rows_mut() {
                    let mut max = f32::NEG_INFINITY;
                    for (x, &keep) in row.iter_mut().zip(mask) {
                        *x = if keep { *x * scale } else { f32::NEG_INFINITY };
                        max = max.max(*x);
                    }
                    let mut sum = 0.0;
                    for x in row.iter_mut() {
                        *x = (*x - max).exp();
                        sum += *x;
                    }
                    row.mapv_inplace(|x| x / sum);
                }
                scores.dot(&v.slice(cols))
            })
            .collect();
        let mut context = Array2::<f32>::zeros(hidden.dim());
        for (h, out) in outputs.into_iter().enumerate() {
            context.slice_mut(s![.., h * d..(h + 1) * d]).assign(&out);
        }

        let mut hidden = hidden + layer.o.matmul(&context.view());
        let normed = norm(&layer.norm2, &hidden);
        let mut up = layer.fc1.matmul(&normed.view());
        up.par_mapv_inplace(gelu_scalar);
        hidden += &layer.fc2.matmul(&up.view());
        hidden
    }
}

/// `[positions, head_dim]` cosines and sines of the default rotary embedding,
/// each frequency repeated in both halves.
fn rope_tables(positions: usize, head_dim: usize, theta: f64) -> (Array2<f32>, Array2<f32>) {
    let half = head_dim / 2;
    let mut cos = Array2::<f32>::zeros((positions, head_dim));
    let mut sin = Array2::<f32>::zeros((positions, head_dim));
    for i in 0..half {
        let inv_freq = 1.0 / theta.powf(2.0 * i as f64 / head_dim as f64) as f32;
        for p in 0..positions {
            let angle = p as f32 * inv_freq;
            let (s, c) = angle.sin_cos();
            cos[[p, i]] = c;
            cos[[p, half + i]] = c;
            sin[[p, i]] = s;
            sin[[p, half + i]] = s;
        }
    }
    (cos, sin)
}

/// Rotates each head of `x`, `[positions, heads * head_dim]`, by the
/// half-split rotary embedding.
fn apply_rope(x: &mut Array2<f32>, heads: usize, cos: &Array2<f32>, sin: &Array2<f32>) {
    let d = cos.ncols();
    let half = d / 2;
    for (p, mut row) in x.rows_mut().into_iter().enumerate() {
        let row = row.as_slice_mut().expect("contiguous");
        for h in 0..heads {
            let head = &mut row[h * d..(h + 1) * d];
            for i in 0..half {
                let (a, b) = (head[i], head[half + i]);
                head[i] = a * cos[[p, i]] - b * sin[[p, i]];
                head[half + i] = b * cos[[p, half + i]] + a * sin[[p, half + i]];
            }
        }
    }
}

/// Turns speaker probabilities, `[frames, speakers]` at 10 ms, into segments
/// where each speaker's probability is above `threshold`, sorted by start time
/// and then speaker.
pub fn segments(probs: &ArrayView2<f32>, threshold: f32) -> Vec<SpeakerSegment> {
    let (frames, speakers) = probs.dim();
    let mut out = Vec::new();
    for speaker in 0..speakers {
        let mut start = None;
        for f in 0..=frames {
            let active = f < frames && probs[[f, speaker]] > threshold;
            match (active, start) {
                (true, None) => start = Some(f),
                (false, Some(s)) => {
                    out.push(SpeakerSegment {
                        start: s as f32 * FRAME_SECONDS,
                        end: f as f32 * FRAME_SECONDS,
                        speaker,
                    });
                    start = None;
                }
                _ => {}
            }
        }
    }
    out.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.speaker.cmp(&b.speaker)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::array;

    #[test]
    fn segments_follow_each_speaker_above_the_threshold() {
        let probs = array![[0.9, 0.1], [0.9, 0.6], [0.2, 0.7], [0.6, 0.2],];
        let segs = segments(&probs.view(), 0.5);
        let got: Vec<(usize, usize, usize)> = segs
            .iter()
            .map(|s| {
                (
                    (s.start * 100.0).round() as usize,
                    (s.end * 100.0).round() as usize,
                    s.speaker,
                )
            })
            .collect();
        assert_eq!(got, vec![(0, 2, 0), (1, 3, 1), (3, 4, 0)]);
    }

    #[test]
    fn rope_rotates_by_position_times_frequency() {
        let (cos, sin) = rope_tables(3, 4, 10_000.0);
        // head_dim 4: frequencies 1 and 1/100.
        assert!((cos[[2, 0]] - 2f32.cos()).abs() < 1e-6);
        assert!((sin[[2, 3]] - 0.02f32.sin()).abs() < 1e-6);
        let mut x = array![
            [1.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0]
        ];
        apply_rope(&mut x, 1, &cos, &sin);
        // rotate_half([1, 0, 0, 0]) = [0, 0, 1, 0]
        assert!((x[[1, 0]] - 1f32.cos()).abs() < 1e-6);
        assert!((x[[1, 2]] - 1f32.sin()).abs() < 1e-6);
    }
}
