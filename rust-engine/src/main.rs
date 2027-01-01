use anyhow::{Context, Result};
use clap::{Parser,Subcommand};
use std::{fs,path::PathBuf,process::Command};
use coded_video_engine::{audio,captions,render,scene::Scene};

#[derive(Parser)]
#[command(name="coded-video",about="Audio-reactive video renderer")]
struct Cli{#[command(subcommand)] command:Commands}
#[derive(Subcommand)]
enum Commands{
    Validate{scene:PathBuf},
    Analyze{audio:PathBuf,#[arg(long,default_value_t=60)]fps:u32,#[arg(long)]output:PathBuf},
    Render{scene:PathBuf,#[arg(long)]output:PathBuf},
}
fn main()->Result<()>{
    match Cli::parse().command{
        Commands::Validate{scene}=>{let s=Scene::load(scene)?;println!("{}: {} frames at {} fps",s.title,s.frame_count(),s.fps);}
        Commands::Analyze{audio:input,fps,output}=>{let e=audio::analyze_wav(&input,fps)?;if let Some(p)=output.parent(){fs::create_dir_all(p)?;}fs::write(&output,serde_json::to_vec_pretty(&e)?)?;println!("wrote {}",output.display());}
        Commands::Render{scene:path,output}=>{
            let s=Scene::load(&path)?;let root=path.parent().unwrap_or(std::path::Path::new("."));
            let audio_path=root.join(&s.audio.path);
            #[cfg(not(target_arch="wasm32"))]
            let wav_path=if s.audio.source=="url"{let p=std::env::temp_dir().join(format!("coded-video-{}.wav",s.id));audio::download_audio(&s.audio.url,&p)?;p}else{audio_path};
            #[cfg(target_arch="wasm32")]
            let wav_path=audio_path;
            #[cfg(not(target_arch="wasm32"))]
            if s.audio.source=="procedural"&&!wav_path.exists(){audio::generate_procedural_wav(&wav_path,s.duration_seconds,48000)?;}
            let envelope_path=root.join(&s.audio_data);
            let mut envelope: audio::AudioEnvelope=if envelope_path.exists(){serde_json::from_slice(&fs::read(&envelope_path)?)?}else{audio::analyze_wav(&wav_path,s.fps)?};
            if envelope.bass.len() < s.frame_count() as usize || envelope.mid.len() < s.frame_count() as usize || envelope.treble.len() < s.frame_count() as usize {
                envelope=audio::analyze_wav(&wav_path,s.fps)?;
                fs::write(&envelope_path,serde_json::to_vec_pretty(&envelope)?)?;
            }
            let caption_path=root.join(&s.captions);let words=if caption_path.exists(){captions::load(&caption_path)?}else{Vec::new()};
            if let Some(parent)=output.parent(){fs::create_dir_all(parent)?;}
            render::render_sequence(&s,&envelope,&words,&output).context("rendering MP4")?;
            #[cfg(not(target_arch="wasm32"))]
            if wav_path.exists(){let mux=output.with_extension("mux.mp4");let status=Command::new("ffmpeg").arg("-y").arg("-i").arg(&output).arg("-i").arg(&wav_path).args(["-c:v","copy","-c:a","aac","-shortest","-movflags","+faststart"]).arg(&mux).status();if let Ok(st)=status{if st.success(){fs::rename(mux,&output)?;}}}
            println!("rendered {}",output.display());
        }
    }Ok(())
}
