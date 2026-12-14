//! The decoder on the GPU, the same computation as [`Decoder::forward`].
//!
//! Everything from the first residual block to the vocoder's last
//! convolution runs on the GPU in one submission: convolutions as gathered
//! patches times their weights, transposed convolutions as a product then an
//! overlap-add, and AdaIN as a two-pass mean and variance per channel. The
//! parts that are small or sequential stay on the CPU: the convolutions of
//! F0 and energy at frame rate, the harmonic source and its STFT before, and
//! the inverse STFT after.

use std::sync::Arc;

use anyhow::{Result, ensure};
use kjarni_transformers::{
    WgpuContext,
    audio::{istft, stft_magnitude_phase},
    gpu::{ComputeKernel, GpuEncoder, GpuFrameContext, GpuTensor, GpuTensorPool},
    gpu_ops::primitives::linear::GpuLinearLayer,
};
use ndarray::{Array1, Array2, ArrayView1, ArrayView2, Axis, concatenate, s};

use super::decoder::{AdaInResBlock1, AdainResBlk1d, Decoder, Generator};
use super::layers::{AdaIn1d, Conv1d, ConvTranspose1d, DepthwiseConvTranspose1d, StyleAffine};

/// Rows per block in the first pass of the instance norm's statistics.
const NORM_ROWS: usize = 128;

/// The most floats a convolution's patches take at once, 64 MB: WebGPU
/// guarantees 128 MB per binding, and the vocoder's last stage needs about
/// 27 MB of patches per second of speech.
const MAX_PATCH_FLOATS: usize = 16 << 20;

struct Kernels {
    patches: ComputeKernel,
    fold: ComputeKernel,
    depthwise_up: ComputeKernel,
    norm_partial: ComputeKernel,
    norm_finish: ComputeKernel,
    norm_apply: ComputeKernel,
    pointwise: ComputeKernel,
    place: ComputeKernel,
}

impl Kernels {
    fn new(device: &wgpu::Device) -> Self {
        let k = |label, shader, read_only: &[bool]| {
            ComputeKernel::new(device, label, shader, read_only)
        };
        Self {
            patches: k(
                "Kokoro conv patches",
                wgpu::include_wgsl!("gpu/patches.wgsl"),
                &[true, false],
            ),
            fold: k(
                "Kokoro overlap-add",
                wgpu::include_wgsl!("gpu/fold.wgsl"),
                &[true, true, false],
            ),
            depthwise_up: k(
                "Kokoro depthwise upsample",
                wgpu::include_wgsl!("gpu/depthwise_up.wgsl"),
                &[true, true, true, false],
            ),
            norm_partial: k(
                "Kokoro norm partial",
                wgpu::include_wgsl!("gpu/norm_partial.wgsl"),
                &[true, false],
            ),
            norm_finish: k(
                "Kokoro norm finish",
                wgpu::include_wgsl!("gpu/norm_finish.wgsl"),
                &[true, false],
            ),
            norm_apply: k(
                "Kokoro AdaIN",
                wgpu::include_wgsl!("gpu/norm_apply.wgsl"),
                &[true, true, true, true, false],
            ),
            pointwise: k(
                "Kokoro pointwise",
                wgpu::include_wgsl!("gpu/pointwise.wgsl"),
                &[false, true],
            ),
            place: k(
                "Kokoro place",
                wgpu::include_wgsl!("gpu/place.wgsl"),
                &[true, false],
            ),
        }
    }
}

fn upload1(context: &Arc<WgpuContext>, v: &Array1<f32>) -> Result<GpuTensor> {
    GpuTensor::from_ndarray(context, v)
}

fn upload2(context: &Arc<WgpuContext>, v: ArrayView2<f32>) -> Result<GpuTensor> {
    GpuTensor::from_ndarray(context, &v.as_standard_layout().to_owned())
}

/// A [`Conv1d`]: weight `[out, kernel * in]`, a row being the taps side by
/// side, as the patches lay them out.
struct Conv {
    weight: GpuTensor,
    bias: GpuTensor,
    in_channels: usize,
    out_channels: usize,
    kernel: usize,
    stride: usize,
    padding: usize,
    dilation: usize,
}

/// A [`ConvTranspose1d`]: weight `[kernel * out, in]`.
struct ConvT {
    weight: GpuTensor,
    bias: GpuTensor,
    out_channels: usize,
    kernel: usize,
    stride: usize,
    padding: usize,
}

