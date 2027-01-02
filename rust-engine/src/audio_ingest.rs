use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use std::{fs, path::Path, process::Command};
use crate::captions::Caption;

fn api_key() -> Result<String> { let key = std::env::var("ELEVENLABS_API_KEY").context("ELEVENLABS_API_KEY is not configured")?; anyhow::ensure!(!key.trim().is_empty(), "ELEVENLABS_API_KEY is empty"); Ok(key) }

pub fn generate_voiceover(text: &str, voice_id: &str, audio_path: &Path, captions_path: &Path) -> Result<()> {
    anyhow::ensure!(!text.trim().is_empty(), "voiceover text is empty");
    let key = api_key()?;
    let voice = if voice_id.trim().is_empty() { "JBFqnCBsd6RMkjVDRZzb" } else { voice_id };
    let cache_key = stable_hash(&format!("tts|{voice}|{text}"));
    let cache_file = audio_path.with_extension("cache");
    if audio_path.exists() && captions_path.exists() && fs::read_to_string(&cache_file).map(|v| v == cache_key).unwrap_or(false) { return Ok(()); }
    let url = format!("https://api.elevenlabs.io/v1/text-to-speech/{voice}/with-timestamps?output_format=mp3_44100_128");
    let client = reqwest::blocking::Client::builder().connect_timeout(std::time::Duration::from_secs(10)).timeout(std::time::Duration::from_secs(45)).build()?;
    let response: Value = client.post(url).header("xi-api-key", key)
        .json(&serde_json::json!({"text":text,"model_id":"eleven_multilingual_v2"})).send()?.error_for_status()?.json()?;
    let encoded = response.get("audio_base64").and_then(Value::as_str).context("ElevenLabs omitted audio_base64")?;
    let audio = STANDARD.decode(encoded).context("invalid ElevenLabs audio base64")?;
    anyhow::ensure!(!audio.is_empty() && audio.len() <= 100 * 1024 * 1024, "invalid or oversized generated audio");
    if let Some(parent) = audio_path.parent() { fs::create_dir_all(parent)?; }
    fs::write(audio_path, audio)?;
    let alignment = response.get("alignment").or_else(|| response.get("normalized_alignment")).context("ElevenLabs omitted character alignment")?;
    let chars = alignment.get("characters").and_then(Value::as_array).context("alignment characters missing")?;
    let starts = alignment.get("character_start_times_seconds").and_then(Value::as_array).context("alignment starts missing")?;
    let ends = alignment.get("character_end_times_seconds").and_then(Value::as_array).context("alignment ends missing")?;
    anyhow::ensure!(chars.len() == starts.len() && chars.len() == ends.len(), "alignment arrays have different lengths");
    let mut captions = Vec::<Caption>::new();
    let mut word = String::new(); let mut word_start = 0.0f32; let mut word_end = 0.0f32;
    for i in 0..chars.len() {
        let ch = chars[i].as_str().unwrap_or("");
        let start = starts[i].as_f64().unwrap_or(0.0) as f32;
        let end = ends[i].as_f64().unwrap_or(start as f64) as f32;
        anyhow::ensure!(start.is_finite() && end.is_finite() && start >= 0.0 && end >= start, "invalid ElevenLabs character timing at index {i}");
        if ch.chars().all(char::is_whitespace) {
            if !word.is_empty() { captions.push(Caption { start: word_start, end: word_end.max(word_start + 0.01), text: std::mem::take(&mut word) }); }
        } else {
            if word.is_empty() { word_start = start; }
            word.push_str(ch); word_end = end;
        }
    }
    if !word.is_empty() { captions.push(Caption { start: word_start, end: word_end.max(word_start + 0.01), text: word }); }
    if let Some(parent) = captions_path.parent() { fs::create_dir_all(parent)?; }
    fs::write(captions_path, serde_json::to_vec_pretty(&captions)?)?;
    fs::write(cache_file, cache_key)?;
    Ok(())
}

