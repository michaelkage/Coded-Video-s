#[cfg(not(target_arch = "wasm32"))]
use crate::captions::{active, Caption};
#[cfg(not(target_arch = "wasm32"))]
use anyhow::Context;
#[cfg(not(target_arch = "wasm32"))]
use rayon::prelude::*;

pub struct SpatialCache {
    width: usize,
    height: usize,
    distance: Vec<f32>,
    grain: Vec<u8>,
}
impl SpatialCache {
    pub fn matches(&self,width:u32,height:u32)->bool{self.width==width.clamp(1,3840) as usize&&self.height==height.clamp(1,2160) as usize}
    pub fn new(width: u32, height: u32) -> Self {
        let w=width.clamp(1,3840) as usize; let h=height.clamp(1,2160) as usize;
        let mut distance=Vec::with_capacity(w*h);let mut grain=Vec::with_capacity(w*h);
        let cx=w as f32*0.5;let cy=h as f32*0.52;
        for y in 0..h { for x in 0..w {
            let dx=x as f32-cx;let dy=y as f32-cy;distance.push((dx*dx+dy*dy).sqrt());
            let mut z=(x as u32).wrapping_mul(374761393)^(y as u32).wrapping_mul(668265263);
            z=(z^(z>>13)).wrapping_mul(1274126177);grain.push((z>>24) as u8);
        }}
        Self{width:w,height:h,distance,grain}
    }
}

fn render_row(row:&mut[u8],y:usize,w:usize,time:f32,bass:f32,mid:f32,treble:f32,distance:&[f32],grain:&[u8]) {
    let h=distance.len()/w.max(1);
    let radius=w.min(h) as f32*(0.12+bass*0.12);
    let glow_radius=w.min(h) as f32*0.7;
    let shift=(time*30.0).sin()*mid*18.0;
    let inv_ring_width=1.0/(8.0+bass*24.0);
    let inv_glow_radius=1.0/glow_radius;
    let glow_strength=0.12+bass*0.2;
    let green_treble=treble*5.0;
    let offset=y*w;
    for x in 0..w {
        let p=offset+x;let d=distance[p];
        let ring=(1.0-(d-radius-shift).abs()*inv_ring_width).clamp(0.0,1.0);
        let g=(1.0-d*inv_glow_radius).clamp(0.0,1.0)*glow_strength;let i=x*4;
        row[i]=(8.0+g*35.0+ring*150.0+grain[p] as f32*0.08) as u8;
        row[i+1]=(8.0+g*12.0+ring*35.0+green_treble) as u8;
        row[i+2]=(11.0+g*10.0+ring*24.0) as u8;row[i+3]=255;
    }
}

pub fn render_frame_into(pixels:&mut Vec<u8>,cache:&SpatialCache,time:f32,bass:f32,mid:f32,treble:f32) {
    let w=cache.width;let h=cache.height;pixels.resize(w*h*4,0);
    let b=bass.clamp(0.0,1.0);let m=mid.clamp(0.0,1.0);let t=treble.clamp(0.0,1.0);
    #[cfg(not(target_arch = "wasm32"))]
    pixels.par_chunks_mut(w*4*8).enumerate().for_each(|(chunk_index,chunk)|{
        for (row_index,row) in chunk.chunks_mut(w*4).enumerate(){
            render_row(row,chunk_index*8+row_index,w,time,b,m,t,&cache.distance,&cache.grain);
        }
    });
    #[cfg(target_arch = "wasm32")]
    for (y,row) in pixels.chunks_mut(w*4).enumerate(){render_row(row,y,w,time,b,m,t,&cache.distance,&cache.grain);}
    let _=h;
}
pub fn render_frame(time:f32,width:u32,height:u32,bass:f32,mid:f32,treble:f32)->Vec<u8>{
    let cache=SpatialCache::new(width,height);let mut pixels=Vec::new();render_frame_into(&mut pixels,&cache,time,bass,mid,treble);pixels
}
#[cfg(target_arch = "wasm32")]
thread_local!{static FRAME_CACHE:std::cell::RefCell<Option<SpatialCache>>=const{std::cell::RefCell::new(None)};}
pub fn render_composited_frame(time:f32,width:u32,height:u32,bass:f32,mid:f32,treble:f32,beat:f32,layers:&[f32],text:&str,images:&[u8],image_meta:&[u32])->Vec<u8>{
    let mut pixels=Vec::new();
    #[cfg(target_arch = "wasm32")]
    FRAME_CACHE.with(|slot|{let mut slot=slot.borrow_mut();if !slot.as_ref().map(|c|c.matches(width,height)).unwrap_or(false){*slot=Some(SpatialCache::new(width,height));}let cache=slot.as_ref().unwrap();render_frame_into(&mut pixels,cache,time,bass,mid,treble);});
    #[cfg(not(target_arch = "wasm32"))]
    {let cache=SpatialCache::new(width,height);render_frame_into(&mut pixels,&cache,time,bass,mid,treble);}
    composite_layer_data(&mut pixels,width,height,time,bass,mid,treble,beat,layers,text,images,image_meta);pixels
}

