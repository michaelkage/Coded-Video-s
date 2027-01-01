use anyhow::{bail, Context, Result};
use rustfft::{num_complex::Complex, FftPlanner};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioEnvelope { pub fps: u32, pub bass: Vec<f32>, pub mid: Vec<f32>, pub treble: Vec<f32> }

pub fn generate_procedural_wav(path: &Path, duration: f32, sample_rate: u32) -> Result<()> {
    anyhow::ensure!(duration > 0.0 && duration <= 3600.0, "invalid procedural audio duration");
    anyhow::ensure!(sample_rate >= 8000 && sample_rate <= 192000, "invalid sample rate");
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let spec = hound::WavSpec { channels: 2, sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut writer = hound::WavWriter::create(path, spec)?;
    let total = (duration * sample_rate as f32) as usize;
    for i in 0..total {
        let t = i as f32 / sample_rate as f32;
        let beat = (std::f32::consts::TAU * 1.65 * t).sin().max(0.0).powi(5);
        let strike_age = (t - 6.15).max(0.0);
        let strike = if t >= 6.15 { (-strike_age * 5.0).exp() * (std::f32::consts::TAU * 930.0 * strike_age).sin() } else { 0.0 };
        let hum = (std::f32::consts::TAU * 54.0 * t).sin() * 0.12;
        let sub = (std::f32::consts::TAU * 39.0 * t).sin() * beat * 0.42;
        let sample = (hum + sub + strike * 0.55).clamp(-0.95, 0.95);
        let pcm = (sample * i16::MAX as f32) as i16;
        writer.write_sample(pcm)?;
        writer.write_sample(pcm)?;
    }
    writer.finalize()?;
    Ok(())
}

pub fn analyze_wav(path: &Path, fps: u32) -> Result<AudioEnvelope> {
    let mut reader = hound::WavReader::open(path).with_context(|| format!("opening WAV {}", path.display()))?;
    let spec = reader.spec();
    anyhow::ensure!(spec.channels > 0 && spec.sample_rate > 0, "invalid WAV format");
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().map(|s| s.map_err(anyhow::Error::from)).collect::<Result<_>>()?,
        hound::SampleFormat::Int => {
            let max = (1u64 << (spec.bits_per_sample.saturating_sub(1) as u32).min(31)) as f32;
            reader.samples::<i32>().map(|s| s.map(|v| v as f32 / max).map_err(anyhow::Error::from)).collect::<Result<_>>()?
        }
    };
    let mono: Vec<f32> = samples.chunks(spec.channels as usize).map(|c| c.iter().copied().sum::<f32>() / c.len() as f32).collect();
    let hop = (spec.sample_rate / fps.max(1)).max(1) as usize;
    let size = 1024usize;
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(size);
    let mut out = AudioEnvelope { fps, bass: Vec::new(), mid: Vec::new(), treble: Vec::new() };
    for chunk in mono.chunks(hop) {
        let mut buffer = vec![Complex { re: 0.0, im: 0.0 }; size];
        for (i, sample) in chunk.iter().take(size).enumerate() {
            let window = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / size as f32).cos();
            buffer[i].re = *sample * window;
        }
        fft.process(&mut buffer);
        let mut bands = [0.0f32; 3]; let mut counts = [0usize; 3];
        for (i, bin) in buffer.iter().take(size / 2).enumerate() {
            let band = if i < 12 { 0 } else if i < 96 { 1 } else { 2 };
            bands[band] += bin.norm(); counts[band] += 1;
        }
        for i in 0..3 { bands[i] = (bands[i] / counts[i].max(1) as f32 / 12.0).clamp(0.0, 1.0); }
        out.bass.push(bands[0]); out.mid.push(bands[1]); out.treble.push(bands[2]);
    }
    Ok(out)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn download_audio(url: &str, destination: &Path) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) { bail!("audio URL must use HTTP(S)"); }
    let response = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(45)).build()?.get(url).send()?.error_for_status()?;
    let bytes = response.bytes()?;
    if bytes.len() > 100 * 1024 * 1024 { bail!("audio download exceeds 100 MiB limit"); }
    if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
    fs::write(destination, &bytes)?;
    Ok(())
}
