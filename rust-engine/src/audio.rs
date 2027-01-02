use anyhow::{Context, Result};
use rustfft::{num_complex::Complex, FftPlanner};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
use crate::scene::Shot;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioEnvelope {
    pub fps: u32,
    pub bass: Vec<f32>,
    pub mid: Vec<f32>,
    pub treble: Vec<f32>,
    #[serde(default)] pub beats: Vec<f32>,
    #[serde(default)] pub rms: Vec<f32>,
    #[serde(default)] pub voice_activity: Vec<f32>,
}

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
        writer.write_sample(pcm)?; writer.write_sample(pcm)?;
    }
    writer.finalize()?; Ok(())
}

pub fn analyze_wav(path: &Path, fps: u32) -> Result<AudioEnvelope> {
    anyhow::ensure!(fps > 0 && fps <= 240, "analysis FPS must be 1..=240");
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
    let hop = (spec.sample_rate / fps).max(1) as usize;
    let size = 2048usize;
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(size);
    let mut raw = Vec::<[f32;3]>::new();
    let mut rms = Vec::<f32>::new();
    let mut voice_raw = Vec::<f32>::new();
    let mut flux = Vec::<f32>::new();
    let mut previous = vec![0.0f32; size / 2];
    let hann: Vec<f32> = (0..size).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / size as f32).cos()).collect();
    let mut buffer = vec![Complex { re: 0.0, im: 0.0 }; size];
    for start in (0..mono.len()).step_by(hop) {
        let end = (start + size).min(mono.len());
        let window_samples = &mono[start..end];
        buffer.fill(Complex { re: 0.0, im: 0.0 });
        let mut square = 0.0f32;
        let mut crossings = 0usize;
        for (i, sample) in window_samples.iter().enumerate() {
            buffer[i].re = *sample * hann[i];
            square += sample * sample;
            if i > 0 && ((*sample >= 0.0) != (window_samples[i - 1] >= 0.0)) { crossings += 1; }
        }
        let frame_rms = (square / window_samples.len().max(1) as f32).sqrt();
        rms.push(frame_rms);
        let zcr = crossings as f32 / window_samples.len().saturating_sub(1).max(1) as f32;
        fft.process(&mut buffer);
        let mut bands = [0.0f32;3];
        let mut counts = [0usize;3];
        let mut positive_flux = 0.0f32;
        let mut speech_sum = 0.0f32;
        let mut speech_log_sum = 0.0f32;
        let bin_hz = spec.sample_rate as f32 / size as f32;
        let speech_start = (85.0 / bin_hz).floor() as usize;
        let speech_end = (4000.0 / bin_hz).ceil() as usize;
        let mut speech_bins = 0usize;
        for (i, bin) in buffer.iter().take(size/2).enumerate() {
            let magnitude = bin.norm() / size as f32;
            let band = if i < 18 { 0 } else if i < 180 { 1 } else { 2 };
            bands[band] += magnitude;
            counts[band] += 1;
            let weighted = (magnitude - previous[i]).max(0.0);
            positive_flux += weighted;
            previous[i] = magnitude;
            if i >= speech_start && i < speech_end {
                let safe = magnitude.max(1e-9);
                speech_sum += safe;
                speech_log_sum += safe.ln();
                speech_bins += 1;
            }
        }
        for i in 0..3 { bands[i] /= counts[i].max(1) as f32; }
        let speech_mean = speech_sum / speech_bins.max(1) as f32;
        let flatness = if speech_bins > 0 { (speech_log_sum / speech_bins as f32).exp() / speech_mean.max(1e-9) } else { 1.0 };
        let harmonicity = (1.0 - flatness).clamp(0.0, 1.0);
        let speech_band = (speech_mean * 120.0).sqrt().clamp(0.0, 1.0);
        let speech_zcr = (1.0 - ((zcr - 0.085).abs() / 0.17)).clamp(0.0, 1.0);
        voice_raw.push(frame_rms * speech_band * (0.35 + harmonicity * 0.65) * speech_zcr);
        raw.push(bands);
        flux.push(positive_flux);
    }
    let mut maxima=[1e-6f32;3];
    for row in &raw { for b in 0..3 { maxima[b]=maxima[b].max(row[b]); } }
    let bands:Vec<[f32;3]>=raw.iter().map(|r|[0,1,2].map(|i|(r[i]/maxima[i]).sqrt().clamp(0.0,1.0))).collect();
    let mut beat_hits=vec![false;flux.len()];
    let mut last_beat:Option<usize>=None;
    for i in 2..flux.len().saturating_sub(1) {
        let from=i.saturating_sub(30);
        let history=&flux[from..i];
        let mean=history.iter().sum::<f32>()/history.len().max(1) as f32;
        let variance=history.iter().map(|v| (v-mean)*(v-mean)).sum::<f32>()/history.len().max(1) as f32;
        let threshold=(mean*1.35).max(mean+variance.sqrt()*0.65);
        let peak=flux[i]>=flux[i-1] && flux[i]>flux[i+1];
        let refractory=(fps as usize/3).max(1);
        if peak && flux[i]>threshold && flux[i]>1e-5 && last_beat.map(|p|i-p>=refractory).unwrap_or(true) {
            beat_hits[i]=true;
            last_beat=Some(i);
        }
    }
    let mut beats=vec![0.0f32;flux.len()];
    let decay=(fps as f32*0.18).max(1.0);
    let mut most_recent=None;
    for i in 0..beats.len(){if beat_hits[i]{most_recent=Some(i);}if let Some(hit)=most_recent{let age=i-hit;if age as f32<=decay{beats[i]=(-(age as f32)/decay).exp();}}}
    let rms_max=rms.iter().copied().fold(1e-6f32,f32::max);
    let rms=rms.into_iter().map(|v|(v/rms_max).sqrt().clamp(0.0,1.0)).collect();
    let voice_max=voice_raw.iter().copied().fold(1e-6f32,f32::max);
    let mut voice_activity=Vec::with_capacity(voice_raw.len());
    let mut voice_state=0.0f32;
    for value in voice_raw {
        let target=(value/voice_max).sqrt().clamp(0.0,1.0);
        let coefficient=if target>voice_state {0.48} else {0.16};
        voice_state += (target-voice_state)*coefficient;
        voice_activity.push(voice_state.clamp(0.0,1.0));
    }
    let mut out=AudioEnvelope{fps,bass:Vec::with_capacity(bands.len()),mid:Vec::with_capacity(bands.len()),treble:Vec::with_capacity(bands.len()),beats,rms,voice_activity};
    for row in bands {out.bass.push(row[0]);out.mid.push(row[1]);out.treble.push(row[2]);}
    Ok(out)
}