fn transition_progress(value:f32,style:u8)->f32 {
    let p=value.clamp(0.0,1.0);
    match style { 1=>p*p*(3.0-2.0*p), 2=>1.0-(1.0-p).powi(3), 3=>if p<0.5 {4.0*p*p*p} else {1.0-(-2.0*p+2.0).powi(3)/2.0}, 4=>p*p*(3.0-2.0*p), 5=>p, 6=>p, 7=>if p<0.25 {p*4.0}else{1.0}, 8=>1.0, 9=>p*p*(3.0-2.0*p), 10=>p, 11=>p*p*(3.0-2.0*p), 12=>p*p*(3.0-2.0*p), _=>p }
}
fn blend_pixel(pixels:&mut[u8],index:usize,color:[f32;3],alpha:f32){
    let a=alpha;let inverse=1.0-a;
    pixels[index]=(pixels[index] as f32*inverse+color[0]*a) as u8;
    pixels[index+1]=(pixels[index+1] as f32*inverse+color[1]*a) as u8;
    pixels[index+2]=(pixels[index+2] as f32*inverse+color[2]*a) as u8;
}
fn glyph(c:char)->[u8;7]{match c.to_ascii_uppercase(){
'A'=>[14,17,17,31,17,17,17],'B'=>[30,17,17,30,17,17,30],'C'=>[14,17,16,16,16,17,14],'D'=>[30,17,17,17,17,17,30],
'E'=>[31,16,16,30,16,16,31],'F'=>[31,16,16,30,16,16,16],'G'=>[14,17,16,23,17,17,15],'H'=>[17,17,17,31,17,17,17],
'I'=>[14,4,4,4,4,4,14],'J'=>[7,2,2,2,18,18,12],'K'=>[17,18,20,24,20,18,17],'L'=>[16,16,16,16,16,16,31],
'M'=>[17,27,21,21,17,17,17],'N'=>[17,25,21,19,17,17,17],'O'=>[14,17,17,17,17,17,14],'P'=>[30,17,17,30,16,16,16],
'Q'=>[14,17,17,17,21,18,13],'R'=>[30,17,17,30,20,18,17],'S'=>[15,16,16,14,1,1,30],'T'=>[31,4,4,4,4,4,4],
'U'=>[17,17,17,17,17,17,14],'V'=>[17,17,17,17,17,10,4],'W'=>[17,17,17,21,21,21,10],'X'=>[17,17,10,4,10,17,17],
'Y'=>[17,17,10,4,4,4,4],'Z'=>[31,1,2,4,8,16,31],
'0'=>[14,17,19,21,25,17,14],'1'=>[4,12,4,4,4,4,14],'2'=>[14,17,1,2,4,8,31],'3'=>[30,1,1,14,1,1,30],
'4'=>[2,6,10,18,31,2,2],'5'=>[31,16,16,30,1,1,30],'6'=>[14,16,16,30,17,17,14],'7'=>[31,1,2,4,8,8,8],
'8'=>[14,17,17,14,17,17,14],'9'=>[14,17,17,15,1,1,14],'.'=>[0,0,0,0,0,6,6],','=>[0,0,0,0,0,4,8],
'!'=>[4,4,4,4,4,0,4],'-'=>[0,0,0,31,0,0,0],':'=>[0,4,4,0,4,4,0],' '=>[0;7],_=>[0;7]}}
fn draw_text_layer(pixels:&mut[u8],w:usize,h:usize,text:&str,x:f32,y:f32,width:f32,height:f32,color:[f32;3],alpha:f32){
    let chars:Vec<char>=text.chars().take(96).collect();if chars.is_empty(){return;}
    let scale=((h as f32*height/12.0).floor() as usize).clamp(1,12);
    let max_chars=((w as f32*width/(6.0*scale as f32)).floor() as usize).max(1);
    let lines:Vec<&[char]>=chars.chunks(max_chars).collect();
    let line_height=8*scale;let total_h=lines.len()*line_height;
    let top=(y*h as f32) as usize;let left=(x*w as f32) as usize;
    for (li,line) in lines.iter().enumerate(){let line_w=line.len()*6*scale;let start_x=left.saturating_add(((w as f32*width) as usize).saturating_sub(line_w)/2);
        for (ci,ch) in line.iter().enumerate(){let g=glyph(*ch);for gy in 0..7{for gx in 0..5{if (g[gy]>>(4-gx))&1==0{continue;}
            for sy in 0..scale{for sx in 0..scale{let px=start_x+ci*6*scale+gx*scale+sx;let py=top+li*line_height+gy*scale+sy;
                if px<w&&py<h&&py<top+total_h{blend_pixel(pixels,(py*w+px)*4,color,alpha);}
            }}
        }}}
    }
}
fn hash01(mut v:u32)->f32{v^=v>>16;v=v.wrapping_mul(0x7feb352d);v^=v>>15;v=v.wrapping_mul(0x846ca68b);v^=v>>16;(v as f32)/(u32::MAX as f32)}
fn draw_particles(pixels:&mut[u8],w:usize,h:usize,time:f32,count:usize,x:f32,y:f32,width:f32,height:f32,color:[f32;3],alpha:f32,seed:u32,behavior:u8){
    for n in 0..count.min(512){
        let id=seed.wrapping_add((n as u32).wrapping_mul(0x9e3779b9));
        let px0=hash01(id);let py0=hash01(id^0xa511e9b3);
        let speed=0.18+hash01(id^3)*0.62;
        let phase=px0*std::f32::consts::TAU;
        let cycle=(time*speed+py0).fract();
        let (nx,ny)=match behavior {
            1=>(0.5+(phase+time*0.9).cos()*0.43,0.5+(phase+time*0.9).sin()*0.43),
            2=>(0.5+phase.cos()*cycle*0.48,0.5+phase.sin()*cycle*0.48),
            3=>{let angle=phase+time*1.35;let radius=0.08+cycle*0.4;(0.5+angle.cos()*radius,0.5+angle.sin()*radius)},
            _=>((px0+time*(0.025+hash01(id^7)*0.08)).fract(),(py0+time*(0.015+hash01(id^11)*0.06)).fract())
        };
        let px=((x+nx*width)*w as f32) as usize;
        let py=((y+ny*height)*h as f32) as usize;
        let radius=if n%11==0{2}else{1};
        for dy in 0..radius{for dx in 0..radius{if px+dx<w&&py+dy<h{blend_pixel(pixels,((py+dy)*w+px+dx)*4,color,alpha);}}}
    }
}
fn draw_image_layer(pixels:&mut[u8],w:usize,h:usize,layer:&[f32],image:&[u8],meta:&[u32],layer_index:usize,time:f32,alpha:f32,style:u8){
    let m=layer_index*3;if m+2>=meta.len(){return;}let offset=meta[m] as usize;let iw=meta[m+1] as usize;let ih=meta[m+2] as usize;
    if iw==0||ih==0||offset.saturating_add(iw.saturating_mul(ih).saturating_mul(4))>image.len(){return;}
    let x0=(layer[9]*w as f32) as usize;let y0=(layer[10]*h as f32) as usize;let dw=((layer[11]*w as f32) as usize).max(1);let dh=((layer[12]*h as f32) as usize).max(1);
    let x1=(x0+dw).min(w);let y1=(y0+dh).min(h);let effect=layer[15] as u8;let strength=layer[16].clamp(0.0,1.0);
    let span=(layer[2]-layer[1]).max(0.001);let progress=((time-layer[1])/span).clamp(0.0,1.0);
    let motion=layer[13].clamp(0.0,1.0);let source_aspect=iw as f32/ih as f32;let target_aspect=dw as f32/dh as f32;
    let (base_w,base_h)=if source_aspect>target_aspect{(ih as f32*target_aspect,ih as f32)}else{(iw as f32,iw as f32/target_aspect)};
    let match_punch=if style==12 {0.16*(1.0-transition_progress(progress,12))} else {0.0};
    let zoom=1.0+motion*(0.075+0.145*progress)+match_punch;let crop_w=base_w/zoom;let crop_h=base_h/zoom;
    let pan_x=(progress-0.5)*motion*base_w*0.22;let pan_y=(progress*std::f32::consts::PI).sin()*motion*base_h*0.085;
    let reveal=if layer[4]>0.001{((time-layer[1])/layer[4]).clamp(0.0,1.0)}else{1.0};
    if style==7 && layer[4]>0.001 {
        let flash=(1.0-((time-layer[1])/(layer[4]*0.7)).clamp(0.0,1.0)).powi(2)*0.72;
        if flash>0.01 {for di in (0..pixels.len()).step_by(4){blend_pixel(pixels,di,[255.0,255.0,255.0],flash);}}
    }
    if style==11 {
        let in_progress=if layer[4]>0.001{((time-layer[1])/layer[4]).clamp(0.0,1.0)}else{1.0};
        let out_progress=if layer[5]>0.001{((layer[2]-time)/layer[5]).clamp(0.0,1.0)}else{1.0};
        let overlay_alpha=if in_progress<0.5{1.0-in_progress*2.0}
            else if out_progress<0.5{1.0-out_progress*2.0}else{0.0};
        if overlay_alpha>0.015 {
            let overlay=[0.0,0.0,0.0];
            for di in (0..pixels.len()).step_by(4){blend_pixel(pixels,di,overlay,overlay_alpha);}
        }
    }
    let reveal_px=((x1.saturating_sub(x0)) as f32*reveal).ceil() as usize;
    for y in y0.min(h)..y1{
        let local_y=(y-y0) as f32/dh as f32;let sy=((ih as f32-crop_h)*0.5+local_y*crop_h+pan_y).clamp(0.0,(ih-1) as f32);
        let glitch_band=if style==10&&((y.saturating_sub(y0)/(dh/36).max(1))%7==0){(time*91.0+y as f32*0.37).sin()*iw as f32*0.028*(1.0-reveal)}else{0.0};
        for x in x0.min(w)..x1{
            if (style==9||style==5)&&x>=x0+reveal_px{continue;}
            if style==6&&x<x1.saturating_sub(reveal_px){continue;}
            let local_x=(x-x0) as f32/dw as f32;
            let whip_pan=if style==9{(1.0-reveal)*base_w*0.14}else{0.0};let sx=((iw as f32-crop_w)*0.5+local_x*crop_w+pan_x+whip_pan+glitch_band).clamp(0.0,(iw-1) as f32);
            let si=offset+(sy as usize*iw+sx as usize)*4;let di=(y*w+x)*4;
            let source=[image[si] as f32,image[si+1] as f32,image[si+2] as f32];
            let luminance=source[0]*0.2126+source[1]*0.7152+source[2]*0.0722;
            let transformed=match effect{1=>[luminance,luminance,luminance],2=>[(luminance*1.08+18.0).min(255.0),(luminance*0.92+10.0).min(255.0),(luminance*0.72).min(255.0)],3=>[255.0-source[0],255.0-source[1],255.0-source[2]],4=>[luminance*1.05+12.0,luminance*0.72+28.0,luminance*0.38+42.0],_=>source};
            let color=[source[0]+(transformed[0]-source[0])*strength,source[1]+(transformed[1]-source[1])*strength,source[2]+(transformed[2]-source[2])*strength];
            let mut a=alpha*(image[si+3] as f32/255.0);
            if style==10&&reveal<0.92&&((y/5)%9==0){a*=0.18;}
            blend_pixel(pixels,di,color,a);
        }
    }
    if style==7 {
        let flash_progress=if layer[4]>0.001{((time-layer[1])/layer[4]).clamp(0.0,1.0)}else{1.0};
        let flash_alpha=(1.0-flash_progress)*0.52;
        if flash_alpha>0.015 {
            for di in (0..pixels.len()).step_by(4){blend_pixel(pixels,di,[255.0,255.0,255.0],flash_alpha);}
        }
    }
}
fn composite_row(row:&mut[u8],y:usize,w:usize,h:usize,x_start:usize,x_end:usize,time:f32,bass:f32,mid:f32,treble:f32,kind:u8,alpha:f32,color:[f32;3],x:f32,lw:f32,yy:f32,lh:f32,amplitude:f32,beat:f32,normalized_x:&[f32],local_xs:&[f32],waveform:&[f32]){
    let h_f=h as f32;let y_norm=y as f32/h_f;
    let local_y=(y_norm-yy)/lh.max(0.0001);
    let depth_pulse=0.92+0.08*(time*0.22).sin()+beat*0.05;
    for xpix in x_start..x_end{
        let nx=normalized_x[xpix];
        let local_x=local_xs[xpix];
        let strength=match kind{
            0=>{let cx=(x+lw*0.5)*w as f32;let cy=(yy+lh*0.5)*h_f;let dx=xpix as f32-cx;let dy=y as f32-cy;let d=(dx*dx+dy*dy).sqrt();let r=w.min(h) as f32*(0.12+bass*0.12);(1.0-((d-r).abs()/(4.0+bass*34.0))).clamp(0.0,1.0)},
            1=>{let band=((local_x*48.0+time*2.0).floor() as i32).rem_euclid(3);let v=match band{0=>bass,1=>mid,_=>treble};let bh=0.08+v*0.35;if(local_y-0.5).abs()<bh*0.5&&(local_x*48.0).fract()>0.12{v}else{0.0}},
            2=>{let gx=(local_x*24.0).fract();let gy=(local_y*14.0).fract();if gx<0.025||gx>0.975||gy<0.025||gy>0.975{0.28+mid*0.35}else{0.0}},
            3=>{let radius2=(nx-0.5).powi(2)+(y_norm-0.5).powi(2);(radius2/(0.707*0.707)).clamp(0.0,1.0)*0.65},
            8=>{let depth=(nx-0.5).powi(2)+(y_norm-0.5).powi(2);(1.0-depth*1.8).clamp(0.0,1.0)*(0.12+amplitude*0.38)*depth_pulse},
            6=>{let wave=*waveform.get(xpix).unwrap_or(&0.0);let center=0.5+wave*amplitude*(0.3+bass*0.7);(1.0-(local_y-center).abs()/(0.008+treble*0.012)).clamp(0.0,1.0)*(0.75+beat*0.25)},
            _=>0.0
        }*alpha;
        if strength>0.001{let i=xpix*4;let a=if kind==3{[0.0,0.0,0.0]}else{color};blend_pixel(row,i,a,strength);}
    }
}
pub fn composite_layer_data(pixels:&mut[u8],width:u32,height:u32,time:f32,bass:f32,mid:f32,treble:f32,beat:f32,layers:&[f32],text:&str,images:&[u8],image_meta:&[u32]){
    let w=width as usize;let h=height as usize;if w==0||h==0{return;}
    let normalized_x:Vec<f32>=(0..w).map(|x|x as f32/w as f32).collect();
    for (li,layer) in layers.chunks_exact(19).enumerate(){
        let kind=layer[0] as u8;let start=layer[1];let end=layer[2];if time<start||time>=end||end<=start{continue;}
        let elapsed=time-start;let remaining=end-time;
        let transition=if kind==7 {layer[15]} else {layer[14]};
        let style=transition.clamp(0.0,12.0) as u8;
        let fi=if layer[4]>0.0{transition_progress(elapsed/layer[4],style)}else{1.0};
        let fo=if layer[5]>0.0{transition_progress(remaining/layer[5],style)}else{1.0};
        let beat_reactive=layer[18].clamp(0.0,1.0);let beat_gain=1.0-beat_reactive+beat_reactive*(0.25+beat.clamp(0.0,1.0)*0.75);
        let fade_alpha=layer[3].clamp(0.0,1.0)*fi.min(fo)*beat_gain;let alpha=layer[3].clamp(0.0,1.0)*(if style==5||style==6 {fo}else{fi.min(fo)})*beat_gain;if alpha<=0.001{continue;}
        let color=[layer[6].clamp(0.0,255.0),layer[7].clamp(0.0,255.0),layer[8].clamp(0.0,255.0)];
        if kind==4{let a=layer[15].max(0.0) as usize;let n=layer[16].max(0.0) as usize;let value=text.as_bytes().get(a..a.saturating_add(n)).unwrap_or(&[]);draw_text_layer(pixels,w,h,&String::from_utf8_lossy(value),layer[9],layer[10],layer[11],layer[12],color,fade_alpha);continue;}
        if kind==5{draw_image_layer(pixels,w,h,layer,images,image_meta,li,time,fade_alpha,style);continue;}
        if kind==9 {
            let progress=((time-start)/(end-start).max(0.001)).clamp(0.0,1.0);
            let flash=layer[3].clamp(0.0,1.0)*(1.0-progress).powi(3);
            if flash>0.002 {for di in (0..pixels.len()).step_by(4){blend_pixel(pixels,di,color,flash);}}
            continue;
        }
        if kind==7{draw_particles(pixels,w,h,time,layer[14].max(0.0) as usize,layer[9],layer[10],layer[11],layer[12],color,fade_alpha,(layer[17].max(0.0) as u32).wrapping_add(li as u32),layer[16].clamp(0.0,6.0) as u8);continue;}
        let mut x_start=((layer[9].clamp(0.0,1.0)*w as f32).ceil() as usize).min(w);
        let mut x_end=(((layer[9]+layer[11]).clamp(0.0,1.0)*w as f32).floor() as usize+1).min(w);
        let reveal=((x_end.saturating_sub(x_start) as f32)*fi).ceil() as usize;
        if style==5 {x_end=(x_start+reveal).min(w);} else if style==6 {x_start=x_end.saturating_sub(reveal);}
        let y_start=((layer[10].clamp(0.0,1.0)*h as f32).ceil() as usize).min(h);
        let y_end=(((layer[10]+layer[12]).clamp(0.0,1.0)*h as f32).floor() as usize+1).min(h);
        if x_end<=x_start||y_end<=y_start{continue;}
        let from=y_start*w*4;let to=y_end*w*4;
        let local_xs:Vec<f32>=normalized_x.iter().map(|nx|(*nx-layer[9])/layer[11].max(0.0001)).collect();
        let mut waveform=Vec::new();
        if kind==6 {
            waveform.resize(w,0.0);
            for xpix in x_start..x_end {
                let local_x=local_xs[xpix];
                waveform[xpix]=(time*5.0+local_x*std::f32::consts::TAU*3.0).sin()*0.55+(time*2.3+local_x*std::f32::consts::TAU*7.0).sin()*0.2;
            }
        }
        let area=(x_end-x_start).saturating_mul(y_end-y_start);
        #[cfg(not(target_arch = "wasm32"))]
        if area>=196_608 {
            pixels[from..to].par_chunks_mut(w*4*8).enumerate().for_each(|(chunk_index,chunk)|{
                for (row_index,row) in chunk.chunks_mut(w*4).enumerate(){
                    composite_row(row,y_start+chunk_index*8+row_index,w,h,x_start,x_end,time,bass,mid,treble,kind,alpha,color,layer[9],layer[11],layer[10],layer[12],layer[13],beat,&normalized_x,&local_xs,&waveform);
                }
            });
        } else {
            for (row_index,row) in pixels[from..to].chunks_mut(w*4).enumerate(){composite_row(row,y_start+row_index,w,h,x_start,x_end,time,bass,mid,treble,kind,alpha,color,layer[9],layer[11],layer[10],layer[12],layer[13],beat,&normalized_x,&local_xs,&waveform);}
        }
        #[cfg(target_arch = "wasm32")]
        for (row_index,row) in pixels[from..to].chunks_mut(w*4).enumerate(){composite_row(row,y_start+row_index,w,h,x_start,x_end,time,bass,mid,treble,kind,alpha,color,layer[9],layer[11],layer[10],layer[12],layer[13],beat,&normalized_x,&local_xs,&waveform);}
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn draw_caption(pixels:&mut[u8],width:u32,height:u32,caption:Option<&Caption>){
    let Some(c)=caption else{return};draw_text_layer(pixels,width as usize,height as usize,&c.text,0.08,0.89,0.84,0.08,[255.0,255.0,255.0],1.0);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn render_sequence(scene:&crate::scene::Scene,envelope:&crate::audio::AudioEnvelope,captions:&[Caption],output:&std::path::Path,scene_root:&std::path::Path)->anyhow::Result<()>{
    use std::{collections::HashMap,io::{Read,Write},process::{Child,ChildStdout,Command,Stdio}};
    let w=scene.width as usize;let h=scene.height as usize;let cache=SpatialCache::new(scene.width,scene.height);
    let visual_layers=scene.visual_layers();
    let layer_data:Vec<f32>=visual_layers.iter().flat_map(|l|[
        match l.kind.as_str(){"orb"=>0.0,"bars"=>1.0,"grid"=>2.0,"vignette"=>3.0,"text"=>4.0,"image"=>5.0,"waveform"=>6.0,"particles"=>7.0,"depth"=>8.0,"impact"=>9.0,_=>255.0},
        l.start,l.end,l.opacity,l.fade_in,l.fade_out,l.color[0] as f32,l.color[1] as f32,l.color[2] as f32,
        l.x,l.y,l.layer_width,l.layer_height,l.amplitude,
        if l.kind=="particles" {l.particle_count as f32} else {match l.transition.as_str(){"smooth"|"crossfade"=>1.0,"ease_out"=>2.0,"ease_in_out"=>3.0,"cinematic"=>4.0,"wipe_left"=>5.0,"wipe_right"=>6.0,"flash"=>7.0,"cut"=>8.0,"whip"=>9.0,"glitch"=>10.0,"dip_black"=>11.0,"match_cut"=>12.0,_=>0.0}},
        if l.kind=="particles" {match l.transition.as_str(){"smooth"|"crossfade"=>1.0,"ease_out"=>2.0,"ease_in_out"=>3.0,"cinematic"=>4.0,"wipe_left"=>5.0,"wipe_right"=>6.0,"flash"=>7.0,"cut"=>8.0,"whip"=>9.0,"glitch"=>10.0,"dip_black"=>11.0,"match_cut"=>12.0,_=>0.0}} else if l.kind=="image" {match l.image_effect.as_str(){"grayscale"=>1.0,"sepia"=>2.0,"invert"=>3.0,"duotone"=>4.0,_=>0.0}} else {0.0},
        if l.kind=="particles" {match l.particle_behavior.as_str(){"orbit"=>1.0,"burst"=>2.0,"spiral"=>3.0,"rain"=>4.0,"fountain"=>5.0,"vortex"=>6.0,_=>0.0}} else if l.kind=="image" {l.effect_strength} else {l.text.len() as f32},
        0.0,0.0,l.beat_reactive
    ]).collect();
    let mut text_data=String::new();let mut layer_data=layer_data;
    struct VideoDecoder { child: Child, stdout: ChildStdout, offset: usize, frame_bytes: usize }
    let mut image_data=Vec::<u8>::new();let mut image_meta=vec![0u32;visual_layers.len()*3];
    let mut decoded_assets=HashMap::<String,(u32,u32,u32)>::new();
    let mut video_decoders:Vec<Option<VideoDecoder>>=(0..visual_layers.len()).map(|_|None).collect();
    let frame_bytes=w*h*4;
    for (i,l) in visual_layers.iter().enumerate(){
        let base=i*19;layer_data[base+17]=i as f32;
        if l.kind=="text"{let offset=text_data.len();text_data.push_str(&l.text);layer_data[base+15]=offset as f32;layer_data[base+16]=l.text.len() as f32;}
        if l.kind=="image" && l.media_type=="video" {
            let offset=image_data.len();image_data.resize(offset+frame_bytes,0);
            image_meta[i*3]=offset as u32;image_meta[i*3+1]=scene.width;image_meta[i*3+2]=scene.height;
            let source_offset=l.source_offset.to_string();let frame_limit=(((l.end-l.start)*scene.fps as f32).ceil() as u64).to_string();
            let ramp=if l.speed_ramp>0.001 {format!("+{:.4}*sin(PI*T/{:.4})",l.speed_ramp,(l.end-l.start).max(0.1))} else {String::new()};
            let filter=format!("setpts=PTS/({:.4}{}),fps={},tpad=stop_mode=clone:stop_duration=2,scale={}:{}:force_original_aspect_ratio=increase,crop={}:{},setsar=1",l.playback_rate,ramp,scene.fps,w,h,w,h);
            let mut child=Command::new("ffmpeg").args(["-v","error","-ss",&source_offset,"-i"]).arg(scene_root.join(&l.asset))
                .args(["-an","-vf",&filter,"-frames:v",&frame_limit,"-f","rawvideo","-pix_fmt","rgba","pipe:1"])
                .stdout(Stdio::piped()).stderr(Stdio::null()).spawn().with_context(||format!("starting video shot decoder for {}",l.asset))?;
            let stdout=child.stdout.take().context("video shot decoder did not expose stdout")?;
            video_decoders[i]=Some(VideoDecoder{child,stdout,offset,frame_bytes});
        } else if l.kind=="image" {
            if let Some(&(offset,iw,ih))=decoded_assets.get(&l.asset){
                image_meta[i*3]=offset;image_meta[i*3+1]=iw;image_meta[i*3+2]=ih;
            }else{
                let decoded=image::open(scene_root.join(&l.asset)).with_context(||format!("decoding image layer {}",l.asset))?.to_rgba8();
                let (iw,ih)=decoded.dimensions();let offset=image_data.len() as u32;
                image_meta[i*3]=offset;image_meta[i*3+1]=iw;image_meta[i*3+2]=ih;
                image_data.extend_from_slice(decoded.as_raw());decoded_assets.insert(l.asset.clone(),(offset,iw,ih));
            }
        }
    }
    let size=format!("{}x{}",scene.width,scene.height);let fps=scene.fps.to_string();
    let mut encoder=Command::new("ffmpeg");
    encoder.args(["-y","-f","rawvideo","-pixel_format","rgba","-video_size",&size,"-framerate",&fps,"-i","-","-an"]);
    if scene.motion_blur>0.001 { let filter=format!("tmix=frames=2:weights='1 {:.3}'",scene.motion_blur); encoder.args(["-vf",&filter]); }
    encoder.args(["-c:v","libx264","-preset","ultrafast","-crf","20","-threads","0","-pix_fmt","yuv420p","-movflags","+faststart"]).arg(output);
    let mut child=encoder.stdin(Stdio::piped()).spawn()?;
    let mut stdin=child.stdin.take().ok_or_else(||anyhow::anyhow!("FFmpeg stdin unavailable"))?;
    let mut pixels=vec![0u8;w*h*4];
    let workers=rayon::current_num_threads().max(1);
    eprintln!("render farm: {} local Rayon row workers, reusable frame buffer and {}x{} spatial cache",workers,w,h);
    let mut base_time=std::time::Duration::ZERO;let mut composite_time=std::time::Duration::ZERO;let mut caption_time=std::time::Duration::ZERO;let mut pipe_time=std::time::Duration::ZERO;
    let wall_started=std::time::Instant::now();
    for frame in 0..scene.frame_count(){
        let time=frame as f32/scene.fps as f32;let i=frame as usize;
        let bass=*envelope.bass.get(i).unwrap_or(&0.0);let mid=*envelope.mid.get(i).unwrap_or(&0.0);let treble=*envelope.treble.get(i).unwrap_or(&0.0);let beat=*envelope.beats.get(i).unwrap_or(&0.0);
        let voice=*envelope.voice_activity.get(i).unwrap_or(&0.0);
        let reactive=(bass*crate::pulse_gain(time,bass,mid,treble)).clamp(0.0,1.0);
        for (layer_index,decoder) in video_decoders.iter_mut().enumerate() {
            if let Some(decoder)=decoder {
                let layer=&visual_layers[layer_index];
                if time>=layer.start && time<layer.end {
                    let range=decoder.offset..decoder.offset+decoder.frame_bytes;
                    decoder.stdout.read_exact(&mut image_data[range]).with_context(||format!("reading video shot {} at {:.3}s",layer.asset,time))?;
                }
            }
        }
        let stage=std::time::Instant::now();render_frame_into(&mut pixels,&cache,time,reactive,mid,treble);base_time+=stage.elapsed();
        let stage=std::time::Instant::now();composite_layer_data(&mut pixels,scene.width,scene.height,time,reactive,mid,treble,beat.max(voice*0.7),&layer_data,&text_data,&image_data,&image_meta);composite_time+=stage.elapsed();
        let stage=std::time::Instant::now();draw_caption(&mut pixels,scene.width,scene.height,active(captions,time));caption_time+=stage.elapsed();
        let stage=std::time::Instant::now();stdin.write_all(&pixels)?;pipe_time+=stage.elapsed();
    }
    let wall_time=wall_started.elapsed();
    let frames=scene.frame_count() as f64;
    let total=wall_time;
    eprintln!("render profile: base={:.2}s composite={:.2}s captions={:.2}s ffmpeg_pipe={:.2}s wall={:.2}s",
        base_time.as_secs_f64(),composite_time.as_secs_f64(),caption_time.as_secs_f64(),pipe_time.as_secs_f64(),wall_time.as_secs_f64());
    eprintln!("render profile per frame: base={:.2}ms composite={:.2}ms pipe={:.2}ms; measured throughput={:.1} fps",
        base_time.as_secs_f64()*1000.0/frames,composite_time.as_secs_f64()*1000.0/frames,pipe_time.as_secs_f64()*1000.0/frames,frames/total.as_secs_f64());
    for decoder in video_decoders.iter_mut().flatten(){let _=decoder.child.kill();let _=decoder.child.wait();}
    drop(stdin);let status=child.wait()?;anyhow::ensure!(status.success(),"FFmpeg encoding failed: {status}");Ok(())
}