struct DepthwiseUp {
    weight: GpuTensor,
    bias: GpuTensor,
    kernel: usize,
    stride: usize,
    padding: usize,
    output_padding: usize,
}

/// An [`AdaIn1d`]: where its scale and shift sit in the styles buffer.
struct Norm {
    offset: usize,
    channels: usize,
}

struct Block {
    norm1: Norm,
    norm2: Norm,
    pool: Option<DepthwiseUp>,
    conv1: Conv,
    conv2: Conv,
    shortcut: Option<Conv>,
}

struct ResLayer {
    adain1: Norm,
    alpha1: GpuTensor,
    conv1: Conv,
    adain2: Norm,
    alpha2: GpuTensor,
    conv2: Conv,
}

struct ResBlock {
    layers: Vec<ResLayer>,
}

struct Gen {
    ups: Vec<ConvT>,
    noise_convs: Vec<Conv>,
    noise_res: Vec<ResBlock>,
    resblocks: Vec<ResBlock>,
    kernels: usize,
    conv_post: Conv,
}

/// Builds the GPU mirror of the CPU decoder, collecting each AdaIN's style
/// projection in the order the styles buffer lays them out.
struct Builder<'a> {
    context: &'a Arc<WgpuContext>,
    affines: Vec<StyleAffine>,
    styles_len: usize,
}

impl Builder<'_> {
    fn conv(&self, c: &Conv1d) -> Result<Conv> {
        let (kernel, out, inp) = c.taps.dim();
        let weight = c
            .taps
            .view()
            .permuted_axes([1, 0, 2])
            .as_standard_layout()
            .into_shape_with_order((out, kernel * inp))?
            .to_owned();
        let bias = c.bias.clone().unwrap_or_else(|| Array1::zeros(out));
        Ok(Conv {
            weight: upload2(self.context, weight.view())?,
            bias: upload1(self.context, &bias)?,
            in_channels: inp,
            out_channels: out,
            kernel,
            stride: c.stride,
            padding: c.padding,
            dilation: c.dilation,
        })
    }

    fn conv_t(&self, c: &ConvTranspose1d) -> Result<ConvT> {
        let bias = c
            .bias
            .clone()
            .unwrap_or_else(|| Array1::zeros(c.out_channels));
        Ok(ConvT {
            weight: upload2(self.context, c.matrix.view())?,
            bias: upload1(self.context, &bias)?,
            out_channels: c.out_channels,
            kernel: c.kernel,
            stride: c.stride,
            padding: c.padding,
        })
    }

    fn depthwise(&self, c: &DepthwiseConvTranspose1d) -> Result<DepthwiseUp> {
        Ok(DepthwiseUp {
            weight: upload2(self.context, c.weight.view())?,
            bias: upload1(self.context, &c.bias)?,
            kernel: c.weight.ncols(),
            stride: c.stride,
            padding: c.padding,
            output_padding: c.output_padding,
        })
    }

    fn norm(&mut self, n: &AdaIn1d) -> Norm {
        let channels = n.affine.channels();
        let offset = self.styles_len;
        self.styles_len += 2 * channels;
        self.affines.push(n.affine.clone());
        Norm { offset, channels }
    }

    fn block(&mut self, b: &AdainResBlk1d) -> Result<Block> {
        Ok(Block {
            norm1: self.norm(&b.norm1),
            norm2: self.norm(&b.norm2),
            pool: b.pool.as_ref().map(|p| self.depthwise(p)).transpose()?,
            conv1: self.conv(&b.conv1)?,
            conv2: self.conv(&b.conv2)?,
            shortcut: b.shortcut.as_ref().map(|c| self.conv(c)).transpose()?,
        })
    }

    fn res_block(&mut self, b: &AdaInResBlock1) -> Result<ResBlock> {
        let layers = b
            .layers
            .iter()
            .map(|l| {
                Ok(ResLayer {
                    adain1: self.norm(&l.adain1),
                    alpha1: upload1(self.context, &l.alpha1)?,
                    conv1: self.conv(&l.conv1)?,
                    adain2: self.norm(&l.adain2),
                    alpha2: upload1(self.context, &l.alpha2)?,
                    conv2: self.conv(&l.conv2)?,
                })
            })
            .collect::<Result<_>>()?;
        Ok(ResBlock { layers })
    }

    fn generator(&mut self, g: &Generator) -> Result<Gen> {
        Ok(Gen {
            ups: g
                .ups
                .iter()
                .map(|u| self.conv_t(u))
                .collect::<Result<_>>()?,
            noise_convs: g
                .noise_convs
                .iter()
                .map(|c| self.conv(c))
                .collect::<Result<_>>()?,
            noise_res: g
                .noise_res
                .iter()
                .map(|b| self.res_block(b))
                .collect::<Result<_>>()?,
            resblocks: g
                .resblocks
                .iter()
                .map(|b| self.res_block(b))
                .collect::<Result<_>>()?,
            kernels: g.kernels,
            conv_post: self.conv(&g.conv_post)?,
        })
    }
}