pub fn generate_sound_effect(prompt: &str, duration: f32, output: &Path) -> Result<()> {
    anyhow::ensure!(!prompt.trim().is_empty(), "sound-effect prompt is empty");
    anyhow::ensure!((0.5..=30.0).contains(&duration), "SFX duration must be 0.5–30 seconds");
    let key = api_key()?;
    let cache_key = stable_hash(&format!("sfx|{prompt}|{duration:.3}"));
    let cache_file = output.with_extension("cache");
    if output.exists() && fs::read_to_string(&cache_file).map(|v| v == cache_key).unwrap_or(false) { return Ok(()); }
    let client = reqwest::blocking::Client::builder().connect_timeout(std::time::Duration::from_secs(10)).timeout(std::time::Duration::from_secs(30)).build()?;
    let bytes = client.post("https://api.elevenlabs.io/v1/sound-generation").header("xi-api-key", key)
        .json(&serde_json::json!({"text":prompt,"duration_seconds":duration,"prompt_influence":0.35,"model_id":"eleven_text_to_sound_v3"}))
        .send()?.error_for_status()?.bytes()?;
    anyhow::ensure!(!bytes.is_empty() && bytes.len() <= 100 * 1024 * 1024, "invalid or oversized SFX response");
    if let Some(parent) = output.parent() { fs::create_dir_all(parent)?; }
    fs::write(output, &bytes)?;
    fs::write(cache_file, cache_key)?;
    Ok(())
}

pub fn download_media(url: &str, output: &Path) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) { bail!("media URL must use HTTP(S)"); }
    let response = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(60)).build()?.get(url).send()?.error_for_status()?;
    let bytes = response.bytes()?;
    anyhow::ensure!(!bytes.is_empty() && bytes.len() <= 100 * 1024 * 1024, "download empty or over 100 MiB");
    if let Some(parent) = output.parent() { fs::create_dir_all(parent)?; }
    fs::write(output, &bytes)?;
    Ok(())
}

pub fn convert_to_wav(input: &Path, output: &Path) -> Result<()> {
    if let Some(parent) = output.parent() { fs::create_dir_all(parent)?; }
    let status = Command::new("ffmpeg").args(["-y","-i"]).arg(input).args(["-vn","-ar","48000","-ac","2","-c:a","pcm_s16le"]).arg(output).status().context("FFmpeg is required to convert audio to WAV")?;
    anyhow::ensure!(status.success(), "FFmpeg audio conversion failed: {status}");
    Ok(())
}

pub fn transcribe_whisper(audio: &Path, captions_output: &Path) -> Result<()> {
    let prefix = captions_output.with_extension("");
    let status = Command::new("whisper-cli").arg("-f").arg(audio).arg("-osrt").arg("-of").arg(&prefix).status().context("whisper-cli is required for transcription")?;
    anyhow::ensure!(status.success(), "whisper-cli failed: {status}");
    let srt = prefix.with_extension("srt");
    let source = fs::read_to_string(&srt).with_context(|| format!("reading {}", srt.display()))?;
    let mut captions = Vec::new();
    for block in source.split("\n\n") {
        let mut lines = block.lines(); let mut timing = None;
        for line in lines.by_ref() { if line.contains("-->") { timing = Some(line); break; } }
        if let Some(line) = timing {
            let mut pair = line.split("-->");
            let start = parse_srt_time(pair.next().unwrap_or(""))?;
            let end = parse_srt_time(pair.next().unwrap_or(""))?;
            let text = lines.filter(|s| !s.trim().is_empty()).map(str::trim).collect::<Vec<_>>().join(" ");
            if !text.is_empty() && end > start { captions.push(Caption { start, end, text }); }
        }
    }
    anyhow::ensure!(!captions.is_empty(), "Whisper produced no timed caption segments");
    if let Some(parent) = captions_output.parent() { fs::create_dir_all(parent)?; }
    fs::write(captions_output, serde_json::to_vec_pretty(&captions)?)?;
    Ok(())
}
fn parse_srt_time(value: &str) -> Result<f32> {
    let value = value.trim().replace(',', ".");
    let p: Vec<&str> = value.split(':').collect();
    anyhow::ensure!(p.len() == 3, "invalid SRT timestamp: {value}");
    let h: f32 = p[0].parse()?; let m: f32 = p[1].parse()?; let s: f32 = p[2].parse()?;
    Ok(h * 3600.0 + m * 60.0 + s)
}

pub fn mix_cinematic_soundscape(voice:&Path,bed:&Path,output:&Path)->Result<()> {
    let filter="[1:a]volume=0.62[bed];[bed][0:a]sidechaincompress=threshold=0.025:ratio=8:attack=18:release=280[ducked];[0:a]volume=1.0[voice];[voice][ducked]amix=inputs=2:duration=first:dropout_transition=0,alimiter=limit=0.96[out]";
    let status=Command::new("ffmpeg").args(["-y","-i"]).arg(voice).arg("-i").arg(bed).args(["-filter_complex",filter,"-map","[out]","-ar","48000","-ac","2","-c:a","pcm_s16le"]).arg(output).status().context("FFmpeg is required for cinematic sound mixing and voice ducking")?;
    anyhow::ensure!(status.success(),"cinematic soundscape mix failed: {status}");Ok(())
}

