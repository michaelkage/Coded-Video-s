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
    #[serde(default)] pub layers: Vec<VisualLayer>,
    #[serde(default)] pub shots: Vec<Shot>,
    #[serde(default)] pub story: StoryConfig,
    #[serde(default = "default_true")] pub auto_director: bool,
    #[serde(default)] pub motion_blur: f32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryConfig {
    #[serde(default)] pub logline: String,
    #[serde(default)] pub hook: String,
    #[serde(default)] pub beginning: String,
    #[serde(default)] pub conflict: String,
    #[serde(default)] pub climax: String,
    #[serde(default)] pub payoff: String,
    #[serde(default)] pub prompt: String,
    #[serde(default)] pub character_description: String,
    #[serde(default)] pub location_description: String,
}
impl Default for StoryConfig {
    fn default() -> Self { Self { logline: String::new(), hook: String::new(), beginning: String::new(), conflict: String::new(), climax: String::new(), payoff: String::new(), prompt: String::new(), character_description: String::new(), location_description: String::new() } }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shot {
    pub id: String,
    pub title: String,
    #[serde(default)] pub purpose: String,
    pub asset: String,
    #[serde(default = "default_media_type")] pub media_type: String,
    #[serde(default)] pub source_offset: f32,
    #[serde(default = "default_playback_rate")] pub playback_rate: f32,
    pub start: f32,
    pub end: f32,
    #[serde(default = "default_transition_style")] pub transition: String,
    #[serde(default = "default_shot_transition_seconds")] pub transition_seconds: f32,
    #[serde(default = "default_shot_motion")] pub camera_motion: f32,
    #[serde(default)] pub overlay_text: String,
    #[serde(default)] pub hook: bool,
    #[serde(default)] pub speed_ramp: f32,
    #[serde(default)] pub impact_frame: bool,
    #[serde(default = "default_image_effect")] pub image_effect: String,
    #[serde(default = "default_effect_strength")] pub effect_strength: f32,
}
fn default_shot_transition_seconds() -> f32 { 0.28 }
fn default_shot_motion() -> f32 { 0.55 }
fn default_media_type() -> String { "image".into() }
fn default_playback_rate() -> f32 { 1.0 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualLayer {
    pub kind: String,
    #[serde(default = "default_layer_start")] pub start: f32,
    #[serde(default = "default_layer_end")] pub end: f32,
    #[serde(default = "default_layer_opacity")] pub opacity: f32,
    #[serde(default = "default_transition")] pub fade_in: f32,
    #[serde(default = "default_transition")] pub fade_out: f32,
    #[serde(default = "default_layer_color")] pub color: [u8; 3],
    #[serde(default)] pub text: String,
    #[serde(default)] pub asset: String,
    #[serde(default = "default_media_type")] pub media_type: String,
    #[serde(default)] pub source_offset: f32,
    #[serde(default = "default_playback_rate")] pub playback_rate: f32,
    #[serde(default)] pub speed_ramp: f32,
    #[serde(default = "default_x")] pub x: f32,
    #[serde(default = "default_y")] pub y: f32,
    #[serde(default = "default_size")] pub layer_width: f32,
    #[serde(default = "default_size")] pub layer_height: f32,
    #[serde(default = "default_amplitude")] pub amplitude: f32,
    #[serde(default = "default_particle_count")] pub particle_count: u32,
    #[serde(default)] pub beat_reactive: f32,
    #[serde(default = "default_transition_style")] pub transition: String,
    #[serde(default = "default_image_effect")] pub image_effect: String,
    #[serde(default = "default_effect_strength")] pub effect_strength: f32,
    #[serde(default = "default_particle_behavior")] pub particle_behavior: String,
}
fn default_true() -> bool { true }
fn default_layer_start() -> f32 { 0.0 }
fn default_layer_end() -> f32 { 3600.0 }
fn default_layer_opacity() -> f32 { 1.0 }
fn default_transition() -> f32 { 0.5 }
fn default_layer_color() -> [u8; 3] { [238, 116, 24] }
fn default_x() -> f32 { 0.0 }
fn default_y() -> f32 { 0.0 }
fn default_size() -> f32 { 1.0 }
fn default_amplitude() -> f32 { 0.5 }
fn default_particle_count() -> u32 { 96 }
fn default_transition_style() -> String { "fade".into() }
fn default_image_effect() -> String { "none".into() }
fn default_effect_strength() -> f32 { 0.8 }
fn default_particle_behavior() -> String { "drift".into() }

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
        for layer in &self.layers {
            if !["orb", "bars", "grid", "vignette", "text", "image", "waveform", "particles", "depth", "impact"].contains(&layer.kind.as_str()) { bail!("unsupported visual layer: {}", layer.kind); }
            if !layer.start.is_finite() || !layer.end.is_finite() || layer.start < 0.0 || layer.end <= layer.start || layer.end > self.duration_seconds { bail!("visual layer timing is outside the scene"); }
            if !layer.opacity.is_finite() || !(0.0..=1.0).contains(&layer.opacity) { bail!("visual layer opacity must be within 0..=1"); }
            if !layer.fade_in.is_finite() || !layer.fade_out.is_finite() || layer.fade_in < 0.0 || layer.fade_out < 0.0 || layer.fade_in + layer.fade_out > layer.end - layer.start { bail!("visual layer transitions exceed its duration"); }
            if ![layer.x,layer.y,layer.layer_width,layer.layer_height,layer.amplitude,layer.beat_reactive].iter().all(|v| v.is_finite()) || !(0.0..=1.0).contains(&layer.x) || !(0.0..=1.0).contains(&layer.y) || !(0.0..=1.0).contains(&layer.layer_width) || !(0.0..=1.0).contains(&layer.layer_height) || !(0.0..=1.0).contains(&layer.amplitude) || !(0.0..=1.0).contains(&layer.beat_reactive) { bail!("visual layer geometry and response values must be within 0..=1"); }
            if layer.kind == "text" && layer.text.trim().is_empty() { bail!("text layers require text"); }
            if layer.kind == "image" && layer.asset.trim().is_empty() { bail!("image layers require an asset path"); }
            if !["image", "video"].contains(&layer.media_type.as_str()) { bail!("unsupported image-layer media type: {}", layer.media_type); }
            if !layer.source_offset.is_finite() || layer.source_offset < 0.0 { bail!("image-layer source_offset must be non-negative"); }
            if !layer.playback_rate.is_finite() || !(0.25..=2.0).contains(&layer.playback_rate) { bail!("image-layer playback_rate must be within 0.25..=2"); }
            if !layer.speed_ramp.is_finite() || !(0.0..=0.85).contains(&layer.speed_ramp) { bail!("image-layer speed_ramp must be within 0..=0.85"); }
            if layer.particle_count > 512 { bail!("particle layers are limited to 512 particles"); }
            if !["fade", "smooth", "ease_out", "ease_in_out", "cinematic", "wipe_left", "wipe_right", "flash", "auto", "cut", "crossfade", "whip", "glitch", "dip_black", "match_cut"].contains(&layer.transition.as_str()) { bail!("unsupported transition style: {}", layer.transition); }
            if !["none", "grayscale", "sepia", "invert", "duotone"].contains(&layer.image_effect.as_str()) { bail!("unsupported image effect: {}", layer.image_effect); }
            if !layer.effect_strength.is_finite() || !(0.0..=1.0).contains(&layer.effect_strength) { bail!("image effect strength must be within 0..=1"); }
            if !["drift", "orbit", "burst", "spiral", "rain", "fountain", "vortex"].contains(&layer.particle_behavior.as_str()) { bail!("unsupported particle behavior: {}", layer.particle_behavior); }
        }
        for shot in &self.shots {
            if shot.id.trim().is_empty() || shot.title.trim().is_empty() || shot.asset.trim().is_empty() { bail!("shots require id, title and asset"); }
            if !shot.start.is_finite() || !shot.end.is_finite() || shot.start < 0.0 || shot.end <= shot.start || shot.end > self.duration_seconds { bail!("shot timing is outside the scene: {}", shot.id); }
            if !shot.transition_seconds.is_finite() || !(0.0..=2.0).contains(&shot.transition_seconds) { bail!("shot transition_seconds must be within 0..=2"); }
            if !shot.camera_motion.is_finite() || !(0.0..=1.0).contains(&shot.camera_motion) { bail!("shot camera_motion must be within 0..=1"); }
            if !["image", "video"].contains(&shot.media_type.as_str()) { bail!("unsupported shot media type: {}", shot.media_type); }
            if !shot.source_offset.is_finite() || shot.source_offset < 0.0 { bail!("shot source_offset must be non-negative"); }
            if !shot.playback_rate.is_finite() || !(0.25..=2.0).contains(&shot.playback_rate) { bail!("shot playback_rate must be within 0.25..=2"); }
            if !shot.speed_ramp.is_finite() || !(0.0..=0.85).contains(&shot.speed_ramp) { bail!("shot speed_ramp must be within 0..=0.85"); }
            if !["none","grayscale","sepia","invert","duotone"].contains(&shot.image_effect.as_str()) { bail!("unsupported shot image effect: {}",shot.image_effect); }
            if !shot.effect_strength.is_finite() || !(0.0..=1.0).contains(&shot.effect_strength) { bail!("shot effect_strength must be within 0..=1"); }
            if !["fade", "smooth", "ease_out", "ease_in_out", "cinematic", "wipe_left", "wipe_right", "flash", "auto", "cut", "crossfade", "whip", "glitch", "dip_black", "match_cut"].contains(&shot.transition.as_str()) { bail!("unsupported shot transition: {}", shot.transition); }
        }
        if !self.motion_blur.is_finite() || !(0.0..=0.8).contains(&self.motion_blur) { bail!("motion_blur must be within 0..=0.8"); }
        if self.audio.source != "url" && self.audio.path.trim().is_empty() { bail!("audio path is required for local, procedural, and ElevenLabs sources"); }
        if self.audio.source == "url" && !self.audio.url.starts_with("https://") && !self.audio.url.starts_with("http://") { bail!("URL audio source requires an HTTP(S) URL"); }
        if self.audio.source == "elevenlabs" && self.audio.voiceover_text.trim().is_empty() { bail!("ElevenLabs audio source requires voiceover_text"); }
        Ok(())
    }
    pub fn visual_layers(&self) -> Vec<VisualLayer> {
        let mut out = Vec::with_capacity(self.layers.len() + self.shots.len() * 3 + 1);
        for shot in &self.shots {
            let fade = if shot.transition == "cut" { 0.0 } else { shot.transition_seconds };
            out.push(VisualLayer {
                kind: "image".into(), start: shot.start, end: shot.end, opacity: 1.0,
                fade_in: fade, fade_out: fade, color: [255,255,255], text: String::new(),
                asset: shot.asset.clone(), media_type: shot.media_type.clone(), source_offset: shot.source_offset, playback_rate: shot.playback_rate, speed_ramp: shot.speed_ramp, x: 0.0, y: 0.0, layer_width: 1.0, layer_height: 1.0,
                amplitude: shot.camera_motion, particle_count: 0, beat_reactive: 0.08,
                transition: shot.transition.clone(), image_effect: shot.image_effect.clone(),
                effect_strength: shot.effect_strength, particle_behavior: "drift".into(),
            });
            if shot.impact_frame {
                let impact_end=(shot.start+0.14).min(shot.end);
                if impact_end>shot.start {
                    out.push(VisualLayer {kind:"impact".into(),start:shot.start,end:impact_end,opacity:0.92,fade_in:0.0,fade_out:0.0,color:[255,255,255],text:String::new(),asset:String::new(),media_type:"image".into(),source_offset:0.0,playback_rate:1.0,speed_ramp:0.0,x:0.0,y:0.0,layer_width:1.0,layer_height:1.0,amplitude:0.0,particle_count:0,beat_reactive:0.0,transition:"cut".into(),image_effect:"none".into(),effect_strength:1.0,particle_behavior:"drift".into()});
                }
            }
        }
        out.extend(self.layers.clone());
        if !self.story.hook.trim().is_empty() {
            out.push(VisualLayer {
                kind: "text".into(), start: 0.08, end: 1.9, opacity: 1.0,
                fade_in: 0.08, fade_out: 0.18, color: [255,244,224], text: self.story.hook.clone(),
                asset: String::new(), media_type: "image".into(), source_offset: 0.0, playback_rate: 1.0, speed_ramp: 0.0, x: 0.07, y: 0.72, layer_width: 0.86, layer_height: 0.2,
                amplitude: 0.0, particle_count: 0, beat_reactive: 0.0,
                transition: "glitch".into(), image_effect: "none".into(),
                effect_strength: 0.8, particle_behavior: "drift".into(),
            });
        }
        for shot in &self.shots {
            if shot.overlay_text.trim().is_empty() { continue; }
            let start = (shot.start + 0.12).min(shot.end - 0.05);
            let end = (shot.end - 0.08).max(start + 0.05);
            out.push(VisualLayer {
                kind: "text".into(), start, end, opacity: 0.98,
                fade_in: 0.16, fade_out: 0.22, color: [250,244,232],
                text: shot.overlay_text.clone(), asset: String::new(), media_type: "image".into(), source_offset: 0.0, playback_rate: 1.0, speed_ramp: 0.0,
                x: 0.07, y: 0.72, layer_width: 0.86, layer_height: 0.2,
                amplitude: 0.0, particle_count: 0, beat_reactive: 0.0,
                transition: "cinematic".into(), image_effect: "none".into(),
                effect_strength: 0.8, particle_behavior: "drift".into(),
            });
        }
        out
    }
    pub fn frame_count(&self) -> u64 { (self.duration_seconds * self.fps as f32).ceil() as u64 }
}