/// Kokoro's decoder with its weights on the GPU. Built from the CPU
/// [`Decoder`], which still runs the steps before and after.
pub struct GpuDecoder {
    context: Arc<WgpuContext>,
    linear: GpuLinearLayer,
    kernels: Kernels,
    encode: Block,
    decode: Vec<Block>,
    generator: Gen,
    affines: Vec<StyleAffine>,
    styles_len: usize,
    /// Bound where a kernel's input goes unread.
    unused: GpuTensor,
    /// [`MAX_PATCH_FLOATS`], lowered in tests to reach the split path.
    patch_floats: usize,
}

/// One decode's command encoder and its temporary tensors.
struct Pass<'a> {
    cmd: &'a mut GpuEncoder,
    pool: &'a mut GpuTensorPool,
    styles: &'a GpuTensor,
}

impl GpuDecoder {
    pub fn new(context: &Arc<WgpuContext>, decoder: &Decoder) -> Result<Self> {
        let mut b = Builder {
            context,
            affines: Vec::new(),
            styles_len: 0,
        };
        let encode = b.block(&decoder.encode)?;
        let decode = decoder
            .decode
            .iter()
            .map(|d| b.block(d))
            .collect::<Result<_>>()?;
        let generator = b.generator(&decoder.generator)?;
        Ok(Self {
            context: context.clone(),
            linear: GpuLinearLayer::new(context),
            kernels: Kernels::new(&context.device),
            encode,
            decode,
            generator,
            affines: b.affines,
            styles_len: b.styles_len,
            unused: upload1(context, &Array1::zeros(1))?,
            patch_floats: MAX_PATCH_FLOATS,
        })
    }

    /// Caps a convolution's patches at `floats`.
    #[cfg(test)]
    pub(super) fn set_patch_floats(&mut self, floats: usize) {
        self.patch_floats = floats;
    }

    /// [`Decoder::forward`]: `asr` is `[frames, channels]`; `f0` and
    /// `energy` two values per frame.
    pub async fn forward(
        &self,
        decoder: &Decoder,
        asr: ArrayView2<'_, f32>,
        f0: &[f32],
        energy: &[f32],
        style: ArrayView1<'_, f32>,
        noise: ArrayView2<'_, f32>,
    ) -> Result<Vec<f32>> {
        ensure!(
            f0.len() == 2 * asr.nrows() && energy.len() == f0.len(),
            "{} frames with {} F0 and {} energy values",
            asr.nrows(),
            f0.len(),
            energy.len()
        );
        let column = |v: &[f32]| Array2::from_shape_vec((v.len(), 1), v.to_vec()).expect("column");
        let f0_down = decoder.f0_conv.forward(column(f0).view());
        let n_down = decoder.n_conv.forward(column(energy).view());
        let x = concatenate(Axis(1), &[asr.view(), f0_down.view(), n_down.view()])?;
        let asr_res = decoder.asr_res.forward(asr);
        let residual = concatenate(Axis(1), &[asr_res.view(), f0_down.view(), n_down.view()])?;

        let g = &decoder.generator;
        let source = g.source(f0, noise);
        let (magnitude, phase) = stft_magnitude_phase(&source, g.n_fft, g.hop);
        let har = concatenate(Axis(1), &[magnitude.view(), phase.view()])?;

        let mut styles = Vec::with_capacity(self.styles_len);
        for affine in &self.affines {
            let (scale, shift) = affine.scale_shift(style);
            styles.extend(scale);
            styles.extend(shift);
        }

        let ctx = &self.context;
        let x = upload2(ctx, x.view())?;
        let residual = upload2(ctx, residual.view())?;
        let har = upload2(ctx, har.view())?;
        let styles = upload1(ctx, &Array1::from_vec(styles))?;

        let pool = ctx.get_inference_pool();
        let guard = pool.lock().await;
        let mut frame = GpuFrameContext::new(ctx, guard);
        let (cmd, pool) = frame.resources();
        let mut pass = Pass {
            cmd,
            pool,
            styles: &styles,
        };

        let mut x = self.block(&mut pass, &self.encode, &x);
        let mut with_residual = true;
        for block in &self.decode {
            if with_residual {
                x = self.concat(&mut pass, &x, &residual);
            }
            let checkpoint = pass.pool.checkpoint();
            x = self.block(&mut pass, block, &x);
            pass.pool.release_since(&checkpoint, &[&x]);
            if block.pool.is_some() {
                with_residual = false;
            }
        }
        let out = self.generator(&mut pass, &x, &har);
        frame.finish();

        let out = out.to_ndarray_2d::<f32>().await?;
        let bins = g.n_fft / 2 + 1;
        let magnitude = out.slice(s![.., ..bins]).mapv(f32::exp);
        let phase = out.slice(s![.., bins..]).mapv(f32::sin);
        Ok(istft(magnitude.view(), phase.view(), g.n_fft, g.hop))
    }

