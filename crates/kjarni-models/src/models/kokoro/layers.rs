//! The layers Kokoro is built from, on `[time, channels]` arrays.

use anyhow::{Context, Result, ensure};
use kjarni_transformers::{linear_layer::LinearLayer, weights::ModelWeights};
use ndarray::{Array1, Array2, Array3, ArrayView1, ArrayView2, Axis, s};
use rayon::prelude::*;

/// Input rows [`ConvTranspose1d::forward`] takes at once.
const CONV_ROWS: usize = 8192;

/// A convolution's weight, `[out, in / groups, kernel]` for a convolution
/// and `[in, out / groups, kernel]` for a transposed one. A layer under
/// `weight_norm` stores a direction `weight_v` and a magnitude `weight_g`
/// per slice of the first axis; the weight is `g * v / |v|`.
pub fn conv_weight(weights: &ModelWeights, name: &str) -> Result<Array3<f32>> {
    let plain = format!("{name}.weight");
    if weights.contains(&plain) {
        return weights
            .get_array3(&plain)
            .with_context(|| format!("loading {name}"));
    }
    let v = weights
        .get_array3(&format!("{name}.weight_v"))
        .with_context(|| format!("loading {name}"))?;
    let g = weights.get_array3(&format!("{name}.weight_g"))?;
    ensure!(
        g.shape() == [v.shape()[0], 1, 1],
        "{name}.weight_g is {:?} for weight_v {:?}",
        g.shape(),
        v.shape()
    );
    let mut w = v;
    for (mut slice, g) in w.axis_iter_mut(Axis(0)).zip(g.iter()) {
        let norm = slice
            .iter()
            .map(|&x| (x as f64) * (x as f64))
            .sum::<f64>()
            .sqrt();
        let scale = (*g as f64 / norm) as f32;
        slice.mapv_inplace(|x| x * scale);
    }
    Ok(w)
}

pub fn optional_bias(weights: &ModelWeights, name: &str) -> Result<Option<Array1<f32>>> {
    let bias = format!("{name}.bias");
    weights
        .contains(&bias)
        .then(|| weights.get_array1(&bias))
        .transpose()
}

/// `x · Wᵀ + b` for `x` in any memory layout.
pub fn matmul(layer: &LinearLayer, x: ArrayView2<f32>) -> Array2<f32> {
    layer.matmul(&x.as_standard_layout().view())
}

pub fn linear(weights: &ModelWeights, name: &str) -> Result<LinearLayer> {
    let w = weights
        .get_array2(&format!("{name}.weight"))
        .with_context(|| format!("loading {name}"))?;
    Ok(LinearLayer::new_f32(w, optional_bias(weights, name)?))
}

/// `c = a · bᵀ`, or `c += a · bᵀ`, on row-major slices: `a` is
/// `[m, k]`, `b` `[n, k]` and `c` `[m, n]`.
///
/// In the browser build this is Kjarni's SIMD128 kernel, several times faster
/// there than faer's; natively it is faer, multi-threaded.
#[cfg(target_arch = "wasm32")]
fn gemm_nt(c: &mut [f32], a: &[f32], b: &[f32], m: usize, k: usize, n: usize, add: bool) {
    let product = kjarni_transformers::cpu::ops::matmul::matmul_2d_cpu_f32(
        &ndarray::ArrayView2::from_shape((m, k), a).expect("a is [m, k]"),
        &ndarray::ArrayView2::from_shape((n, k), b).expect("b is [n, k]"),
    );
    let product = product.as_slice().expect("standard layout");
    if add {
        c.iter_mut().zip(product).for_each(|(c, p)| *c += p);
    } else {
        c.copy_from_slice(product);
    }
}

