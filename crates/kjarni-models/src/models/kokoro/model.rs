//! Kokoro-82M: phonemes and a voice to 24 kHz speech, on the CPU.

#[cfg(not(target_arch = "wasm32"))]
use anyhow::bail;
use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, anyhow, ensure};
#[cfg(not(target_arch = "wasm32"))]
use kjarni_transformers::models::registry::{
    ModelArchitecture, ModelType, WeightsFormat, download_model_files, get_default_cache_dir,
};
use kjarni_transformers::{
    linear_layer::LinearLayer,
    weights::{ModelWeights, SafeTensorsLoader},
};
use ndarray::{Array2, ArrayView1, ArrayView2, Axis, s};

use super::albert::Albert;
use super::config::KokoroConfig;
use super::decoder::{Decoder, SAMPLE_RATE};
use super::layers::{linear, matmul};
use super::predictor::ProsodyPredictor;
use super::text_encoder::TextEncoder;

/// The file holding every voice, one tensor each, where config.json does not
/// name it with `voices_name`.
#[cfg(not(target_arch = "wasm32"))]
const VOICES_FILE: &str = "voices.safetensors";

/// Kokoro in one `.kjq` file: f16, with the audio decoder block-quantised to
/// int8. `quantize_model.py --kokoro` writes it.
#[cfg(not(target_arch = "wasm32"))]
const KJQ_FILE: &str = "kokoro-82m.kjq";

/// The weights in a `.kjq` file, expanded to f32, with its config.
fn kjq_weights(bytes: &[u8]) -> Result<ModelWeights> {
    let unpacked = kjarni_transformers::weights::kjq::unpack(bytes)?;
    ensure!(
        unpacked.blocks.is_empty(),
        "this .kjq keeps tensors quantised in memory, which Kokoro cannot use"
    );
    ModelWeights::from_safetensors_bytes(&unpacked.safetensors, &unpacked.config_json)
}

/// Where a voice is: a tensor of this name in a loaded set of weights, the
/// voices file shared by every voice or a `.pt`/`.safetensors` of its own.
#[derive(Clone)]
struct VoiceFile {
    weights: ModelWeights,
    tensor: String,
}

/// A voice: a style vector for each phoneme count, `[counts, 2 * style]`.
/// The first half of a vector conditions the decoder, the second the
/// prosody predictor.
#[derive(Debug, Clone)]
pub struct Voice {
    pack: Array2<f32>,
}

impl Voice {
    pub fn new(pack: Array2<f32>) -> Self {
        Self { pack }
    }

    /// Voices averaged, as Kokoro mixes `"af_bella,af_sky"`.
    pub fn mix(voices: &[Voice]) -> Result<Self> {
        let first = voices.first().ok_or_else(|| anyhow!("no voices to mix"))?;
        let mut sum = first.pack.clone();
        for v in &voices[1..] {
            ensure!(v.pack.dim() == sum.dim(), "voices of different shapes");
            sum += &v.pack;
        }
        Ok(Self {
            pack: sum / voices.len() as f32,
        })
    }

    /// The style for a phoneme string of `phonemes` characters.
    pub fn style(&self, phonemes: usize) -> ArrayView1<'_, f32> {
        let row = phonemes.clamp(1, self.pack.nrows()) - 1;
        self.pack.row(row)
    }
}

/// What [`KokoroModel::predict`] gives the decoder.
#[derive(Debug, Clone)]
pub struct Prosody {
    /// Frames each token lasts.
    pub durations: Vec<usize>,
    /// F0 in Hz, two values per frame.
    pub f0: Vec<f32>,
    /// Energy, two values per frame.
    pub energy: Vec<f32>,
    /// The text encoder's features, one row per token.
    pub text: Array2<f32>,
}

impl Prosody {
    /// The same prosody with each token lasting `durations` frames: a token's
    /// F0 and energy are stretched or squeezed (nearest value) to its new
    /// length, so the arrays stay consistent with the durations and
    /// [`KokoroModel::decode`] accepts the result.
    pub fn with_durations(&self, durations: &[usize]) -> Result<Prosody> {
        ensure!(
            durations.len() == self.durations.len(),
            "{} durations for {} tokens",
            durations.len(),
            self.durations.len()
        );
        ensure!(
            durations.iter().all(|&d| d >= 1),
            "a token needs at least one frame"
        );
        let total: usize = durations.iter().sum();
        let mut f0 = Vec::with_capacity(2 * total);
        let mut energy = Vec::with_capacity(2 * total);
        let mut pos = 0;
        for (&old, &new) in self.durations.iter().zip(durations) {
            for k in 0..2 * new {
                let i = pos + k * old / new;
                f0.push(self.f0[i]);
                energy.push(self.energy[i]);
            }
            pos += 2 * old;
        }
        Ok(Prosody {
            durations: durations.to_vec(),
            f0,
            energy,
            text: self.text.clone(),
        })
    }
}

