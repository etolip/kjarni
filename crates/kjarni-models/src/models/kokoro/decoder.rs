//! The decoder: features aligned to frames, F0 and energy to 24 kHz audio,
//! through style-conditioned residual blocks and an iSTFTNet vocoder whose
//! source is a sum of harmonics of F0.

use anyhow::{Result, ensure};
use kjarni_transformers::{
    audio::{istft, stft_magnitude_phase},
    weights::ModelWeights,
};
use ndarray::{Array1, Array2, ArrayView1, ArrayView2, Axis, concatenate, s};
use rayon::prelude::*;

use super::config::IstftnetConfig;
use super::layers::{
    AdaIn1d, Conv1d, ConvTranspose1d, DepthwiseConvTranspose1d, add_assign, leaky_relu, repeat_rows,
};

/// The sample rate Kokoro writes.
pub const SAMPLE_RATE: u32 = 24_000;
const HARMONIC_AMPLITUDE: f32 = 0.1;
const VOICED_NOISE: f32 = 0.003;
/// F0 above which a sample counts as voiced, in Hz.
const VOICED_THRESHOLD: f32 = 10.0;

/// StyleTTS 2's `AdainResBlk1d`, which can double the frame rate.
pub struct AdainResBlk1d {
    pub(super) norm1: AdaIn1d,
    pub(super) norm2: AdaIn1d,
    pub(super) pool: Option<DepthwiseConvTranspose1d>,
    pub(super) conv1: Conv1d,
    pub(super) conv2: Conv1d,
    pub(super) shortcut: Option<Conv1d>,
}

impl AdainResBlk1d {
    pub fn load(weights: &ModelWeights, name: &str) -> Result<Self> {
        let has = |layer: &str| {
            weights.contains(&format!("{name}.{layer}.weight_v"))
                || weights.contains(&format!("{name}.{layer}.weight"))
        };
        Ok(Self {
            norm1: AdaIn1d::load(weights, &format!("{name}.norm1"))?,
            norm2: AdaIn1d::load(weights, &format!("{name}.norm2"))?,
            pool: has("pool")
                .then(|| DepthwiseConvTranspose1d::load(weights, &format!("{name}.pool"), 2, 1, 1))
                .transpose()?,
            conv1: Conv1d::load(weights, &format!("{name}.conv1"), 1, 1, 1)?,
            conv2: Conv1d::load(weights, &format!("{name}.conv2"), 1, 1, 1)?,
            shortcut: has("conv1x1")
                .then(|| Conv1d::load(weights, &format!("{name}.conv1x1"), 1, 0, 1))
                .transpose()?,
        })
    }

    pub fn upsamples(&self) -> bool {
        self.pool.is_some()
    }

    pub fn forward(&self, x: ArrayView2<f32>, style: ArrayView1<f32>) -> Array2<f32> {
        let mut h = self.norm1.forward(x, style);
        leaky_relu(&mut h, 0.2);
        if let Some(pool) = &self.pool {
            h = pool.forward(h.view());
        }
        let mut h = self
            .norm2
            .forward(self.conv1.forward(h.view()).view(), style);
        leaky_relu(&mut h, 0.2);
        let mut h = self.conv2.forward(h.view());

        let x = if self.pool.is_some() {
            repeat_rows(x, 2)
        } else {
            x.to_owned()
        };
        let shortcut = match &self.shortcut {
            Some(conv) => conv.forward(x.view()),
            None => x,
        };
        let scale = 0.5f32.sqrt();
        ndarray::Zip::from(&mut h)
            .and(&shortcut)
            .par_for_each(|a, &b| *a = (*a + b) * scale);
        h
    }
}

/// HiFi-GAN's resblock with AdaIN and Snake, `AdaINResBlock1`.
pub(super) struct AdaInResBlock1 {
    pub(super) layers: Vec<ResLayer>,
}

pub(super) struct ResLayer {
    pub(super) adain1: AdaIn1d,
    pub(super) alpha1: Array1<f32>,
    pub(super) conv1: Conv1d,
    pub(super) adain2: AdaIn1d,
    pub(super) alpha2: Array1<f32>,
    pub(super) conv2: Conv1d,
}

