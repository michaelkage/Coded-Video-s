use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub id: String,
    pub title: String,
    pub duration_seconds: f32,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub audio: AudioConfig,
    #[serde(default)] pub captions: String,
    #[serde(default)] pub audio_data: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub source: String,
    #[serde(default)] pub path: String,
    #[serde(default)] pub url: String,
    #[serde(default)] pub voice_id: String,
    #[serde(default)] pub voiceover_text: String,
    #[serde(default)] pub sfx_prompt: String,
}
impl Scene {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        let scene: Self = serde_json::from_slice(&bytes).context("parsing scene JSON")?;
        scene.validate()?;
        Ok(scene)
    }
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() || self.title.trim().is_empty() { bail!("scene id and title are required"); }
        if !self.duration_seconds.is_finite() || self.duration_seconds <= 0.0 || self.duration_seconds > 3600.0 { bail!("duration must be in (0, 3600] seconds"); }
        if !(16..=3840).contains(&self.width) || !(16..=2160).contains(&self.height) { bail!("resolution must be within 16..3840 by 16..2160"); }
        if !(1..=120).contains(&self.fps) { bail!("fps must be between 1 and 120"); }
        if !["local", "url", "elevenlabs", "procedural"].contains(&self.audio.source.as_str()) { bail!("unsupported audio source"); }
        if self.audio.source != "url" && self.audio.path.trim().is_empty() { bail!("audio path is required for local, procedural, and ElevenLabs sources"); }
        if self.audio.source == "url" && !self.audio.url.starts_with("https://") && !self.audio.url.starts_with("http://") { bail!("URL audio source requires an HTTP(S) URL"); }
        if self.audio.source == "elevenlabs" && self.audio.voiceover_text.trim().is_empty() { bail!("ElevenLabs audio source requires voiceover_text"); }
        Ok(())
    }
    pub fn frame_count(&self) -> u64 { (self.duration_seconds * self.fps as f32).ceil() as u64 }
}