/// `c = a · bᵀ`, or `c += a · bᵀ`, on row-major slices: `a` is
/// `[m, k]`, `b` `[n, k]` and `c` `[m, n]`.
#[cfg(not(target_arch = "wasm32"))]
fn gemm_nt(c: &mut [f32], a: &[f32], b: &[f32], m: usize, k: usize, n: usize, add: bool) {
    faer::linalg::matmul::matmul(
        faer::MatMut::from_row_major_slice_mut(c, m, n),
        if add {
            faer::Accum::Add
        } else {
            faer::Accum::Replace
        },
        faer::MatRef::from_row_major_slice(a, m, k),
        faer::MatRef::from_row_major_slice(b, n, k).transpose(),
        1.0f32,
        kjarni_transformers::utils::faer_par(),
    );
}

fn add_bias(out: &mut Array2<f32>, bias: &Array1<f32>) {
    out.axis_iter_mut(Axis(0))
        .into_par_iter()
        .for_each(|mut row| row += bias);
}

/// `nn.Conv1d` with zero padding. With a stride of one it is a matrix
/// product per tap, over the input shifted by the tap, summed into the
/// output; that needs no copy of the input per tap, and runs faster than
/// one product over patches. With a larger stride it is that one product.
pub struct Conv1d {
    /// `[kernel, out, in]`.
    pub(super) taps: Array3<f32>,
    /// `[out, kernel * in]`, a patch being `kernel` input rows side by side,
    /// for a stride above one.
    pub(super) patches: Option<Array2<f32>>,
    pub(super) bias: Option<Array1<f32>>,
    pub(super) in_channels: usize,
    pub(super) out_channels: usize,
    pub(super) kernel: usize,
    pub(super) stride: usize,
    pub(super) padding: usize,
    pub(super) dilation: usize,
}

impl Conv1d {
    pub fn new(
        weight: Array3<f32>,
        bias: Option<Array1<f32>>,
        stride: usize,
        padding: usize,
        dilation: usize,
    ) -> Self {
        let (out_channels, in_channels, kernel) = weight.dim();
        let taps = weight
            .view()
            .permuted_axes([2, 0, 1])
            .as_standard_layout()
            .to_owned();
        let patches = (stride > 1).then(|| {
            weight
                .permuted_axes([0, 2, 1])
                .as_standard_layout()
                .into_shape_with_order((out_channels, kernel * in_channels))
                .expect("contiguous weight")
                .to_owned()
        });
        Self {
            taps,
            patches,
            bias,
            in_channels,
            out_channels,
            kernel,
            stride,
            padding,
            dilation,
        }
    }

    pub fn load(
        weights: &ModelWeights,
        name: &str,
        stride: usize,
        padding: usize,
        dilation: usize,
    ) -> Result<Self> {
        Ok(Self::new(
            conv_weight(weights, name)?,
            optional_bias(weights, name)?,
            stride,
            padding,
            dilation,
        ))
    }

    pub fn in_channels(&self) -> usize {
        self.in_channels
    }

    pub fn out_channels(&self) -> usize {
        self.out_channels
    }

    /// `[time, in]` to `[time', out]`.
    pub fn forward(&self, x: ArrayView2<f32>) -> Array2<f32> {
        let (len, channels) = x.dim();
        assert_eq!(channels, self.in_channels, "convolution input channels");
        let span = self.dilation * (self.kernel - 1) + 1;
        let out_len = (len + 2 * self.padding).saturating_sub(span) / self.stride + 1;
        let mut out = Array2::<f32>::zeros((out_len, self.out_channels));
        let padded;
        let x = if self.padding == 0 {
            x.as_standard_layout()
        } else {
            let mut p = Array2::<f32>::zeros((len + 2 * self.padding, channels));
            p.slice_mut(s![self.padding..self.padding + len, ..])
                .assign(&x);
            padded = p;
            padded.view().into()
        };
        let x = x.as_slice().expect("standard layout");
        let o = out.as_slice_mut().expect("standard layout");
        match &self.patches {
            None => {
                for j in 0..self.kernel {
                    let first = j * self.dilation * channels;
                    gemm_nt(
                        o,
                        &x[first..first + out_len * channels],
                        self.taps
                            .index_axis(Axis(0), j)
                            .to_slice()
                            .expect("standard layout"),
                        out_len,
                        channels,
                        self.out_channels,
                        j > 0,
                    );
                }
            }
            Some(weight) => {
                let width = self.kernel * channels;
                let mut patches = Array2::<f32>::zeros((out_len, width));
                patches
                    .as_slice_mut()
                    .expect("standard layout")
                    .par_chunks_mut(width)
                    .enumerate()
                    .for_each(|(r, patch)| {
                        for j in 0..self.kernel {
                            let t = r * self.stride + j * self.dilation;
                            patch[j * channels..(j + 1) * channels]
                                .copy_from_slice(&x[t * channels..(t + 1) * channels]);
                        }
                    });
                gemm_nt(
                    o,
                    patches.as_slice().expect("standard layout"),
                    weight.as_slice().expect("standard layout"),
                    out_len,
                    width,
                    self.out_channels,
                    false,
                );
            }
        }
        if let Some(b) = &self.bias {
            add_bias(&mut out, b);
        }
        out
    }
}