/// What [`KokoroModel::synthesize`] computed.
#[derive(Debug, Clone)]
pub struct Synthesis {
    /// 24 kHz mono samples.
    pub audio: Vec<f32>,
    /// The token ids read, with the boundary token at each end.
    pub ids: Vec<u32>,
    /// Frames each token lasts; a frame is [`KokoroModel::samples_per_frame`]
    /// samples.
    pub durations: Vec<usize>,
    /// Predicted F0 in Hz, two values per frame.
    pub f0: Vec<f32>,
}

/// The Gaussian noise the harmonic source adds, `[samples, harmonics]`.
pub enum Noise {
    /// Drawn from [`gaussian_noise`] with this seed.
    Seed(u64),
    /// Given; [`KokoroModel::noise_shape`] says what shape it must be.
    Given(Array2<f32>),
}

impl Default for Noise {
    fn default() -> Self {
        Self::Seed(0)
    }
}

/// `n` standard normal values from SplitMix64 and the Box-Muller transform,
/// simple enough to write the same way in a reference script.
pub fn gaussian_noise(seed: u64, n: usize) -> Vec<f32> {
    let mut state = seed;
    let mut uniform = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    };
    let mut out = Vec::with_capacity(n + 1);
    while out.len() < n {
        let r = (-2.0 * (1.0 - uniform()).ln()).sqrt();
        let a = 2.0 * std::f64::consts::PI * uniform();
        out.push((r * a.cos()) as f32);
        out.push((r * a.sin()) as f32);
    }
    out.truncate(n);
    out
}

struct Parts {
    config: KokoroConfig,
    bert: Albert,
    bert_encoder: LinearLayer,
    predictor: ProsodyPredictor,
    text_encoder: TextEncoder,
    decoder: Decoder,
}

/// Kokoro-82M on the CPU.
#[derive(Clone)]
pub struct KokoroModel {
    inner: Arc<Parts>,
    voices: BTreeMap<String, VoiceFile>,
}

