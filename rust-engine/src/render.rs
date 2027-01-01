#[cfg(not(target_arch = "wasm32"))]
use crate::captions::{active, Caption};

pub fn render_frame(time: f32, width: u32, height: u32, bass: f32, mid: f32, treble: f32) -> Vec<u8> {
    let w = width.clamp(1, 3840) as usize; let h = height.clamp(1, 2160) as usize;
    let mut pixels = vec![0u8; w * h * 4];
    let bass = bass.clamp(0.0, 1.0); let mid = mid.clamp(0.0, 1.0); let treble = treble.clamp(0.0, 1.0);
    let cx = w as f32 * 0.5; let cy = h as f32 * 0.52;
    let radius = w.min(h) as f32 * (0.12 + bass * 0.12);
    for y in 0..h { for x in 0..w {
        let dx=x as f32-cx; let dy=y as f32-cy; let d=(dx*dx+dy*dy).sqrt();
        let ring=(1.0-((d-radius-(time*30.0).sin()*mid*18.0).abs()/(8.0+bass*24.0))).clamp(0.0,1.0);
        let glow=(1.0-d/(w.min(h) as f32*0.7)).clamp(0.0,1.0)*(0.12+bass*0.2);
        let grain=(((x as u32).wrapping_mul(374761393)^(y as u32).wrapping_mul(668265263)^time.to_bits()).wrapping_mul(1274126177)>>24) as u8;
        let i=(y*w+x)*4; pixels[i]=(8.0+glow*35.0+ring*150.0+grain as f32*0.08) as u8;
        pixels[i+1]=(8.0+glow*12.0+ring*35.0+treble*5.0) as u8; pixels[i+2]=(11.0+glow*10.0+ring*24.0) as u8; pixels[i+3]=255;
    }}
    pixels
}