pub fn generate_cinematic_bed(path:&Path,duration:f32,sample_rate:u32,impact_times:&[f32])->Result<()> {
    anyhow::ensure!(duration>0.0&&duration<=3600.0,"invalid sound-bed duration");anyhow::ensure!((8000..=192000).contains(&sample_rate),"invalid sound-bed sample rate");
    if let Some(parent)=path.parent(){fs::create_dir_all(parent)?;}let spec=hound::WavSpec{channels:2,sample_rate,bits_per_sample:16,sample_format:hound::SampleFormat::Int};let mut writer=hound::WavWriter::create(path,spec)?;let total=(duration*sample_rate as f32) as usize;let mut state=0x9e3779b9u32;
    for i in 0..total{let t=i as f32/sample_rate as f32;state^=state<<13;state^=state>>17;state^=state<<5;let noise=(state as f32/u32::MAX as f32)*2.0-1.0;let drone=((std::f32::consts::TAU*42.0*t).sin()*0.62+(std::f32::consts::TAU*55.0*t).sin()*0.38)*0.045;let pulse=(std::f32::consts::TAU*1.2*t).sin().max(0.0).powi(8)*0.025;let mut sweep=0.0;let mut impact=0.0;let mut whoosh=0.0;
      for(index,at)in impact_times.iter().enumerate(){let lead=t-(*at-0.72);if(0.0..=0.72).contains(&lead){let p=lead/0.72;let env=p*p*(1.0-p)*0.12;sweep+=((std::f32::consts::TAU*(95.0+520.0*p)*lead).sin()*0.55+noise*0.45)*env;}let age=t-*at;if(0.0..=0.62).contains(&age){let decay=(-age*8.5).exp();impact+=(std::f32::consts::TAU*(47.0+index as f32*3.0)*age).sin()*decay*0.30+(std::f32::consts::TAU*(1250.0+index as f32*71.0)*age).sin()*(-age*24.0).exp()*0.11+noise*(-age*17.0).exp()*0.10;}let wa=t-(*at-0.16);if(0.0..=0.32).contains(&wa){whoosh+=noise*(wa/0.32).sin().max(0.0)*(-wa*3.0).exp()*0.09;}}
      let tension_break=if t>=duration*0.39&&t<duration*0.46{0.0}else{1.0};
      let sample=((drone+pulse+sweep+impact+whoosh+noise*0.003)*tension_break).clamp(-0.92,0.92);writer.write_sample((sample*0.98*i16::MAX as f32)as i16)?;writer.write_sample((sample*(0.94+0.04*(t*0.17).sin())*i16::MAX as f32)as i16)?;
    }writer.finalize()?;Ok(())
}