impl KokoroModel {
    /// Loads a folder with `config.json`, the weights as `model.safetensors`
    /// or the `.pth` hexgrad/Kokoro-82M ships, and the voices: in one
    /// safetensors file (the one `voices_name` in config.json names, or
    /// `voices.safetensors`), or a `voices` folder of `.pt` files, as
    /// hexgrad/Kokoro-82M has them, or `.safetensors` files.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_folder(dir: &Path) -> Result<Self> {
        let kjq = dir.join(KJQ_FILE);
        let weights = if dir.join("model.safetensors").exists() {
            ModelWeights::new(dir)?
        } else if kjq.exists() {
            let bytes =
                std::fs::read(&kjq).with_context(|| format!("reading {}", kjq.display()))?;
            kjq_weights(&bytes)?
        } else {
            let pth = std::fs::read_dir(dir)
                .with_context(|| format!("reading {}", dir.display()))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .find(|p| p.extension().is_some_and(|e| e == "pth"))
                .ok_or_else(|| {
                    anyhow!(
                        "{} has no model.safetensors, {KJQ_FILE} or .pth checkpoint",
                        dir.display()
                    )
                })?;
            ModelWeights::new(&pth)?
        };
        let config = KokoroConfig::from_json(weights.config_json())?;
        let voices = find_voices(dir, config.voices_name.as_deref().unwrap_or(VOICES_FILE))?;
        Self::load(&weights, config, voices)
    }

    /// Downloads `model_type` into the cache if it is not there yet, then
    /// loads it.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn from_registry(
        model_type: ModelType,
        cache_dir: Option<PathBuf>,
        quiet: bool,
    ) -> Result<Self> {
        ensure!(
            model_type.architecture() == ModelArchitecture::Kokoro,
            "{} is not a Kokoro text-to-speech model",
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
        Self::from_folder(&model_dir)
    }

    /// Loads from bytes rather than a folder, for the browser: `config.json`
    /// and `model.safetensors` as `kjarni-ai/Kokoro-82M` ships them, or
    /// `kokoro-82m.kjq`, which carries its own config (`config_json` is then
    /// ignored); and a voices file, one tensor per voice.
    pub fn from_bytes(config_json: &str, weights: &[u8], voices: &[u8]) -> Result<Self> {
        let weights = if kjarni_transformers::weights::kjq::is_kjq(weights) {
            kjq_weights(weights)?
        } else {
            ModelWeights::from_safetensors_bytes(weights, config_json)?
        };
        let config = KokoroConfig::from_json(weights.config_json())?;
        let mut model = Self::load(&weights, config, BTreeMap::new())?;
        model.add_voices(voices)?;
        Ok(model)
    }

    /// Adds the voices in a safetensors file, one tensor per voice, named by
    /// the voice. A page can load one voice at first and fetch the others when
    /// they are chosen.
    pub fn add_voices(&mut self, voices: &[u8]) -> Result<()> {
        let voices_weights = ModelWeights::from_safetensors_bytes(voices, "{}")?;
        for tensor in tensor_names(&voices_weights)? {
            self.voices.insert(
                tensor.clone(),
                VoiceFile {
                    weights: voices_weights.clone(),
                    tensor,
                },
            );
        }
        Ok(())
    }

    fn load(
        weights: &ModelWeights,
        config: KokoroConfig,
        voices: BTreeMap<String, VoiceFile>,
    ) -> Result<Self> {
        // hexgrad's checkpoint keeps each part's weights under `module.`, as
        // `nn.DataParallel` saved them.
        let wrapped = weights.contains("bert.module.embeddings.word_embeddings.weight");
        let prefix = |part: &str| {
            if wrapped {
                format!("{part}.module.")
            } else {
                format!("{part}.")
            }
        };
        let bert =
            Albert::load(weights, &prefix("bert"), &config.plbert).context("loading PL-BERT")?;
        let bert_encoder = linear(weights, prefix("bert_encoder").trim_end_matches('.'))?;
        let predictor = ProsodyPredictor::load(weights, &prefix("predictor"), config.n_layer)
            .context("loading the prosody predictor")?;
        let text_encoder = TextEncoder::load(
            weights,
            &prefix("text_encoder"),
            config.n_layer,
            config.text_encoder_kernel_size,
        )
        .context("loading the text encoder")?;
        let decoder = Decoder::load(weights, &prefix("decoder"), &config.istftnet)
            .context("loading the decoder")?;
        Ok(Self {
            inner: Arc::new(Parts {
                config,
                bert,
                bert_encoder,
                predictor,
                text_encoder,
                decoder,
            }),
            voices,
        })
    }

    pub fn config(&self) -> &KokoroConfig {
        &self.inner.config
    }

    pub fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    /// Audio samples per duration frame.
    pub fn samples_per_frame(&self) -> usize {
        self.inner.config.samples_per_frame()
    }

    /// The voices found beside the weights, by name.
    pub fn voices(&self) -> impl Iterator<Item = &str> {
        self.voices.keys().map(String::as_str)
    }

    /// A voice by name, such as `af_heart`; several separated by commas are
    /// averaged.
    pub fn voice(&self, name: &str) -> Result<Voice> {
        let voices = name
            .split(',')
            .map(|n| {
                let n = n.trim();
                let file = self.voices.get(n).ok_or_else(|| {
                    anyhow!(
                        "no voice {n:?}; voices: {}",
                        self.voices.keys().cloned().collect::<Vec<_>>().join(", ")
                    )
                })?;
                read_voice(file, n)
            })
            .collect::<Result<Vec<_>>>()?;
        Voice::mix(&voices)
    }

    /// Token ids for a phoneme string, with the boundary token at each end.
    /// Characters outside the vocabulary are dropped, as Kokoro drops them.
    pub fn tokenize(&self, phonemes: &str) -> Result<Vec<u32>> {
        let vocab = &self.inner.config.vocab;
        let mut ids = vec![0];
        let mut buf = [0u8; 4];
        ids.extend(
            phonemes
                .chars()
                .filter_map(|c| vocab.get(&*c.encode_utf8(&mut buf)).copied()),
        );
        ids.push(0);
        let limit = self.inner.config.plbert.max_position_embeddings;
        ensure!(
            ids.len() <= limit,
            "{} phonemes are more than Kokoro reads at once ({})",
            ids.len() - 2,
            limit - 2
        );
        Ok(ids)
    }

    /// Speech for a phoneme string in `voice`. `speed` above 1 speaks
    /// faster.
    pub fn synthesize(
        &self,
        phonemes: &str,
        voice: &Voice,
        speed: f32,
        noise: Noise,
    ) -> Result<Synthesis> {
        let ids = self.tokenize(phonemes)?;
        let style = voice.style(phonemes.chars().count());
        self.synthesize_ids(&ids, style, speed, noise)
    }

    /// [`Self::synthesize`] from token ids (with the boundary tokens) and a
    /// style vector.
    pub fn synthesize_ids(
        &self,
        ids: &[u32],
        style: ArrayView1<f32>,
        speed: f32,
        noise: Noise,
    ) -> Result<Synthesis> {
        let prosody = self.predict(ids, style, speed)?;
        let audio = self.decode(&prosody, style, noise)?;
        Ok(Synthesis {
            audio,
            ids: ids.to_vec(),
            durations: prosody.durations,
            f0: prosody.f0,
        })
    }

    fn check_style(&self, style: ArrayView1<f32>) -> Result<()> {
        let style_dim = self.inner.config.style_dim;
        ensure!(
            style.len() == 2 * style_dim,
            "a style vector of {} values; Kokoro's is {}",
            style.len(),
            2 * style_dim
        );
        Ok(())
    }

    /// The first half of synthesis: how long each token lasts, F0 and
    /// energy, and the text features the decoder reads.
    pub fn predict(&self, ids: &[u32], style: ArrayView1<f32>, speed: f32) -> Result<Prosody> {
        let p = &*self.inner;
        self.check_style(style)?;
        ensure!(speed > 0.0, "speed must be positive, not {speed}");
        ensure!(!ids.is_empty(), "no tokens to speak");
        let prosody_style = style.slice(s![p.config.style_dim..]);

        let bert = p.bert.forward(ids)?;
        let d_en = matmul(&p.bert_encoder, bert.view());
        let encoded = p.predictor.encode(d_en.view(), prosody_style);
        let durations: Vec<usize> = p
            .predictor
            .durations(encoded.view(), speed)
            .iter()
            .map(|&d| d.round_ties_even().max(1.0) as usize)
            .collect();
        let aligned = align(encoded.view(), &durations);
        let (f0, energy) = p.predictor.f0_and_energy(aligned.view(), prosody_style);
        Ok(Prosody {
            durations,
            f0: f0.to_vec(),
            energy: energy.to_vec(),
            text: p.text_encoder.forward(ids),
        })
    }

    /// The second half of synthesis: 24 kHz audio from [`Self::predict`]'s
    /// prosody.
    pub fn decode(
        &self,
        prosody: &Prosody,
        style: ArrayView1<f32>,
        noise: Noise,
    ) -> Result<Vec<f32>> {
        let (asr, noise) = self.decode_inputs(prosody, style, noise)?;
        let p = &*self.inner;
        Ok(p.decoder.forward(
            asr.view(),
            &prosody.f0,
            &prosody.energy,
            style.slice(s![..p.config.style_dim]),
            noise.view(),
        ))
    }

    /// The decoder's input aligned to frames, and its noise.
    fn decode_inputs(
        &self,
        prosody: &Prosody,
        style: ArrayView1<f32>,
        noise: Noise,
    ) -> Result<(Array2<f32>, Array2<f32>)> {
        let p = &*self.inner;
        self.check_style(style)?;
        let frames: usize = prosody.durations.iter().sum();
        ensure!(
            prosody.durations.len() == prosody.text.nrows()
                && prosody.f0.len() == 2 * frames
                && prosody.energy.len() == 2 * frames,
            "prosody for {} tokens and {frames} frames has {} rows of text features, {} F0 values and {} energy values",
            prosody.durations.len(),
            prosody.text.nrows(),
            prosody.f0.len(),
            prosody.energy.len()
        );
        let shape = p.decoder.noise_shape(prosody.f0.len());
        let noise = match noise {
            Noise::Seed(seed) => {
                Array2::from_shape_vec(shape, gaussian_noise(seed, shape.0 * shape.1))?
            }
            Noise::Given(n) => {
                ensure!(
                    n.dim() == shape,
                    "noise is {:?}; this needs {shape:?}",
                    n.dim()
                );
                n
            }
        };
        let asr = align(prosody.text.view(), &prosody.durations);
        Ok((asr, noise))
    }

    /// [`Self::decode`] on the GPU, with a decoder from
    /// [`Self::gpu_decoder`].
    #[cfg(any(not(target_arch = "wasm32"), feature = "wasm-gpu"))]
    pub async fn decode_gpu(
        &self,
        gpu: &super::gpu::GpuDecoder,
        prosody: &Prosody,
        style: ArrayView1<'_, f32>,
        noise: Noise,
    ) -> Result<Vec<f32>> {
        let (asr, noise) = self.decode_inputs(prosody, style, noise)?;
        let p = &*self.inner;
        gpu.forward(
            &p.decoder,
            asr.view(),
            &prosody.f0,
            &prosody.energy,
            style.slice(s![..p.config.style_dim]),
            noise.view(),
        )
        .await
    }

    /// The decoder's weights on the GPU of `context`, for
    /// [`Self::decode_gpu`].
    #[cfg(any(not(target_arch = "wasm32"), feature = "wasm-gpu"))]
    pub fn gpu_decoder(
        &self,
        context: &std::sync::Arc<kjarni_transformers::WgpuContext>,
    ) -> Result<super::gpu::GpuDecoder> {
        super::gpu::GpuDecoder::new(context, &self.inner.decoder)
    }

    /// The noise [`Noise::Given`] must be for `durations`: samples and
    /// harmonics.
    pub fn noise_shape(&self, durations: &[usize]) -> (usize, usize) {
        self.inner
            .decoder
            .noise_shape(2 * durations.iter().sum::<usize>())
    }
}