/// `nn.ConvTranspose1d` with `groups=1`.
pub struct ConvTranspose1d {
    /// `[kernel * out, in]`: row `j * out + o` is tap `j` of output `o`.
    pub(super) matrix: Array2<f32>,
    pub(super) bias: Option<Array1<f32>>,
    pub(super) out_channels: usize,
    pub(super) kernel: usize,
    pub(super) stride: usize,
    pub(super) padding: usize,
}

impl ConvTranspose1d {
    pub fn load(weights: &ModelWeights, name: &str, stride: usize, padding: usize) -> Result<Self> {
        let w = conv_weight(weights, name)?;
        let (in_channels, out_channels, kernel) = w.dim();
        let matrix = w
            .permuted_axes([2, 1, 0])
            .as_standard_layout()
            .into_shape_with_order((kernel * out_channels, in_channels))?
            .to_owned();
        Ok(Self {
            matrix,
            bias: optional_bias(weights, name)?,
            out_channels,
            kernel,
            stride,
            padding,
        })
    }

    /// `[time, in]` to `[(time - 1) * stride - 2 * padding + kernel, out]`.
    pub fn forward(&self, x: ArrayView2<f32>) -> Array2<f32> {
        let (len, channels) = x.dim();
        let x = x.as_standard_layout();
        let x = x.as_slice().expect("standard layout");
        let (k, s_, p, c) = (self.kernel, self.stride, self.padding, self.out_channels);
        let out_len = (len - 1) * s_ + k - 2 * p;
        let mut out = Array2::<f32>::zeros((out_len, c));
        // Input rows a chunk at a time; each output row sums the taps that
        // land on it from the chunk's rows.
        for start in (0..len).step_by(CONV_ROWS) {
            let end = (start + CONV_ROWS).min(len);
            let mut taps = Array2::<f32>::zeros((end - start, k * c));
            gemm_nt(
                taps.as_slice_mut().expect("standard layout"),
                &x[start * channels..end * channels],
                self.matrix.as_slice().expect("standard layout"),
                end - start,
                channels,
                k * c,
                false,
            );
            let first = (start * s_).saturating_sub(p);
            let last = ((end - 1) * s_ + k).saturating_sub(p).min(out_len);
            out.slice_mut(s![first..last, ..])
                .axis_iter_mut(Axis(0))
                .into_par_iter()
                .enumerate()
                .for_each(|(i, mut row)| {
                    let tau = first + i + p;
                    let lo = (tau + 1).saturating_sub(k).div_ceil(s_).max(start);
                    let hi = (tau / s_ + 1).min(end);
                    for t in lo..hi {
                        let j = tau - t * s_;
                        row += &taps.slice(s![t - start, j * c..(j + 1) * c]);
                    }
                });
        }
        if let Some(b) = &self.bias {
            add_bias(&mut out, b);
        }
        out
    }
}

