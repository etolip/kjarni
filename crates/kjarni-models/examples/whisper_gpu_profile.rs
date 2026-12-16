//! Where Whisper's time goes on the GPU: the audio front end, the encoder
//! kernel by kernel, and a 30-second window decoded with timestamps.
//!
//! ```text
//! cargo run --release -p kjarni-models --features kjarni-transformers/profiling \
//!     --example whisper_gpu_profile -- whisper-small speech.mp3
//! ```

use std::time::Instant;

use kjarni_models::models::whisper::{
    AudioChunk, WHISPER_CHUNK_SAMPLES, WhisperModel, WhisperTranscriberConfig,
};
use kjarni_transformers::audio::{AudioLoaderConfig, compute_mel_spectrogram, load_audio};
use kjarni_transformers::cpu::encoder::CpuEncoderOps;
use kjarni_transformers::models::ModelType;
use kjarni_transformers::traits::Device;
use kjarni_transformers::{LanguageModel, WgpuContext};

fn report(name: &str, totals: Vec<(String, f64, usize)>, wall: f64) {
    let sum: f64 = totals.iter().map(|t| t.1).sum();
    println!("== {name}: wall {wall:.1} ms, timed GPU {sum:.1} ms");
    for (label, ms, n) in totals.iter().take(20) {
        println!(
            "{ms:>8.1} ms {:>5.1}% {n:>5}x  {label}",
            100.0 * ms / sum.max(1e-9)
        );
    }
}

fn flush(ctx: &WgpuContext) {
    let mut enc = ctx.device.create_command_encoder(&Default::default());
    ctx.profiler.process_results(&mut enc);
    ctx.queue.submit(Some(enc.finish()));
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let name = args.get(1).map_or("whisper-small", String::as_str);
    let file = args.get(2).expect("a recording");
    let model_type = ModelType::from_cli_name(name).expect("a Whisper model");
    let ctx = WgpuContext::new().await?;
    let model =
        WhisperModel::from_registry(model_type, None, Device::Wgpu, Some(ctx.clone()), None)
            .await?;

    let audio = load_audio(file, &AudioLoaderConfig::default())?;
    let n = audio.samples.len().min(WHISPER_CHUNK_SAMPLES);
    let mut samples = audio.samples[..n].to_vec();
    samples.resize(WHISPER_CHUNK_SAMPLES, 0.0);
    let chunk = AudioChunk {
        samples,
        start_secs: 0.0,
        duration_secs: n as f32 / 16_000.0,
    };
    let mel = compute_mel_spectrogram(&chunk.samples, &model.expected_mel_config())?;

    // Warm-up, its timings dropped.
    let encoded = model.encode_mel(&mel)?;
    flush(&ctx);
    ctx.profiler.totals(&ctx).await;

    let batch = mel.clone().insert_axis(ndarray::Axis(0));
    let t = Instant::now();
    for _ in 0..3 {
        CpuEncoderOps::embed_audio(&model, &batch)?;
    }
    println!(
        "== front end on the CPU: {:.1} ms",
        t.elapsed().as_secs_f64() * 1e3 / 3.0
    );

    let t = Instant::now();
    let encoded2 = model.encode_mel(&mel)?;
    let wall = t.elapsed().as_secs_f64() * 1e3;
    flush(&ctx);
    report(
        "encode (front end included)",
        ctx.profiler.totals(&ctx).await,
        wall,
    );
    assert_eq!(encoded.dim(), encoded2.dim());

    let config = WhisperTranscriberConfig {
        language: Some("en".into()),
        timestamps: true,
        ..Default::default()
    };
    model.decode_chunk(&encoded, &config, &chunk, None)?;
    flush(&ctx);
    ctx.profiler.totals(&ctx).await;
    let t = Instant::now();
    let out = model.decode_chunk(&encoded, &config, &chunk, None)?;
    let wall = t.elapsed().as_secs_f64() * 1e3;
    flush(&ctx);
    let tokens = model
        .tokenizer()
        .encode(out.text.as_str(), false)
        .map_or(0, |e| e.len());
    report(
        &format!("decode, about {tokens} text tokens"),
        ctx.profiler.totals(&ctx).await,
        wall,
    );
    println!("text: {}", out.text.trim());

    // Few enough steps that the profiler times every pass of them.
    let short = WhisperTranscriberConfig {
        max_tokens_per_chunk: 3,
        ..config
    };
    let t = Instant::now();
    model.decode_chunk(&encoded, &short, &chunk, None)?;
    let wall = t.elapsed().as_secs_f64() * 1e3;
    flush(&ctx);
    report(
        "decode, 4 prompt tokens and 3 more, every pass timed",
        ctx.profiler.totals(&ctx).await,
        wall,
    );
    Ok(())
}