    fn dispatch(
        &self,
        pass: &mut Pass<'_>,
        kernel: &ComputeKernel,
        info: &[u32; 8],
        tensors: &[&GpuTensor],
        threads: usize,
    ) {
        kernel.encode(
            &self.context,
            pass.cmd,
            &self.context.uniform_buffer(info),
            tensors,
            threads,
            256,
        );
    }

    fn rows_cols(t: &GpuTensor) -> (usize, usize) {
        let shape = t.shape();
        (shape[0], shape[1])
    }

    /// `[a, b]` along the channels.
    fn concat(&self, pass: &mut Pass<'_>, a: &GpuTensor, b: &GpuTensor) -> GpuTensor {
        let (rows, ac) = Self::rows_cols(a);
        let (_, bc) = Self::rows_cols(b);
        let out = pass.pool.get(vec![rows, ac + bc]);
        self.place(pass, a, &out, rows, 0, 0, 0, 1);
        self.place(pass, b, &out, rows, ac, 0, 0, 1);
        out
    }

    /// See `gpu/place.wgsl`.
    #[allow(clippy::too_many_arguments)]
    fn place(
        &self,
        pass: &mut Pass<'_>,
        src: &GpuTensor,
        dst: &GpuTensor,
        rows: usize,
        col: usize,
        dst_row: usize,
        src_row: usize,
        repeat: usize,
    ) {
        let (_, src_cols) = Self::rows_cols(src);
        let (_, dst_cols) = Self::rows_cols(dst);
        let info = [
            rows as u32,
            src_cols as u32,
            dst_cols as u32,
            col as u32,
            dst_row as u32,
            src_row as u32,
            repeat as u32,
            0,
        ];
        self.dispatch(
            pass,
            &self.kernels.place,
            &info,
            &[src, dst],
            rows * src_cols,
        );
    }

    /// `a = (a + b) * mul / div`.
    fn add_into(&self, pass: &mut Pass<'_>, a: &GpuTensor, b: &GpuTensor, mul: f32, div: f32) {
        let (rows, cols) = Self::rows_cols(a);
        let info = [
            rows as u32,
            cols as u32,
            0,
            0,
            mul.to_bits(),
            div.to_bits(),
            0,
            0,
        ];
        self.dispatch(pass, &self.kernels.pointwise, &info, &[a, b], rows * cols);
    }

    fn leaky_relu(&self, pass: &mut Pass<'_>, a: &GpuTensor, slope: f32) {
        let (rows, cols) = Self::rows_cols(a);
        let info = [rows as u32, cols as u32, 1, 0, 0, 0, slope.to_bits(), 0];
        self.dispatch(
            pass,
            &self.kernels.pointwise,
            &info,
            &[a, &self.unused],
            rows * cols,
        );
    }

    fn add_bias(&self, pass: &mut Pass<'_>, a: &GpuTensor, bias: &GpuTensor) {
        let (rows, cols) = Self::rows_cols(a);
        let info = [rows as u32, cols as u32, 2, 0, 0, 0, 0, 0];
        self.dispatch(
            pass,
            &self.kernels.pointwise,
            &info,
            &[a, bias],
            rows * cols,
        );
    }