/// `nn.ConvTranspose1d` with one group per channel.
pub struct DepthwiseConvTranspose1d {
    /// `[channels, kernel]`.
    pub(super) weight: Array2<f32>,
    pub(super) bias: Array1<f32>,
    pub(super) stride: usize,
    pub(super) padding: usize,
    pub(super) output_padding: usize,
}

impl DepthwiseConvTranspose1d {
    pub fn load(
        weights: &ModelWeights,
        name: &str,
        stride: usize,
        padding: usize,
        output_padding: usize,
    ) -> Result<Self> {
        let w = conv_weight(weights, name)?;
        let (channels, one, kernel) = w.dim();
        ensure!(one == 1, "{name} is {:?}, not depthwise", w.shape());
        Ok(Self {
            weight: w.into_shape_with_order((channels, kernel))?,
            bias: weights.get_array1(&format!("{name}.bias"))?,
            stride,
            padding,
            output_padding,
        })
    }

    pub fn forward(&self, x: ArrayView2<f32>) -> Array2<f32> {
        let (len, channels) = x.dim();
        let k = self.weight.ncols();
        let (s_, p) = (self.stride, self.padding);
        let out_len = (len - 1) * s_ + k + self.output_padding - 2 * p;
        let mut out = Array2::<f32>::zeros((out_len, channels));
        out.axis_iter_mut(Axis(0))
            .into_par_iter()
            .enumerate()
            .for_each(|(i, mut row)| {
                let tau = i + p;
                let lo = (tau + 1).saturating_sub(k).div_ceil(s_);
                let hi = (tau / s_ + 1).min(len);
                for c in 0..channels {
                    let mut sum = 0.0f32;
                    for t in lo..hi {
                        sum += x[[t, c]] * self.weight[[c, tau - t * s_]];
                    }
                    row[c] = sum + self.bias[c];
                }
            });
        out
    }
}

/// One direction of an `nn.LSTM` layer, gates in PyTorch's order: input,
/// forget, cell, output.
struct LstmDirection {
    input: LinearLayer,
    /// `[hidden, 4 * hidden]`, `weight_hh` transposed.
    recurrent: Array2<f32>,
    recurrent_bias: Array1<f32>,
    hidden: usize,
}

impl LstmDirection {
    fn load(weights: &ModelWeights, name: &str, suffix: &str) -> Result<Self> {
        let w_ih = weights.get_array2(&format!("{name}.weight_ih_l0{suffix}"))?;
        let w_hh = weights.get_array2(&format!("{name}.weight_hh_l0{suffix}"))?;
        let b_ih = weights.get_array1(&format!("{name}.bias_ih_l0{suffix}"))?;
        let b_hh = weights.get_array1(&format!("{name}.bias_hh_l0{suffix}"))?;
        let hidden = w_hh.ncols();
        ensure!(
            w_hh.nrows() == 4 * hidden && w_ih.nrows() == 4 * hidden,
            "{name}: weight_hh {:?}, weight_ih {:?}",
            w_hh.shape(),
            w_ih.shape()
        );
        Ok(Self {
            input: LinearLayer::new_f32(w_ih, b_ih),
            recurrent: w_hh.t().as_standard_layout().to_owned(),
            recurrent_bias: b_hh,
            hidden,
        })
    }

    fn forward(&self, x: ArrayView2<f32>, reverse: bool) -> Array2<f32> {
        let len = x.nrows();
        let hd = self.hidden;
        let from_input = matmul(&self.input, x);
        let mut out = Array2::<f32>::zeros((len, hd));
        let mut h = Array1::<f32>::zeros(hd);
        let mut c = Array1::<f32>::zeros(hd);
        for step in 0..len {
            let t = if reverse { len - 1 - step } else { step };
            let gates = h.dot(&self.recurrent) + &self.recurrent_bias + from_input.row(t);
            for i in 0..hd {
                let input = sigmoid(gates[i]);
                let forget = sigmoid(gates[hd + i]);
                let cell = gates[2 * hd + i].tanh();
                let output = sigmoid(gates[3 * hd + i]);
                c[i] = forget * c[i] + input * cell;
                h[i] = output * c[i].tanh();
            }
            out.row_mut(t).assign(&h);
        }
        out
    }
}