/// Audio-aware scene direction. Authored timing bounds remain untouched.
pub fn apply_audio_direction(scene:&mut Scene,envelope:&crate::audio::AudioEnvelope) {
    if envelope.bass.is_empty(){return;}
    let mean=|v:&[f32]|if v.is_empty(){0.0}else{v.iter().copied().sum::<f32>()/v.len() as f32};
    let energy=(mean(&envelope.bass)*0.45+mean(&envelope.mid)*0.35+mean(&envelope.treble)*0.20).clamp(0.0,1.0);
    let voice=mean(&envelope.voice_activity).clamp(0.0,1.0);
    let beat_density=if envelope.beats.is_empty(){0.0}else{envelope.beats.iter().filter(|v|**v>0.35).count() as f32/envelope.beats.len() as f32};
    let fps=envelope.fps.max(1) as f32;
    let sample_mean=|values:&[f32],start:usize,end:usize|{
        let a=start.min(values.len());let b=end.min(values.len()).max(a);
        if b>a { mean(&values[a..b]) } else { mean(values) }
    };
    let sample_density=|start:usize,end:usize|{
        let a=start.min(envelope.beats.len());let b=end.min(envelope.beats.len()).max(a);
        if b>a { envelope.beats[a..b].iter().filter(|v|**v>0.35).count() as f32/(b-a) as f32 } else { beat_density }
    };
    for (index, shot) in scene.shots.iter_mut().enumerate() {
        let start=(shot.start*fps).floor().max(0.0) as usize;
        let end=(shot.end*fps).ceil().max(start as f32) as usize;
        let local_energy=(sample_mean(&envelope.bass,start,end)*0.45+sample_mean(&envelope.mid,start,end)*0.35+sample_mean(&envelope.treble,start,end)*0.20).clamp(0.0,1.0);
        let local_voice=sample_mean(&envelope.voice_activity,start,end).clamp(0.0,1.0);
        let local_beats=sample_density(start,end).clamp(0.0,1.0);
        if shot.transition == "auto" {
            shot.transition = if shot.hook { "glitch".into() }
                else if local_voice > 0.42 { "crossfade".into() }
                else if local_beats > 0.40 { if index % 2 == 0 { "whip".into() } else { "glitch".into() } }
                else if local_energy > 0.58 { "flash".into() } else { "cinematic".into() };
        }
        shot.camera_motion = (shot.camera_motion * (0.76 + local_energy * 0.35 + local_beats * 0.20 + local_voice * 0.08)).clamp(0.12, 1.0);
        shot.transition_seconds = (shot.transition_seconds * (1.12 - local_beats * 0.55 + local_voice * 0.20)).clamp(0.08, 0.65);
    }
    for layer in &mut scene.layers {
        let span=(layer.end-layer.start).max(0.05);
        let pacing=(0.82+beat_density*0.34-voice*0.12).clamp(0.72,1.2);
        layer.fade_in=(layer.fade_in*pacing).min(span*0.44);
        layer.fade_out=(layer.fade_out*pacing).min(span*0.44);
        if layer.fade_in+layer.fade_out>span*0.9 {let k=span*0.9/(layer.fade_in+layer.fade_out);layer.fade_in*=k;layer.fade_out*=k;}
        if layer.transition=="auto" {layer.transition=if voice>0.38 {"ease_in_out".into()}else if beat_density>0.42 {"smooth".into()}else{"ease_out".into()};}
        if layer.beat_reactive==0.0 && ["orb","bars","particles","depth"].contains(&layer.kind.as_str()) {
            layer.beat_reactive=(0.18+beat_density*0.42+energy*0.12).clamp(0.0,0.72);
        }
        if layer.kind=="waveform" || layer.kind=="particles" {layer.amplitude=(layer.amplitude*(0.88+energy*0.28)).clamp(0.0,1.0);}
    }
}