    fn conv(&self, pass: &mut Pass<'_>, c: &Conv, x: &GpuTensor) -> GpuTensor {
        let (len, channels) = Self::rows_cols(x);
        debug_assert_eq!(channels, c.in_channels);
        let span = c.dilation * (c.kernel - 1) + 1;
        let out_len = (len + 2 * c.padding).saturating_sub(span) / c.stride + 1;
        let out = pass.pool.get(vec![out_len, c.out_channels]);
        if c.kernel == 1 && c.stride == 1 && c.padding == 0 {
            self.linear.encode(pass.cmd, x, &c.weight, &out);
        } else {
            // Rows at a time, so the patches stay within a binding.
            let width = c.kernel * channels;
            let step = (self.patch_floats / width).clamp(1, out_len);
            for first in (0..out_len).step_by(step) {
                let rows = step.min(out_len - first);
                let patches = pass.pool.get(vec![rows, width]);
                let info = [
                    len as u32,
                    channels as u32,
                    c.kernel as u32,
                    c.stride as u32,
                    c.padding as u32,
                    c.dilation as u32,
                    rows as u32,
                    first as u32,
                ];
                self.dispatch(
                    pass,
                    &self.kernels.patches,
                    &info,
                    &[x, &patches],
                    rows * width,
                );
                if rows == out_len {
                    self.linear.encode(pass.cmd, &patches, &c.weight, &out);
                } else {
                    let part = pass.pool.get(vec![rows, c.out_channels]);
                    self.linear.encode(pass.cmd, &patches, &c.weight, &part);
                    self.place(pass, &part, &out, rows, 0, first, 0, 1);
                }
            }
        }
        self.add_bias(pass, &out, &c.bias);
        out
    }

    fn conv_t(&self, pass: &mut Pass<'_>, c: &ConvT, x: &GpuTensor) -> GpuTensor {
        let (len, _) = Self::rows_cols(x);
        let out_len = (len - 1) * c.stride + c.kernel - 2 * c.padding;
        let taps = pass.pool.get(vec![len, c.kernel * c.out_channels]);
        self.linear.encode(pass.cmd, x, &c.weight, &taps);
        let out = pass.pool.get(vec![out_len, c.out_channels]);
        let info = [
            len as u32,
            c.kernel as u32,
            c.stride as u32,
            c.padding as u32,
            c.out_channels as u32,
            out_len as u32,
            0,
            0,
        ];
        self.dispatch(
            pass,
            &self.kernels.fold,
            &info,
            &[&taps, &c.bias, &out],
            out_len * c.out_channels,
        );
        out
    }

    fn depthwise_up(&self, pass: &mut Pass<'_>, c: &DepthwiseUp, x: &GpuTensor) -> GpuTensor {
        let (len, channels) = Self::rows_cols(x);
        let out_len = (len - 1) * c.stride + c.kernel + c.output_padding - 2 * c.padding;
        let out = pass.pool.get(vec![out_len, channels]);
        let info = [
            len as u32,
            c.kernel as u32,
            c.stride as u32,
            c.padding as u32,
            channels as u32,
            out_len as u32,
            0,
            0,
        ];
        self.dispatch(
            pass,
            &self.kernels.depthwise_up,
            &info,
            &[x, &c.weight, &c.bias, &out],
            out_len * channels,
        );
        out
    }

    /// AdaIN, then a leaky ReLU (`Some(slope)`), Snake (`alpha`), or
    /// nothing.
    fn norm(
        &self,
        pass: &mut Pass<'_>,
        n: &Norm,
        x: &GpuTensor,
        slope: Option<f32>,
        alpha: Option<&GpuTensor>,
    ) -> GpuTensor {
        let (len, channels) = Self::rows_cols(x);
        debug_assert_eq!(channels, n.channels);
        let blocks = len.div_ceil(NORM_ROWS);
        let partial = pass.pool.get(vec![blocks, channels, 2]);
        let stats = pass.pool.get(vec![channels, 2]);
        let info = [len as u32, channels as u32, NORM_ROWS as u32, blocks as u32];
        let uniforms = self.context.uniform_buffer(&info);
        self.kernels.norm_partial.encode_workgroups(
            &self.context,
            pass.cmd,
            &uniforms,
            &[x, &partial],
            [channels.div_ceil(64) as u32, blocks as u32, 1],
        );
        self.kernels.norm_finish.encode(
            &self.context,
            pass.cmd,
            &uniforms,
            &[&partial, &stats],
            channels,
            64,
        );
        let out = pass.pool.get(vec![len, channels]);
        let (mode, slope) = match (slope, alpha) {
            (Some(s), _) => (1, s),
            (None, Some(_)) => (2, 0.0),
            (None, None) => (0, 0.0),
        };
        let info = [
            len as u32,
            channels as u32,
            n.offset as u32,
            mode,
            slope.to_bits(),
            0,
            0,
            0,
        ];
        let alpha = alpha.unwrap_or(&self.unused);
        let styles = pass.styles;
        self.dispatch(
            pass,
            &self.kernels.norm_apply,
            &info,
            &[x, &stats, styles, alpha, &out],
            len * channels,
        );
        out
    }