/// A bidirectional single-layer `nn.LSTM(batch_first=True)`.
pub struct BiLstm {
    forward: LstmDirection,
    backward: LstmDirection,
}

impl BiLstm {
    pub fn load(weights: &ModelWeights, name: &str) -> Result<Self> {
        Ok(Self {
            forward: LstmDirection::load(weights, name, "")
                .with_context(|| format!("loading {name}"))?,
            backward: LstmDirection::load(weights, name, "_reverse")
                .with_context(|| format!("loading {name}"))?,
        })
    }

    /// `[time, in]` to `[time, 2 * hidden]`, the forward direction first.
    pub fn forward(&self, x: ArrayView2<f32>) -> Array2<f32> {
        let (f, b) = rayon::join(
            || self.forward.forward(x, false),
            || self.backward.forward(x, true),
        );
        ndarray::concatenate(Axis(1), &[f.view(), b.view()]).expect("same length")
    }
}

pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

pub fn leaky_relu(x: &mut Array2<f32>, slope: f32) {
    x.par_mapv_inplace(|v| if v > 0.0 { v } else { v * slope });
}

/// Each row normalised over its channels, without a learned scale.
fn layer_norm_rows(x: &mut Array2<f32>, eps: f32) {
    x.axis_iter_mut(Axis(0))
        .into_par_iter()
        .for_each(|mut row| {
            let n = row.len() as f64;
            let mean = row.iter().map(|&v| v as f64).sum::<f64>() / n;
            let var = row.iter().map(|&v| (v as f64 - mean).powi(2)).sum::<f64>() / n;
            let rstd = (1.0 / (var + eps as f64).sqrt()) as f32;
            let mean = mean as f32;
            row.mapv_inplace(|v| (v - mean) * rstd);
        });
}

/// A linear layer from the style vector to a scale and shift per channel.
#[derive(Clone)]
pub(super) struct StyleAffine {
    fc: LinearLayer,
}

impl StyleAffine {
    fn load(weights: &ModelWeights, name: &str) -> Result<Self> {
        Ok(Self {
            fc: linear(weights, &format!("{name}.fc"))?,
        })
    }

    /// Channels it scales and shifts.
    #[cfg(any(not(target_arch = "wasm32"), feature = "wasm-gpu"))]
    pub(super) fn channels(&self) -> usize {
        self.fc.out_features() / 2
    }

    /// `(1 + gamma)` and `beta`.
    pub(super) fn scale_shift(&self, style: ArrayView1<f32>) -> (Array1<f32>, Array1<f32>) {
        let h = matmul(&self.fc, style.insert_axis(Axis(0)))
            .row(0)
            .to_owned();
        let c = h.len() / 2;
        (
            h.slice(s![..c]).mapv(|g| 1.0 + g),
            h.slice(s![c..]).to_owned(),
        )
    }
}

/// StyleTTS 2's `AdaLayerNorm`: layer norm over channels, scaled and shifted
/// by the style.
pub struct AdaLayerNorm {
    affine: StyleAffine,
}

impl AdaLayerNorm {
    pub fn load(weights: &ModelWeights, name: &str) -> Result<Self> {
        Ok(Self {
            affine: StyleAffine::load(weights, name)?,
        })
    }

    pub fn forward(&self, x: &mut Array2<f32>, style: ArrayView1<f32>) {
        let (scale, shift) = self.affine.scale_shift(style);
        layer_norm_rows(x, 1e-5);
        x.axis_iter_mut(Axis(0))
            .into_par_iter()
            .for_each(|mut row| {
                for ((v, a), b) in row.iter_mut().zip(&scale).zip(&shift) {
                    *v = a * *v + b;
                }
            });
    }
}