/// Each token's row repeated for the frames it lasts.
fn align(x: ArrayView2<f32>, durations: &[usize]) -> Array2<f32> {
    let frames: usize = durations.iter().sum();
    let mut out = Array2::<f32>::zeros((frames, x.ncols()));
    let mut f = 0;
    for (row, &d) in x.axis_iter(Axis(0)).zip(durations) {
        for _ in 0..d {
            out.row_mut(f).assign(&row);
            f += 1;
        }
    }
    out
}

fn tensor_names(weights: &ModelWeights) -> Result<Vec<String>> {
    let loader = weights
        .loader()
        .as_any()
        .downcast_ref::<SafeTensorsLoader>()
        .ok_or_else(|| anyhow!("not a safetensors file"))?;
    Ok(loader
        .tensor_names()
        .into_iter()
        .map(str::to_string)
        .collect())
}

/// Voices by name: tensors in the voices file, or files in `voices/`.
#[cfg(not(target_arch = "wasm32"))]
fn find_voices(dir: &Path, file: &str) -> Result<BTreeMap<String, VoiceFile>> {
    let mut voices = BTreeMap::new();
    let file = dir.join(file);
    if file.exists() {
        let weights = ModelWeights::new(&file)?;
        for tensor in
            tensor_names(&weights).with_context(|| format!("reading {}", file.display()))?
        {
            voices.insert(
                tensor.clone(),
                VoiceFile {
                    weights: weights.clone(),
                    tensor,
                },
            );
        }
    }
    let folder = dir.join("voices");
    if folder.is_dir() {
        for entry in std::fs::read_dir(&folder)? {
            let path = entry?.path();
            let ext = path.extension().and_then(|e| e.to_str());
            if matches!(ext, Some("pt" | "safetensors"))
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                && !voices.contains_key(stem)
            {
                let name = stem.to_string();
                let weights = ModelWeights::new(&path)?;
                let tensor = if ext == Some("pt") {
                    // `torch.save(tensor)` gives its one tensor the empty name.
                    String::new()
                } else {
                    match tensor_names(&weights)?.as_slice() {
                        [one] => one.clone(),
                        names => bail!(
                            "{} holds {} tensors, not one voice",
                            path.display(),
                            names.len()
                        ),
                    }
                };
                voices.insert(name, VoiceFile { weights, tensor });
            }
        }
    }
    Ok(voices)
}