#[cfg(test)]
mod director_tests {
    use super::*;
    #[test]
    fn director_adapts_layers_without_invalidating_timing() {
        let mut scene=Scene{id:"t".into(),title:"t".into(),duration_seconds:10.0,width:640,height:360,fps:30,
            audio:AudioConfig{source:"procedural".into(),path:"x.wav".into(),url:String::new(),voice_id:String::new(),voiceover_text:String::new(),sfx_prompt:String::new()},
            captions:String::new(),audio_data:String::new(),layers:vec![VisualLayer{kind:"orb".into(),start:0.0,end:10.0,opacity:1.0,fade_in:1.0,fade_out:1.0,color:[1,2,3],text:String::new(),asset:String::new(),media_type:"image".into(),source_offset:0.0,playback_rate:1.0,speed_ramp:0.0,x:0.0,y:0.0,layer_width:1.0,layer_height:1.0,amplitude:0.5,particle_count:32,beat_reactive:0.0,transition:"auto".into(),image_effect:"none".into(),effect_strength:0.8,particle_behavior:"drift".into()}],shots:vec![Shot{id:"shot-1".into(),title:"THE SIGNAL".into(),purpose:"Open the story".into(),asset:"assets/signal.webm".into(),media_type:"video".into(),source_offset:0.0,playback_rate:1.0,start:0.0,end:0.5,transition:"auto".into(),transition_seconds:0.2,camera_motion:0.5,overlay_text:"A SIGNAL".into(),hook:false,speed_ramp:0.0,impact_frame:false,image_effect:"none".into(),effect_strength:1.0},Shot{id:"shot-2".into(),title:"THE REVEAL".into(),purpose:"Let the narration breathe".into(),asset:"assets/reveal.jpg".into(),media_type:"image".into(),source_offset:0.0,playback_rate:1.0,start:0.5,end:1.0,transition:"auto".into(),transition_seconds:0.3,camera_motion:0.5,overlay_text:"THE REVEAL".into(),hook:false,speed_ramp:0.0,impact_frame:false,image_effect:"none".into(),effect_strength:1.0}],story:StoryConfig{logline:"A signal wakes a machine.".into(),hook:"STOP SCROLLING".into(),beginning:String::new(),conflict:String::new(),climax:String::new(),payoff:String::new(),prompt:String::new(),character_description:String::new(),location_description:String::new()},auto_director:true,motion_blur:0.0};
        let e=crate::audio::AudioEnvelope{fps:30,bass:vec![0.8;30],mid:vec![0.7;30],treble:vec![0.5;30],beats:[vec![0.8;15],vec![0.0;15]].concat(),rms:vec![0.5;30],voice_activity:[vec![0.0;15],vec![0.6;15]].concat()};
        apply_audio_direction(&mut scene,&e);
        assert_eq!(scene.layers[0].transition,"smooth");
        assert!(scene.layers[0].fade_in+scene.layers[0].fade_out<=9.0);
        assert!(scene.layers[0].beat_reactive>0.0);
        assert_eq!(scene.shots[0].transition,"whip");
        assert_eq!(scene.shots[1].transition,"crossfade");
        assert!(scene.shots[0].camera_motion>0.5);
        let directed=scene.visual_layers();
        assert_eq!(directed.iter().filter(|layer|layer.kind=="image").count(),2);
        assert_eq!(directed.iter().find(|layer|layer.kind=="image").unwrap().media_type,"video");
        assert_eq!(directed.iter().filter(|layer|layer.kind=="text").count(),3);
    }
}