/// StyleTTS 2's `AdaIN1d`: instance norm over time, scaled and shifted by
/// the style. Kokoro's checkpoint has no weights for the instance norm's own
/// affine, so it stays at one and zero.
pub struct AdaIn1d {
    pub(super) affine: StyleAffine,
}

impl AdaIn1d {
    pub fn load(weights: &ModelWeights, name: &str) -> Result<Self> {
        Ok(Self {
            affine: StyleAffine::load(weights, name)?,
        })
    }

    pub fn forward(&self, x: ArrayView2<f32>, style: ArrayView1<f32>) -> Array2<f32> {
        self.forward_then(x, style, |v, _| v)
    }

    /// [`Self::forward`] with Snake after it, `x + sin(alpha * x)^2 / alpha`
    /// with `alpha` per channel, in the same pass.
    pub fn forward_snake(
        &self,
        x: ArrayView2<f32>,
        style: ArrayView1<f32>,
        alpha: &Array1<f32>,
    ) -> Array2<f32> {
        self.forward_then(x, style, |v, c| {
            let a = alpha[c];
            let s = (a * v).sin();
            v + (1.0 / a) * (s * s)
        })
    }

    fn forward_then(
        &self,
        x: ArrayView2<f32>,
        style: ArrayView1<f32>,
        then: impl Fn(f32, usize) -> f32 + Sync,
    ) -> Array2<f32> {
        let (len, channels) = x.dim();
        let x = x.as_standard_layout();
        let (scale, shift) = self.affine.scale_shift(style);
        // Mean, then variance about it, per channel, in f64 over blocks of
        // rows.
        let column_sums = |f: &(dyn Fn(f32, usize) -> f64 + Sync)| -> Vec<f64> {
            x.axis_chunks_iter(Axis(0), 1024)
                .into_par_iter()
                .map(|rows| {
                    let mut sums = vec![0.0f64; channels];
                    for row in rows.rows() {
                        for (c, (sum, &v)) in sums.iter_mut().zip(row).enumerate() {
                            *sum += f(v, c);
                        }
                    }
                    sums
                })
                .reduce(
                    || vec![0.0f64; channels],
                    |mut a, b| {
                        a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
                        a
                    },
                )
        };
        let n = len as f64;
        let mean: Vec<f64> = column_sums(&|v, _| v as f64)
            .iter()
            .map(|s| s / n)
            .collect();
        let var: Vec<f64> = column_sums(&|v, c| (v as f64 - mean[c]).powi(2))
            .iter()
            .map(|s| s / n)
            .collect();
        let mean: Vec<f32> = mean.iter().map(|&m| m as f32).collect();
        let invstd: Vec<f32> = var
            .iter()
            .map(|v| (1.0 / (v + 1e-5).sqrt()) as f32)
            .collect();
        let mut out = Array2::<f32>::zeros((len, channels));
        out.axis_iter_mut(Axis(0))
            .into_par_iter()
            .zip(x.axis_iter(Axis(0)))
            .for_each(|(mut o, i)| {
                for c in 0..channels {
                    o[c] = then(scale[c] * ((i[c] - mean[c]) * invstd[c]) + shift[c], c);
                }
            });
        out
    }
}

/// `a += b`, in parallel.
pub fn add_assign(a: &mut Array2<f32>, b: ArrayView2<f32>) {
    ndarray::Zip::from(a).and(b).par_for_each(|a, &b| *a += b);
}

/// Each row repeated `factor` times: `F.interpolate(mode="nearest")` by an
/// integer factor.
pub fn repeat_rows(x: ArrayView2<f32>, factor: usize) -> Array2<f32> {
    let (len, channels) = x.dim();
    let mut out = Array2::<f32>::zeros((len * factor, channels));
    for (t, row) in x.axis_iter(Axis(0)).enumerate() {
        for r in 0..factor {
            out.row_mut(t * factor + r).assign(&row);
        }
    }
    out
}