impl AdaInResBlock1 {
    fn load(
        weights: &ModelWeights,
        name: &str,
        kernel: usize,
        dilations: &[usize],
    ) -> Result<Self> {
        let alpha = |n: String| -> Result<Array1<f32>> {
            Ok(weights
                .get_array3(&n)?
                .index_axis_move(Axis(0), 0)
                .index_axis_move(Axis(1), 0))
        };
        let layers = dilations
            .iter()
            .enumerate()
            .map(|(i, &d)| {
                Ok(ResLayer {
                    adain1: AdaIn1d::load(weights, &format!("{name}.adain1.{i}"))?,
                    alpha1: alpha(format!("{name}.alpha1.{i}"))?,
                    conv1: Conv1d::load(
                        weights,
                        &format!("{name}.convs1.{i}"),
                        1,
                        (kernel * d - d) / 2,
                        d,
                    )?,
                    adain2: AdaIn1d::load(weights, &format!("{name}.adain2.{i}"))?,
                    alpha2: alpha(format!("{name}.alpha2.{i}"))?,
                    conv2: Conv1d::load(
                        weights,
                        &format!("{name}.convs2.{i}"),
                        1,
                        (kernel - 1) / 2,
                        1,
                    )?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { layers })
    }

    fn forward(&self, x: ArrayView2<f32>, style: ArrayView1<f32>) -> Array2<f32> {
        let mut x = x.to_owned();
        for l in &self.layers {
            let h = l.adain1.forward_snake(x.view(), style, &l.alpha1);
            let h = l.conv1.forward(h.view());
            let h = l.adain2.forward_snake(h.view(), style, &l.alpha2);
            let h = l.conv2.forward(h.view());
            add_assign(&mut x, h.view());
        }
        x
    }
}

/// The iSTFTNet generator: upsampling stages, each adding a convolution of
/// the harmonic source's spectrum, then a spectrum and phase for an inverse
/// STFT.
pub(super) struct Generator {
    pub(super) ups: Vec<ConvTranspose1d>,
    pub(super) noise_convs: Vec<Conv1d>,
    pub(super) noise_res: Vec<AdaInResBlock1>,
    /// `kernels` per stage.
    pub(super) resblocks: Vec<AdaInResBlock1>,
    pub(super) kernels: usize,
    pub(super) conv_post: Conv1d,
    /// The linear layer that merges the harmonics into one source signal.
    pub(super) merge: Array1<f32>,
    pub(super) merge_bias: f32,
    /// Samples per decoder frame.
    pub(super) upsample_scale: usize,
    pub(super) n_fft: usize,
    pub(super) hop: usize,
}

impl Generator {
    fn load(weights: &ModelWeights, prefix: &str, config: &IstftnetConfig) -> Result<Self> {
        let rates = &config.upsample_rates;
        let mut ups = Vec::new();
        let mut noise_convs = Vec::new();
        let mut noise_res = Vec::new();
        let mut resblocks = Vec::new();
        for (i, (&u, &k)) in rates.iter().zip(&config.upsample_kernel_sizes).enumerate() {
            ups.push(ConvTranspose1d::load(
                weights,
                &format!("{prefix}ups.{i}"),
                u,
                (k - u) / 2,
            )?);
            for (j, (&k, d)) in config
                .resblock_kernel_sizes
                .iter()
                .zip(&config.resblock_dilation_sizes)
                .enumerate()
            {
                let n = i * config.resblock_kernel_sizes.len() + j;
                resblocks.push(AdaInResBlock1::load(
                    weights,
                    &format!("{prefix}resblocks.{n}"),
                    k,
                    d,
                )?);
            }
            let name = format!("{prefix}noise_convs.{i}");
            if i + 1 < rates.len() {
                let stride: usize = rates[i + 1..].iter().product();
                noise_convs.push(Conv1d::load(weights, &name, stride, stride.div_ceil(2), 1)?);
                noise_res.push(AdaInResBlock1::load(
                    weights,
                    &format!("{prefix}noise_res.{i}"),
                    7,
                    &[1, 3, 5],
                )?);
            } else {
                noise_convs.push(Conv1d::load(weights, &name, 1, 0, 1)?);
                noise_res.push(AdaInResBlock1::load(
                    weights,
                    &format!("{prefix}noise_res.{i}"),
                    11,
                    &[1, 3, 5],
                )?);
            }
        }
        let merge = weights.get_array2(&format!("{prefix}m_source.l_linear.weight"))?;
        ensure!(
            merge.nrows() == 1,
            "m_source.l_linear is {:?}, not one output",
            merge.shape()
        );
        let n_fft = config.gen_istft_n_fft;
        let conv_post = Conv1d::load(weights, &format!("{prefix}conv_post"), 1, 3, 1)?;
        ensure!(
            conv_post.out_channels() == n_fft + 2,
            "conv_post has {} outputs for a {n_fft}-point STFT",
            conv_post.out_channels()
        );
        Ok(Self {
            ups,
            noise_convs,
            noise_res,
            resblocks,
            kernels: config.resblock_kernel_sizes.len(),
            conv_post,
            merge: merge.row(0).to_owned(),
            merge_bias: weights.get_array1(&format!("{prefix}m_source.l_linear.bias"))?[0],
            upsample_scale: rates.iter().product::<usize>() * config.gen_istft_hop_size,
            n_fft,
            hop: config.gen_istft_hop_size,
        })
    }

    /// Harmonics a sample needs noise for.
    pub(super) fn harmonics(&self) -> usize {
        self.merge.len()
    }

    /// `SourceModuleHnNSF`: sines at F0 and its harmonics where the sample
    /// is voiced, plus Gaussian noise, merged into one signal. `f0` is one
    /// value per decoder frame and `noise` `[samples, harmonics]`.
    ///
    /// Kokoro's reference adds a random initial phase to each harmonic but
    /// the fundamental at the first sample, which the downsampling below
    /// never reads, so it is left out.
    pub(super) fn source(&self, f0: &[f32], noise: ArrayView2<f32>) -> Vec<f32> {
        let scale = self.upsample_scale;
        let samples = f0.len() * scale;
        let harmonics = self.harmonics();
        assert_eq!(noise.dim(), (samples, harmonics), "noise shape");

        // Nearest-neighbour upsampling of F0, then the phase each harmonic
        // advances per sample, in turns.
        let step = (1.0 / scale as f64) as f32;
        let f0_up: Vec<f32> = (0..samples)
            .map(|t| f0[((t as f32 * step).floor() as usize).min(f0.len() - 1)])
            .collect();
        let rad = |t: usize, h: usize| {
            let v = f0_up[t] * (h + 1) as f32 / SAMPLE_RATE as f32;
            let m = v % 1.0;
            if m != 0.0 && m < 0.0 { m + 1.0 } else { m }
        };

        // Linear interpolation down to one value per frame (each frame reads
        // the two samples around its centre), a running sum, and linear
        // interpolation back up: `F.interpolate` with `scale_factor`.
        let frames = (samples as f64 * (1.0 / scale as f64)).floor() as usize;
        let down = (1.0 / (1.0 / scale as f64)) as f32;
        let mut phase = Array2::<f32>::zeros((frames, harmonics));
        let mut sums = vec![0.0f64; harmonics];
        for i in 0..frames {
            let (i0, i1, l0, l1) = interpolation(down, i, samples);
            for h in 0..harmonics {
                sums[h] += (rad(i0, h) * l0 + rad(i1, h) * l1) as f64;
                phase[[i, h]] = (sums[h] as f32 * 2.0) * std::f32::consts::PI * scale as f32;
            }
        }
        let mut merged = vec![0.0f32; samples];
        merged.par_iter_mut().enumerate().for_each(|(t, out)| {
            let (i0, i1, l0, l1) = interpolation(step, t, frames);
            let voiced = if f0_up[t] > VOICED_THRESHOLD {
                1.0f32
            } else {
                0.0
            };
            let amplitude = voiced * VOICED_NOISE + (1.0 - voiced) * HARMONIC_AMPLITUDE / 3.0;
            let mut sum = self.merge_bias;
            for h in 0..harmonics {
                // As PyTorch's vectorised kernel rounds it: the first product
                // fused into the sum.
                let p = phase[[i0, h]].mul_add(l0, phase[[i1, h]] * l1);
                let sine = p.sin() * HARMONIC_AMPLITUDE;
                sum += self.merge[h] * (sine * voiced + amplitude * noise[[t, h]]);
            }
            *out = sum.tanh();
        });
        merged
    }

    fn forward(
        &self,
        x: ArrayView2<f32>,
        style: ArrayView1<f32>,
        f0: &[f32],
        noise: ArrayView2<f32>,
    ) -> Vec<f32> {
        let source = self.source(f0, noise);
        let (magnitude, phase) = stft_magnitude_phase(&source, self.n_fft, self.hop);
        let har = concatenate(Axis(1), &[magnitude.view(), phase.view()]).expect("same frames");

        let mut x = x.to_owned();
        let stages = self.ups.len();
        for i in 0..stages {
            leaky_relu(&mut x, 0.1);
            let from_source =
                self.noise_res[i].forward(self.noise_convs[i].forward(har.view()).view(), style);
            x = self.ups[i].forward(x.view());
            if i + 1 == stages {
                // ReflectionPad1d((1, 0)).
                let first = x.slice(s![1..2, ..]).to_owned();
                x = concatenate(Axis(0), &[first.view(), x.view()]).expect("same channels");
            }
            add_assign(&mut x, from_source.view());
            let blocks = &self.resblocks[i * self.kernels..(i + 1) * self.kernels];
            let mut sum = blocks[0].forward(x.view(), style);
            for block in &blocks[1..] {
                add_assign(&mut sum, block.forward(x.view(), style).view());
            }
            sum.par_mapv_inplace(|v| v / self.kernels as f32);
            x = sum;
        }
        leaky_relu(&mut x, 0.01);
        let x = self.conv_post.forward(x.view());
        let bins = self.n_fft / 2 + 1;
        let magnitude = x.slice(s![.., ..bins]).mapv(f32::exp);
        let phase = x.slice(s![.., bins..]).mapv(f32::sin);
        istft(magnitude.view(), phase.view(), self.n_fft, self.hop)
    }
}

/// `F.interpolate(mode="linear", align_corners=False)`'s two source indices
/// and weights for output `index`, with `ratio` input steps per output step.
fn interpolation(ratio: f32, index: usize, len: usize) -> (usize, usize, f32, f32) {
    let src = (ratio * (index as f32 + 0.5) - 0.5).max(0.0);
    let i0 = (src.floor() as usize).min(len - 1);
    let l1 = (src - i0 as f32).clamp(0.0, 1.0);
    let i1 = if i0 < len - 1 { i0 + 1 } else { i0 };
    (i0, i1, 1.0 - l1, l1)
}

pub struct Decoder {
    pub(super) encode: AdainResBlk1d,
    pub(super) decode: Vec<AdainResBlk1d>,
    pub(super) f0_conv: Conv1d,
    pub(super) n_conv: Conv1d,
    pub(super) asr_res: Conv1d,
    pub(super) generator: Generator,
}

impl Decoder {
    pub fn load(weights: &ModelWeights, prefix: &str, config: &IstftnetConfig) -> Result<Self> {
        let decode = (0..)
            .map(|i| format!("{prefix}decode.{i}"))
            .take_while(|b| weights.contains(&format!("{b}.norm1.fc.weight")))
            .map(|b| AdainResBlk1d::load(weights, &b))
            .collect::<Result<Vec<_>>>()?;
        ensure!(!decode.is_empty(), "no decode blocks under {prefix}");
        Ok(Self {
            encode: AdainResBlk1d::load(weights, &format!("{prefix}encode"))?,
            decode,
            f0_conv: Conv1d::load(weights, &format!("{prefix}F0_conv"), 2, 1, 1)?,
            n_conv: Conv1d::load(weights, &format!("{prefix}N_conv"), 2, 1, 1)?,
            asr_res: Conv1d::load(weights, &format!("{prefix}asr_res.0"), 1, 0, 1)?,
            generator: Generator::load(weights, &format!("{prefix}generator."), config)?,
        })
    }

    /// Samples of noise per F0 value the decoder is given, for each harmonic.
    pub fn noise_shape(&self, f0_len: usize) -> (usize, usize) {
        (
            f0_len * self.generator.upsample_scale,
            self.generator.harmonics(),
        )
    }

    /// `asr` is `[frames, channels]`; `f0` and `energy` two values per frame.
    pub fn forward(
        &self,
        asr: ArrayView2<f32>,
        f0: &[f32],
        energy: &[f32],
        style: ArrayView1<f32>,
        noise: ArrayView2<f32>,
    ) -> Vec<f32> {
        let column = |v: &[f32]| Array2::from_shape_vec((v.len(), 1), v.to_vec()).expect("column");
        let f0_down = self.f0_conv.forward(column(f0).view());
        let n_down = self.n_conv.forward(column(energy).view());
        let x = concatenate(Axis(1), &[asr.view(), f0_down.view(), n_down.view()])
            .expect("same frames");
        let mut x = self.encode.forward(x.view(), style);
        let asr_res = self.asr_res.forward(asr);
        let mut residual = true;
        for block in &self.decode {
            if residual {
                x = concatenate(
                    Axis(1),
                    &[x.view(), asr_res.view(), f0_down.view(), n_down.view()],
                )
                .expect("same frames");
            }
            x = block.forward(x.view(), style);
            if block.upsamples() {
                residual = false;
            }
        }
        self.generator.forward(x.view(), style, f0, noise)
    }
}
