use anyhow::{Context, Result};
use clap::{Parser,Subcommand};
use std::{fs,path::PathBuf,process::Command};
use coded_video_engine::{audio,audio_ingest,captions,render,scene::{self,Scene}};

#[derive(Parser)]
#[command(name="coded-video",about="Audio-reactive video renderer")]
struct Cli{#[command(subcommand)] command:Commands}
#[derive(Subcommand)]
enum Commands{
    Validate{scene:PathBuf},
    Analyze{audio:PathBuf,#[arg(long,default_value_t=60)]fps:u32,#[arg(long)]output:PathBuf},
    Transcribe{audio:PathBuf,#[arg(long)]output:PathBuf},
    Render{scene:PathBuf,#[arg(long)]output:PathBuf},
    ParityProbe{#[arg(long)]output:PathBuf},
}
fn main()->Result<()>{
    match Cli::parse().command{
        Commands::Validate{scene}=>{let s=Scene::load(scene)?;println!("{}: {} frames at {} fps",s.title,s.frame_count(),s.fps);}
        Commands::Analyze{audio:input,fps,output}=>{let e=audio::analyze_wav(&input,fps)?;if let Some(p)=output.parent(){fs::create_dir_all(p)?;}fs::write(&output,serde_json::to_vec_pretty(&e)?)?;println!("wrote {}",output.display());}
        Commands::Transcribe{audio:input,output}=>{audio_ingest::transcribe_whisper(&input,&output)?;println!("wrote {}",output.display());}
        Commands::ParityProbe{output}=>{
            let layers=[4.0,0.0,2.0,0.8,0.3,0.3,238.0,116.0,24.0,0.08,0.12,0.84,0.32,0.7,0.0,0.0,12.0,7.0,0.65, 6.0,0.0,2.0,0.65,0.2,0.2,70.0,165.0,190.0,0.05,0.35,0.9,0.3,0.8,32.0,0.0,0.0,0.0,0.8, 5.0,0.0,2.0,0.85,0.2,0.2,255.0,255.0,255.0,0.7,0.1,0.2,0.25,0.0,0.0,0.0,0.0,0.0];
            let image=[30u8,200,255,255];let image_meta=[0u32,0,0,0,0,0,0,1,1];
            let pixels=coded_video_engine::render_frame_composited(0.8,96,54,0.62,0.37,0.21,0.72,&layers,"PARITY CHECK",&image,&image_meta);
            if let Some(parent)=output.parent(){fs::create_dir_all(parent)?;}fs::write(&output,pixels)?;println!("wrote native parity frame {}",output.display());
        }
        Commands::Render{scene:path,output}=>{
            let mut s=Scene::load(&path)?;let root=path.parent().unwrap_or(std::path::Path::new("."));
            let source_path=root.join(&s.audio.path);
            let wav_path=std::env::temp_dir().join(format!("coded-video-{}.wav",s.id));
            match s.audio.source.as_str(){
                "procedural"=>{if !source_path.exists(){audio::generate_procedural_wav(&source_path,s.duration_seconds,48000)?;}fs::copy(&source_path,&wav_path)?;}
                "local"=>{if source_path.extension().and_then(|x|x.to_str())==Some("wav"){fs::copy(&source_path,&wav_path)?;}else{audio_ingest::convert_to_wav(&source_path,&wav_path)?;}}
                "url"=>{let downloaded=std::env::temp_dir().join(format!("coded-video-{}-source.media",s.id));audio_ingest::download_media(&s.audio.url,&downloaded)?;audio_ingest::convert_to_wav(&downloaded,&wav_path)?;}
                "elevenlabs"=>{
                    let attempt=(||->Result<()> {
                        audio_ingest::generate_voiceover(&s.audio.voiceover_text,&s.audio.voice_id,&source_path,&root.join(&s.captions))?;
                        let voice_for_mix=if s.audio.sfx_prompt.trim().is_empty(){source_path.clone()}else{
                            let sfx=std::env::temp_dir().join(format!("coded-video-{}-sfx.mp3",s.id));
                            let mixed=std::env::temp_dir().join(format!("coded-video-{}-mixed.mp3",s.id));
                            match audio_ingest::generate_sound_effect(&s.audio.sfx_prompt,s.duration_seconds.min(30.0).max(0.5),&sfx) {
                                Ok(())=>match audio_ingest::mix_audio_layers(&source_path,&sfx,&mixed){Ok(())=>mixed,Err(error)=>{eprintln!("Optional SFX mixing failed ({error:#}); continuing with voice only.");source_path.clone()}}
                                Err(error)=>{eprintln!("Optional ElevenLabs SFX unavailable ({error:#}); continuing with voice only.");source_path.clone()}
                            }
                        };
                        audio_ingest::convert_to_wav(&voice_for_mix,&wav_path)?;
                        Ok(())
                    })();
                    if let Err(error)=attempt {
                        eprintln!("ElevenLabs generation failed ({error:#}); switching to local procedural audio.");
                        audio::generate_procedural_wav(&wav_path,s.duration_seconds,48000)?;
                        let caption_path=root.join(&s.captions);
                        if !caption_path.exists() || captions::load(&caption_path).is_err() {
                            captions::write_fallback(&s.audio.voiceover_text,s.duration_seconds,&caption_path)?;
                        }
                    }
                }
                _=>unreachable!()
            }
            let padded_path=wav_path.with_extension("padded.wav");
            let pad_status=Command::new("ffmpeg").arg("-y").arg("-i").arg(&wav_path).args(["-af","apad","-ar","48000","-ac","2","-c:a","pcm_s16le","-t"]).arg(s.duration_seconds.to_string()).arg(&padded_path).status().context("FFmpeg is required to pad audio to the scene duration")?;
            anyhow::ensure!(pad_status.success(), "audio duration normalization failed: {pad_status}");
            fs::rename(&padded_path,&wav_path)?;
            let envelope_path=root.join(&s.audio_data);
            let envelope=audio::analyze_wav(&wav_path,s.fps)?;
            if s.auto_director { scene::apply_audio_direction(&mut s,&envelope); }
            fs::write(&envelope_path,serde_json::to_vec_pretty(&envelope)?)?;
            let caption_path=root.join(&s.captions);let words=if caption_path.exists(){captions::load(&caption_path)?}else{Vec::new()};
            if let Some(parent)=output.parent(){fs::create_dir_all(parent)?;}
            let render_started=std::time::Instant::now();
            render::render_sequence(&s,&envelope,&words,&output,root).context("rendering MP4")?;
            let elapsed=render_started.elapsed();
            println!("render performance: {} frames in {:.2}s ({:.1} fps)",s.frame_count(),elapsed.as_secs_f64(),s.frame_count() as f64/elapsed.as_secs_f64());
            let mux=output.with_extension("mux.mp4");
            let status=Command::new("ffmpeg").arg("-y").arg("-i").arg(&output).arg("-i").arg(&wav_path).args(["-map","0:v:0","-map","1:a:0","-c:v","copy","-c:a","aac","-b:a","192k","-shortest","-movflags","+faststart"]).arg(&mux).status().context("FFmpeg is required to mux rendered video and audio")?;
            anyhow::ensure!(status.success(), "FFmpeg audio mux failed: {status}");
            fs::rename(&mux,&output)?;
            println!("rendered {}",output.display());
        }
    }Ok(())
}