pub fn composite_layer_data(pixels: &mut [u8], width: u32, height: u32, time: f32, bass: f32, mid: f32, treble: f32, layers: &[f32]) {
    let w = width as usize;
    let h = height as usize;
    for layer in layers.chunks_exact(9) {
        let kind = layer[0] as u8;
        let start = layer[1];
        let end = layer[2];
        let opacity = layer[3].clamp(0.0, 1.0);
        let fade_in = layer[4].max(0.0);
        let fade_out = layer[5].max(0.0);
        if time < start || time >= end || end <= start { continue; }
        let elapsed = time - start;
        let remaining = end - time;
        let incoming = if fade_in > 0.0 { (elapsed / fade_in).clamp(0.0, 1.0) } else { 1.0 };
        let outgoing = if fade_out > 0.0 { (remaining / fade_out).clamp(0.0, 1.0) } else { 1.0 };
        let alpha = opacity * incoming.min(outgoing);
        if alpha <= 0.001 { continue; }
        let color = [layer[6].clamp(0.0,255.0), layer[7].clamp(0.0,255.0), layer[8].clamp(0.0,255.0)];
        let cx = w as f32 * 0.5;
        let cy = h as f32 * 0.52;
        let radius = w.min(h) as f32 * (0.12 + bass.clamp(0.0,1.0) * 0.12);
        for y in 0..h {
            for x in 0..w {
                let nx = x as f32 / w.max(1) as f32;
                let ny = y as f32 / h.max(1) as f32;
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let distance = (dx * dx + dy * dy).sqrt();
                let strength = match kind {
                    0 => (1.0 - ((distance - radius).abs() / (4.0 + bass * 34.0))).clamp(0.0,1.0),
                    1 => {
                        let band = ((nx * 48.0 + time * 2.0).floor() as i32).rem_euclid(3);
                        let level = match band { 0 => bass, 1 => mid, _ => treble };
                        let bar_height = 0.08 + level * 0.35;
                        if (ny - 0.5).abs() < bar_height * 0.5 && nx.fract() * 48.0 > 0.12 { level } else { 0.0 }
                    },
                    2 => {
                        let cell_x = w.max(1) as f32 / 24.0;
                        let cell_y = h.max(1) as f32 / 14.0;
                        let gx = ((x as f32 / cell_x).round() * cell_x - x as f32).abs();
                        let gy = ((y as f32 / cell_y).round() * cell_y - y as f32).abs();
                        if gx < 1.0 || gy < 1.0 { 0.28 + mid * 0.35 } else { 0.0 }
                    },
                    3 => {
                        let edge = (((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt() / 0.707).clamp(0.0,1.0);
                        edge * edge * 0.65
                    },
                    _ => 0.0,
                } * alpha;
                if strength <= 0.001 { continue; }
                let i = (y * w + x) * 4;
                for channel in 0..3 {
                    let source = if kind == 3 { 0.0 } else { color[channel] };
                    let target = pixels[i + channel] as f32;
                    pixels[i + channel] = (target * (1.0 - strength) + source * strength).clamp(0.0,255.0) as u8;
                }
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn draw_caption(pixels: &mut [u8], width: u32, height: u32, caption: Option<&Caption>) {
    let Some(c)=caption else{return}; let scale=(width/240).clamp(2,8) as usize;
    let glyphs=c.text.to_uppercase().chars().take(48).map(glyph).collect::<Vec<_>>();
    let total=glyphs.len()*6*scale; let sx=(width as usize).saturating_sub(total)/2;
    let sy=(height as usize*3/4).min((height as usize).saturating_sub(8*scale));
    for (gi,g) in glyphs.iter().enumerate(){for gy in 0..7{for gx in 0..5{if (g[gy]>>(4-gx))&1==1{
        for yy in 0..scale{for xx in 0..scale{let x=sx+gi*6*scale+gx*scale+xx;let y=sy+gy*scale+yy;if x<width as usize&&y<height as usize{let i=(y*width as usize+x)*4;pixels[i]=238;pixels[i+1]=116;pixels[i+2]=24;pixels[i+3]=255;}}}
    }}}}
}
#[cfg(not(target_arch = "wasm32"))]
fn glyph(c:char)->[u8;7]{match c{
'A'=>[14,17,17,31,17,17,17],'B'=>[30,17,17,30,17,17,30],'C'=>[14,17,16,16,16,17,14],'D'=>[30,17,17,17,17,17,30],
'E'=>[31,16,16,30,16,16,31],'F'=>[31,16,16,30,16,16,16],'G'=>[14,17,16,23,17,17,15],'H'=>[17,17,17,31,17,17,17],
'I'=>[14,4,4,4,4,4,14],'J'=>[7,2,2,2,18,18,12],'K'=>[17,18,20,24,20,18,17],'L'=>[16,16,16,16,16,16,31],
'M'=>[17,27,21,21,17,17,17],'N'=>[17,25,21,19,17,17,17],'O'=>[14,17,17,17,17,17,14],'P'=>[30,17,17,30,16,16,16],
'R'=>[30,17,17,30,20,18,17],'S'=>[15,16,16,14,1,1,30],'T'=>[31,4,4,4,4,4,4],'U'=>[17,17,17,17,17,17,14],
'0'=>[14,17,19,21,25,17,14],'1'=>[4,12,4,4,4,4,14],'2'=>[14,17,1,2,4,8,31],'3'=>[30,1,1,14,1,1,30],
'4'=>[2,6,10,18,31,2,2],'5'=>[31,16,16,30,1,1,30],'6'=>[14,16,16,30,17,17,14],'7'=>[31,1,2,4,8,8,8],
'8'=>[14,17,17,14,17,17,14],'9'=>[14,17,17,15,1,1,14],'.'=>[0,0,0,0,0,6,6],','=>[0,0,0,0,0,4,8],
'!'=>[4,4,4,4,4,0,4],'-'=>[0,0,0,31,0,0,0],_=>[0;7]}}
#[cfg(not(target_arch = "wasm32"))]
pub fn render_sequence(scene:&crate::scene::Scene,envelope:&crate::audio::AudioEnvelope,captions:&[Caption],output:&std::path::Path)->anyhow::Result<()>{
    use std::{io::Write,process::{Command,Stdio}};
    let size=format!("{}x{}",scene.width,scene.height);let fps=scene.fps.to_string();
    let mut child=Command::new("ffmpeg").args(["-y","-f","rawvideo","-pixel_format","rgba","-video_size",&size,"-framerate",&fps,"-i","-","-an","-c:v","libx264","-preset","veryfast","-crf","20","-pix_fmt","yuv420p","-movflags","+faststart"]).arg(output).stdin(Stdio::piped()).spawn()?;
    let mut stdin=child.stdin.take().ok_or_else(||anyhow::anyhow!("FFmpeg stdin unavailable"))?;
    for frame in 0..scene.frame_count(){let time=frame as f32/scene.fps as f32;let i=frame as usize;
        let bass=*envelope.bass.get(i).unwrap_or(&0.0);
        let mid=*envelope.mid.get(i).unwrap_or(&0.0);
        let treble=*envelope.treble.get(i).unwrap_or(&0.0);
        let reactive_bass=(bass*crate::pulse_gain(time,bass,mid,treble)).clamp(0.0,1.0);
        let mut pixels=render_frame(time,scene.width,scene.height,reactive_bass,mid,treble);
        let layer_data: Vec<f32> = scene.layers.iter().flat_map(|layer| [match layer.kind.as_str() { "orb" => 0.0, "bars" => 1.0, "grid" => 2.0, "vignette" => 3.0, _ => 255.0 }, layer.start, layer.end, layer.opacity, layer.fade_in, layer.fade_out, layer.color[0] as f32, layer.color[1] as f32, layer.color[2] as f32]).collect();
        composite_layer_data(&mut pixels,scene.width,scene.height,time,reactive_bass,mid,treble,&layer_data);
        draw_caption(&mut pixels,scene.width,scene.height,active(captions,time));stdin.write_all(&pixels)?;
    }
    drop(stdin);let status=child.wait()?;anyhow::ensure!(status.success(),"FFmpeg encoding failed: {status}");Ok(())
}