/// A voice pack, `[counts, 1, 2 * style]` as hexgrad saves it, as
/// `[counts, 2 * style]`.
fn read_voice(file: &VoiceFile, name: &str) -> Result<Voice> {
    let shape = file.weights.tensor_shape(&file.tensor)?;
    let values = file
        .weights
        .get_typed_tensor(&file.tensor)?
        .to_array1_f32()?
        .to_vec();
    let counts = shape[0];
    let width: usize = shape[1..].iter().product();
    ensure!(
        values.len() == counts * width,
        "voice {name} has {} values for shape {shape:?}",
        values.len()
    );
    Ok(Voice::new(
        Array2::from_shape_vec((counts, width), values).with_context(|| format!("voice {name}"))?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first values `gaussian` in the reference script draws for seed 7.
    #[test]
    fn gaussian_noise_matches_the_reference_script() {
        let n = gaussian_noise(7, 5);
        assert_eq!(
            n,
            [0.9884743, 0.104656644, -1.8642558, -1.0700431, 0.0039202073]
        );
    }

    #[test]
    fn a_voice_style_is_chosen_by_phoneme_count() {
        let pack = Array2::from_shape_fn((3, 2), |(r, c)| (r * 2 + c) as f32);
        let voice = Voice::new(pack);
        assert_eq!(voice.style(1).to_vec(), [0.0, 1.0]);
        assert_eq!(voice.style(3).to_vec(), [4.0, 5.0]);
        assert_eq!(voice.style(9).to_vec(), [4.0, 5.0]);
    }
}