pub fn mix_cinematic_soundscape_with_shots(voice:&Path,bed:&Path,cues:&Path,output:&Path)->Result<()> {
    let filter="[1:a]volume=0.52[bed];[2:a]volume=0.82[cues];[bed][cues]amix=inputs=2:duration=longest:dropout_transition=0[fx];[fx][0:a]sidechaincompress=threshold=0.025:ratio=8:attack=18:release=280[ducked];[0:a]volume=1.0[voice];[voice][ducked]amix=inputs=2:duration=first:dropout_transition=0,alimiter=limit=0.96[out]";
    let status=Command::new("ffmpeg").args(["-y","-i"]).arg(voice).arg("-i").arg(bed).arg("-i").arg(cues)
        .args(["-filter_complex",filter,"-map","[out]","-ar","48000","-ac","2","-c:a","pcm_s16le"]).arg(output)
        .status().context("FFmpeg is required for shot-synchronous sound design and voice ducking")?;
    anyhow::ensure!(status.success(),"shot-synchronous sound mix failed: {status}");Ok(())
}

pub fn mix_audio_layers(voice: &Path, sfx: &Path, output: &Path) -> Result<()> {
    let status = Command::new("ffmpeg").args(["-y","-i"]).arg(voice).arg("-i").arg(sfx)
        .args(["-filter_complex","[0:a]volume=1.0[a0];[1:a]volume=0.28[a1];[a0][a1]amix=inputs=2:duration=longest:dropout_transition=1","-c:a","libmp3lame","-q:a","2"])
        .arg(output).status().context("FFmpeg is required to mix voiceover and sound effects")?;
    anyhow::ensure!(status.success(), "FFmpeg audio mixing failed: {status}");
    Ok(())
}

fn stable_hash(value: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in value.as_bytes() { hash = (hash ^ *byte as u64).wrapping_mul(0x100000001b3); }
    format!("{hash:016x}")
}

/// Best-effort ElevenLabs generation with a guaranteed local WAV fallback.
/// Returns true when provider audio was used, false when procedural audio was used.
pub fn generate_voiceover_with_fallback(text:&str,voice_id:&str,sfx_prompt:&str,duration:f32,audio_path:&Path,wav_path:&Path,captions_path:&Path)->Result<bool> {
    let attempt=(||->Result<()> {
        generate_voiceover(text,voice_id,audio_path,captions_path)?;
        let voice_for_mix=if sfx_prompt.trim().is_empty(){audio_path.to_path_buf()}else{
            let sfx=audio_path.with_extension("sfx.mp3");
            let mixed=audio_path.with_extension("mixed.mp3");
            match generate_sound_effect(sfx_prompt,duration.min(30.0).max(0.5),&sfx) {
                Ok(())=>match mix_audio_layers(audio_path,&sfx,&mixed) {
                    Ok(())=>mixed,
                    Err(error)=>{eprintln!("Optional SFX mix failed ({error:#}); retaining voiceover.");audio_path.to_path_buf()}
                },
                Err(error)=>{eprintln!("Optional SFX generation failed ({error:#}); retaining voiceover.");audio_path.to_path_buf()}
            }
        };
        convert_to_wav(&voice_for_mix,wav_path)?;
        Ok(())
    })();
    match attempt {
        Ok(())=>Ok(true),
        Err(error)=>{
            eprintln!("ElevenLabs unavailable ({error:#}); using local procedural audio.");
            crate::audio::generate_procedural_wav(wav_path,duration,48000)?;
            if !captions_path.exists() || crate::captions::load(captions_path).is_err() {
                crate::captions::write_fallback(text,duration,captions_path)?;
            }
            Ok(false)
        }
    }
}

#[cfg(test)]
mod fallback_tests {
    use super::*;
    #[test]
    fn missing_provider_key_produces_valid_local_audio_and_captions() {
        let previous=std::env::var("ELEVENLABS_API_KEY").ok();
        std::env::remove_var("ELEVENLABS_API_KEY");
        let stem=std::env::temp_dir().join(format!("coded-video-provider-fallback-{}",std::process::id()));
        let audio=stem.with_extension("mp3");
        let wav=stem.with_extension("wav");
        let captions=stem.with_extension("json");
        let used_provider=generate_voiceover_with_fallback("A local fallback works.", "","",0.25,&audio,&wav,&captions).unwrap();
        assert!(!used_provider);
        assert!(hound::WavReader::open(&wav).is_ok());
        assert!(!crate::captions::load(&captions).unwrap().is_empty());
        let _=fs::remove_file(audio);let _=fs::remove_file(wav);let _=fs::remove_file(captions);
        if let Some(value)=previous {std::env::set_var("ELEVENLABS_API_KEY",value);}
    }
}