pub fn generate_shot_cues(path:&Path,duration:f32,sample_rate:u32,shots:&[Shot])->Result<()> {
    anyhow::ensure!(duration>0.0&&duration<=3600.0,"invalid shot-cue duration");
    anyhow::ensure!((8000..=192000).contains(&sample_rate),"invalid shot-cue sample rate");
    if let Some(parent)=path.parent(){fs::create_dir_all(parent)?;}
    let spec=hound::WavSpec{channels:2,sample_rate,bits_per_sample:16,sample_format:hound::SampleFormat::Int};
    let mut writer=hound::WavWriter::create(path,spec)?;
    let total=(duration*sample_rate as f32) as usize;
    let events:Vec<(f32,bool,f32)>=shots.iter().enumerate().map(|(i,s)|(s.start,s.impact_frame,if s.transition=="cut"{0.35}else{0.48+((i%3)as f32)*0.06})).collect();
    let mut noise_state=0x6d2b79f5u32;
    for i in 0..total {
        let t=i as f32/sample_rate as f32;
        noise_state^=noise_state<<13;noise_state^=noise_state>>17;noise_state^=noise_state<<5;
        let noise=(noise_state as f32/u32::MAX as f32)*2.0-1.0;
        let mut left=0.0f32;let mut right=0.0f32;
        for (index,(at,impact,lead)) in events.iter().enumerate() {
            let age=t-*at;let pre=t-(*at-*lead);
            if (0.0..=*lead).contains(&pre) {
                let p=pre/lead.max(0.001);
                let env=(p*std::f32::consts::PI).sin().max(0.0)*(-p*1.15).exp()*0.13;
                let sweep=(std::f32::consts::TAU*(105.0+1250.0*p)*pre).sin()*0.62+noise*0.38;
                let whoosh=sweep*env;
                left+=whoosh*(0.76+0.24*(index as f32*0.71).sin());
                right+=whoosh*(0.76+0.24*(index as f32*0.71).cos());
            }
            if *impact&&(0.0..=0.58).contains(&age) {
                let low=(-age*7.2).exp()*(std::f32::consts::TAU*48.0*age).sin()*0.28;
                let crack=(-age*29.0).exp()*(std::f32::consts::TAU*(980.0+index as f32*93.0)*age).sin()*0.15;
                let tail=noise*(-age*13.0).exp()*0.055;
                let hit=low+crack+tail;left+=hit*0.94;right+=hit*0.88;
            }
        }
        writer.write_sample((left.clamp(-0.92,0.92)*i16::MAX as f32)as i16)?;
        writer.write_sample((right.clamp(-0.92,0.92)*i16::MAX as f32)as i16)?;
    }
    writer.finalize()?;Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn download_audio(url:&str,destination:&Path)->Result<()> {
    if !(url.starts_with("https://")||url.starts_with("http://")) { anyhow::bail!("audio URL must use HTTP(S)"); }
    let response=reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(45)).build()?.get(url).send()?.error_for_status()?;
    let bytes=response.bytes()?;anyhow::ensure!(bytes.len()<=100*1024*1024,"audio download exceeds 100 MiB limit");
    if let Some(parent)=destination.parent(){fs::create_dir_all(parent)?;}fs::write(destination,&bytes)?;Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cinematic_bed_is_valid_and_contains_audio(){let path=std::env::temp_dir().join(format!("coded-video-bed-{}.wav",std::process::id()));generate_cinematic_bed(&path,1.0,48000,&[0.2,0.65]).unwrap();let mut reader=hound::WavReader::open(&path).unwrap();assert_eq!(reader.spec().sample_rate,48000);assert_eq!(reader.duration(),48000);assert!(reader.samples::<i16>().take(1000).any(|v|v.unwrap()!=0));let _=fs::remove_file(path);}
    #[test]
    fn analysis_returns_aligned_finite_envelopes() {
        let path=std::env::temp_dir().join(format!("coded-video-audio-test-{}.wav",std::process::id()));
        generate_procedural_wav(&path,2.0,48000).unwrap();
        let e=analyze_wav(&path,60).unwrap();
        assert!(!e.bass.is_empty());assert_eq!(e.bass.len(),e.mid.len());assert_eq!(e.mid.len(),e.treble.len());assert_eq!(e.bass.len(),e.beats.len());assert_eq!(e.bass.len(),e.rms.len());assert_eq!(e.bass.len(),e.voice_activity.len());
        assert!(e.bass.iter().chain(&e.mid).chain(&e.treble).chain(&e.beats).chain(&e.rms).chain(&e.voice_activity).all(|v|v.is_finite()&&(0.0..=1.0).contains(v)));
        let _=fs::remove_file(path);
    }
}