    /// [`AdainResBlk1d::forward`].
    fn block(&self, pass: &mut Pass<'_>, b: &Block, x: &GpuTensor) -> GpuTensor {
        let mut h = self.norm(pass, &b.norm1, x, Some(0.2), None);
        if let Some(up) = &b.pool {
            h = self.depthwise_up(pass, up, &h);
        }
        let h = self.conv(pass, &b.conv1, &h);
        let h = self.norm(pass, &b.norm2, &h, Some(0.2), None);
        let h = self.conv(pass, &b.conv2, &h);
        let x = if b.pool.is_some() {
            let (rows, cols) = Self::rows_cols(x);
            let up = pass.pool.get(vec![2 * rows, cols]);
            self.place(pass, x, &up, 2 * rows, 0, 0, 0, 2);
            up
        } else {
            x.clone()
        };
        let shortcut = match &b.shortcut {
            Some(c) => self.conv(pass, c, &x),
            None => x,
        };
        self.add_into(pass, &h, &shortcut, 0.5f32.sqrt(), 1.0);
        h
    }

    /// `AdaINResBlock1::forward`, into a new tensor.
    fn res_block(&self, pass: &mut Pass<'_>, b: &ResBlock, x: &GpuTensor) -> GpuTensor {
        let (rows, cols) = Self::rows_cols(x);
        let acc = pass.pool.get(vec![rows, cols]);
        self.place(pass, x, &acc, rows, 0, 0, 0, 1);
        for l in &b.layers {
            let checkpoint = pass.pool.checkpoint();
            let h = self.norm(pass, &l.adain1, &acc, None, Some(&l.alpha1));
            let h = self.conv(pass, &l.conv1, &h);
            let h = self.norm(pass, &l.adain2, &h, None, Some(&l.alpha2));
            let h = self.conv(pass, &l.conv2, &h);
            self.add_into(pass, &acc, &h, 1.0, 1.0);
            pass.pool.release_since(&checkpoint, &[&acc]);
        }
        acc
    }

    /// `Generator::forward` up to the inverse STFT's input.
    fn generator(&self, pass: &mut Pass<'_>, x: &GpuTensor, har: &GpuTensor) -> GpuTensor {
        let g = &self.generator;
        let stages = g.ups.len();
        let mut x = x.clone();
        for i in 0..stages {
            let checkpoint = pass.pool.checkpoint();
            self.leaky_relu(pass, &x, 0.1);
            let from_source = self.conv(pass, &g.noise_convs[i], har);
            let from_source = self.res_block(pass, &g.noise_res[i], &from_source);
            let mut up = self.conv_t(pass, &g.ups[i], &x);
            if i + 1 == stages {
                // ReflectionPad1d((1, 0)).
                let (rows, cols) = Self::rows_cols(&up);
                let padded = pass.pool.get(vec![rows + 1, cols]);
                self.place(pass, &up, &padded, rows, 0, 1, 0, 1);
                self.place(pass, &up, &padded, 1, 0, 0, 1, 1);
                up = padded;
            }
            self.add_into(pass, &up, &from_source, 1.0, 1.0);
            let blocks = &g.resblocks[i * g.kernels..(i + 1) * g.kernels];
            let sum = self.res_block(pass, &blocks[0], &up);
            for (j, block) in blocks.iter().enumerate().skip(1) {
                let h = self.res_block(pass, block, &up);
                let div = if j + 1 == blocks.len() {
                    g.kernels as f32
                } else {
                    1.0
                };
                self.add_into(pass, &sum, &h, 1.0, div);
            }
            pass.pool.release_since(&checkpoint, &[&sum]);
            x = sum;
        }
        self.leaky_relu(pass, &x, 0.01);
        self.conv(pass, &g.conv_post, &x)
    }
}
