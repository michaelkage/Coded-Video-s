const $=s=>document.querySelector(s),canvas=$("#screen"),ctx=canvas.getContext("2d"),audio=$("#audio"),video=$("#mp4"),seek=$("#seek"),play=$("#play"),picker=$("#scene");
let playing=false,started=0,offset=0,cc=true,recorder=null,chunks=[],rustRender=null,bloodPulse=null,analyser=null,audioContext=null,audioSource=null,activeMedia="live",duration=15,sceneEnvelope=null,sceneCaptions=[],sceneLayers=[],sceneLayerBuffer=new Float32Array(),sceneText="",sceneImages=new Uint8Array(),sceneImageMeta=new Uint32Array(),customAudio=false,lastBass=0,lastBeatAt=-1,selectedLayer=-1,autoDirectorEnabled=true,frameCache=new Map(),editorRevision=0,previousFramePixels=null;
const clamp=(v,a=0,b=1)=>Math.max(a,Math.min(b,v));
function bands(t){
 if(customAudio&&analyser){const data=new Uint8Array(analyser.frequencyBinCount);analyser.getByteFrequencyData(data);const avg=(a,b)=>data.slice(a,b).reduce((s,v)=>s+v,0)/Math.max(1,b-a)/255;const bass=avg(1,12),mid=avg(12,96),treble=avg(96,Math.min(data.length,256)),rms=avg(1,Math.min(data.length,180));const rise=bass-lastBass;const beat=(rise>.09&&t-lastBeatAt>.28)?(lastBeatAt=t,1):0;lastBass=bass;const voice=clamp(mid*1.25*(1-bass*.35));return{bass,mid,treble,beat,rms,voice}}
 if(sceneEnvelope){const i=Math.min(sceneEnvelope.bass.length-1,Math.max(0,Math.floor(t*sceneEnvelope.fps)));return{bass:sceneEnvelope.bass[i]||0,mid:sceneEnvelope.mid[i]||0,treble:sceneEnvelope.treble[i]||0,beat:sceneEnvelope.beats?.[i]||0,rms:sceneEnvelope.rms?.[i]||0,voice:sceneEnvelope.voice_activity?.[i]||0}}
 const p=Math.max(0,Math.sin(t*Math.PI*3.6));return{bass:.08+p*.72,mid:.06+Math.max(0,Math.sin(t*8.2))*.34,treble:.04+Math.max(0,Math.sin(t*17.1))*.18,beat:p>.96?1:0,rms:p*.5,voice:0}
}
function draw(t){
 const b=bands(t),gain=bloodPulse?bloodPulse(t,b.bass,b.mid,b.treble):1+b.bass*.75+b.mid*.25+b.treble*.10;b.bass=clamp(b.bass*gain);
 if(rustRender){
  if(autoDirectorEnabled){for(let i=0;i<sceneLayers.length;i++){const layer=sceneLayers[i],slot=i*19+18;if(layer[18]===0&&(layer[0]===0||layer[0]===1||layer[0]===7||layer[0]===8))sceneLayerBuffer[slot]=clamp(.18+b.beat*.36+b.voice*.16);else sceneLayerBuffer[slot]=layer[18]}}
  const frameNo=Math.floor(t*60),cacheKey=frameNo+":"+editorRevision+":"+canvas.width+"x"+canvas.height;
  let bytes=frameCache.get(cacheKey);
  if(!bytes){bytes=rustRender(t,canvas.width,canvas.height,b.bass,b.mid,b.treble,Math.max(b.beat,b.voice*.7),sceneLayerBuffer,sceneText,sceneImages,sceneImageMeta);frameCache.set(cacheKey,new Uint8ClampedArray(bytes));if(frameCache.size>48)frameCache.delete(frameCache.keys().next().value)}
  const frame=ctx.createImageData(canvas.width,canvas.height);frame.data.set(bytes);
  const blur=+$("#motionBlur").value||0;
  if(blur>0&&previousFramePixels&&previousFramePixels.length===frame.data.length){for(let i=0;i<frame.data.length;i+=4){const delta=Math.abs(frame.data[i]-previousFramePixels[i])+Math.abs(frame.data[i+1]-previousFramePixels[i+1])+Math.abs(frame.data[i+2]-previousFramePixels[i+2]);if(delta>24){frame.data[i]=frame.data[i]*(1-blur)+previousFramePixels[i]*blur;frame.data[i+1]=frame.data[i+1]*(1-blur)+previousFramePixels[i+1]*blur;frame.data[i+2]=frame.data[i+2]*(1-blur)+previousFramePixels[i+2]*blur}}}
  previousFramePixels=new Uint8ClampedArray(bytes);ctx.putImageData(frame,0,0)
 }
 else{const w=canvas.width,h=canvas.height,cx=w/2,cy=h*.52,r=Math.min(w,h)*(.12+b.bass*.12),g=ctx.createImageData(w,h);for(let y=0;y<h;y++)for(let x=0;x<w;x++){const d=Math.hypot(x-cx,y-cy),ring=clamp(1-Math.abs(d-r-Math.sin(t*5)*b.mid*9)/(5+b.bass*13)),glow=clamp(1-d/(Math.min(w,h)*.7))*(.12+b.bass*.2),i=(y*w+x)*4;g.data[i]=8+glow*35+ring*150;g.data[i+1]=8+glow*12+ring*35;g.data[i+2]=11+glow*10+ring*24;g.data[i+3]=255}ctx.putImageData(g,0,0)}
 ctx.fillStyle="#d97706";ctx.textAlign="center";ctx.font="bold 25px ui-monospace";if(cc){const caption=sceneCaptions.find(c=>t>=c.start&&t<c.end);if(caption)ctx.fillText(caption.text,canvas.width/2,canvas.height*.79)}
 $("#audioMetrics").textContent="BASS "+Math.round(b.bass*100)+" · BEAT "+Math.round(b.beat*100)+" · VOICE "+Math.round(b.voice*100)+" · RMS "+Math.round(b.rms*100);
}
function now(){return activeMedia==="mp4"?video.currentTime:(playing?(audio.src?audio.currentTime:(performance.now()-started)/1000+offset):offset)}
function tick(){const t=clamp(now(),0,duration);if(activeMedia==="live")draw(t);seek.value=t;$("#clock").textContent="00:"+String(Math.floor(t)).padStart(2,"0")+"."+String(Math.floor(t%1*100)).padStart(2,"0")+" / "+String(Math.floor(duration/60)).padStart(2,"0")+":"+String(Math.floor(duration%60)).padStart(2,"0")+".00";if(playing&&t>=duration)stop();else if(playing)requestAnimationFrame(tick)}
function start(){if(playing)return;playing=true;started=performance.now();if(activeMedia==="mp4")video.play().catch(()=>{});else if(audio.src)audio.play().catch(()=>{});play.textContent="PAUSE";requestAnimationFrame(tick)}
function stop(){offset=now();playing=false;if(activeMedia==="mp4")video.pause();else if(audio.src)audio.pause();play.textContent="PLAY"}
function jump(t){previousFramePixels=null;offset=clamp(t,0,duration);if(activeMedia==="mp4")video.currentTime=offset;else if(audio.src)audio.currentTime=offset;if(activeMedia==="live")draw(offset);if(playing){started=performance.now();requestAnimationFrame(tick)}}
function chooseMedia(value){stop();if(value.startsWith("mp4:")){activeMedia="mp4";canvas.hidden=true;video.hidden=false;video.src=value.slice(4);video.volume=+$("#volume").value;const dl=$("#download");dl.href=video.src;dl.download=(value.slice(4).split("/").pop()||"render.mp4");dl.hidden=false;dl.textContent="DOWNLOAD MP4";$("#record").disabled=true;$("#mediaMeta").textContent="PRE-RENDERED MP4 · "+value.slice(4);video.onloadedmetadata=()=>{duration=Number.isFinite(video.duration)?video.duration:15;seek.max=duration;offset=0;$("#clock").textContent="00:00.00 / "+duration.toFixed(2)+"s"};video.load()}else{activeMedia="live";video.pause();video.removeAttribute("src");video.load();video.hidden=true;canvas.hidden=false;$("#record").disabled=false;$("#download").hidden=true;if(audio.src)audio.currentTime=0;duration=15;seek.max=duration;offset=0;$("#mediaMeta").textContent="LIVE WASM · 1920 × 1080 · 60 FPS · 15 seconds";draw(0)}}
play.onclick=()=>playing?stop():start();$("#back").onclick=()=>jump(now()-5);$("#forward").onclick=()=>jump(now()+5);seek.oninput=()=>jump(+seek.value);$("#cc").onclick=()=>{cc=!cc;$("#cc").textContent=cc?"CC ON":"CC OFF";if(activeMedia==="live")draw(now())};$("#volume").oninput=e=>{audio.volume=+e.target.value;video.volume=+e.target.value};
picker.onchange=()=>chooseMedia(picker.value);
$("#audioFile").onchange=e=>{const f=e.target.files[0];if(f){chooseMedia("live:forged-in-code");audio.src=URL.createObjectURL(f);customAudio=true;lastBass=0;lastBeatAt=-1;audio.volume=+$("#volume").value;audio.onloadedmetadata=()=>{offset=0;duration=Math.min(3600,audio.duration||15);seek.max=duration;draw(0)};audio.onplay=()=>{if(!audioContext)audioContext=new AudioContext();if(!audioSource){audioSource=audioContext.createMediaElementSource(audio);analyser=audioContext.createAnalyser();analyser.fftSize=512;audioSource.connect(analyser);analyser.connect(audioContext.destination)}audioContext.resume()}}};
$("#record").onclick=()=>{if(activeMedia!=="live")return;if(recorder?.state==="recording"){recorder.stop();return}if(!canvas.captureStream||!window.MediaRecorder){alert("Canvas recording is not supported in this browser.");return}const tracks=[...canvas.captureStream(60).getTracks()];if(audio.src&&audio.captureStream)tracks.push(...audio.captureStream().getAudioTracks());recorder=new MediaRecorder(new MediaStream(tracks),{videoBitsPerSecond:+$("#exportBitrate").value||8000000});chunks=[];recorder.ondataavailable=e=>{if(e.data.size)chunks.push(e.data)};recorder.onstop=()=>{const a=$("#download");a.href=URL.createObjectURL(new Blob(chunks,{type:"video/webm"}));a.download="coded-video-preview.webm";a.hidden=false;a.textContent="DOWNLOAD WEBM";$("#record").textContent="RECORD WEBM"};recorder.start();$("#record").textContent="STOP RECORDING";start()};
const layerNames={orb:"ORB",bars:"BARS",grid:"GRID",vignette:"VIGNETTE",text:"TEXT",image:"IMAGE",waveform:"WAVEFORM",particles:"PARTICLES",depth:"DEPTH"};
function renderTimeline(){const host=$("#timeline");host.innerHTML="";sceneLayers.forEach((l,i)=>{const b=document.createElement("button");b.className="timeline-layer"+(i===selectedLayer?" active":"");b.textContent=(layerNames[Object.keys(layerNames).find(k=>({orb:0,bars:1,grid:2,vignette:3,text:4,image:5,waveform:6,particles:7,depth:8}[k]===l[0])]||"LAYER")+" · "+l[1].toFixed(1)+"–"+l[2].toFixed(1)+"s";b.onclick=()=>selectLayer(i);host.append(b)})}
function selectLayer(i){selectedLayer=i;const l=sceneLayers[i];if(!l)return;$("#layerOpacity").value=l[3];$("#layerStart").value=l[1];$("#layerEnd").value=l[2];$("#layerTransition").value=String(l[14]);renderTimeline()}
function editLayer(){if(selectedLayer<0)return;const l=sceneLayers[selectedLayer];l[3]=+$("#layerOpacity").value;l[1]=+$("#layerStart").value;l[2]=Math.max(l[1]+.05,+$("#layerEnd").value);l[14]=+$("#layerTransition").value;sceneLayerBuffer.set(l,selectedLayer*19);editorRevision++;frameCache.clear();previousFramePixels=null;renderTimeline();draw(now())}
["layerOpacity","layerStart","layerEnd","layerTransition"].forEach(id=>$("#"+id).addEventListener("input",editLayer));
$("#previewSize").onchange=()=>{const [w,h]=$('#previewSize').value.split("x").map(Number);canvas.width=w;canvas.height=h;frameCache.clear();previousFramePixels=null;draw(now())};
$("#autoDirector").onchange=e=>{autoDirectorEnabled=e.target.checked;editorRevision++;frameCache.clear();draw(now())};

async function loadImageBytes(url){const img=new Image();img.crossOrigin="anonymous";img.src=new URL(url,document.baseURI).href;await img.decode();const c=document.createElement("canvas");c.width=img.naturalWidth;c.height=img.naturalHeight;const g=c.getContext("2d");g.drawImage(img,0,0);return{width:c.width,height:c.height,bytes:g.getImageData(0,0,c.width,c.height).data}}
async function wire(){
 if(window.self!==window.top)document.body.classList.add("is-embedded");
 const owner=location.hostname.endsWith("github.io")?location.hostname.split(".")[0]:"michaelkage",repo=location.pathname.split("/").filter(Boolean)[0]||"Coded-Video-s";$("#repoLink").href="https://github.com/"+owner+"/"+repo;
 try{const r=await fetch("https://api.github.com/repos/"+owner+"/"+repo),d=await r.json();$("#repoStatus").textContent=r.ok?d.default_branch+" · "+d.stargazers_count+" stars · "+d.open_issues_count+" issues":"Repository unavailable";const q=await fetch("https://api.github.com/repos/"+owner+"/"+repo+"/releases/latest");if(q.ok){const x=await q.json();$("#releaseStatus").textContent="Latest release: "+x.tag_name+" · "+new Date(x.published_at).toLocaleDateString()}}catch{$("#repoStatus").textContent="GitHub API unavailable"}
 try{
  const m=await fetch("manifest.json").then(r=>r.json());picker.innerHTML="";
  for(const s of m.scenes||[]){const o=document.createElement("option");o.value="live:"+s.id;o.textContent="LIVE · "+s.title;picker.append(o)}
  for(const v of m.renders||[]){const o=document.createElement("option");o.value="mp4:"+v.url;o.textContent="MP4 · "+v.title;picker.append(o)}
  if(m.renders?.length)$("#renders").innerHTML=m.renders.map(x=>"<p><a href='"+x.url+"'>"+x.title+" ↗</a></p>").join("");
  const starter=(m.scenes||[]).find(x=>x.id==="forged-in-code")||(m.scenes||[])[0];
  if(starter){
   duration=starter.duration_seconds||15;seek.max=duration;if(starter.audio_data)sceneEnvelope=await fetch(starter.audio_data).then(r=>r.json());
   sceneText="";const encodedLayers=[];sceneImageMeta=new Uint32Array((starter.layers||[]).length*3);let imageParts=[],imageOffset=0;
   for(let i=0;i<(starter.layers||[]).length;i++){const l=starter.layers[i];const kind={orb:0,bars:1,grid:2,vignette:3,text:4,image:5,waveform:6,particles:7,depth:8}[l.kind]??255;const textOffset=new TextEncoder().encode(sceneText).length;if(l.kind==="text")sceneText+=l.text||"";const textLength=new TextEncoder().encode(l.text||"").length;
    const transition={fade:0,smooth:1,ease_out:2,ease_in_out:3,cinematic:4,wipe_left:5,wipe_right:5,flash:6,auto:3}[l.transition]??0,effect={none:0,grayscale:1,sepia:2,invert:3,duotone:4}[l.image_effect]??0,behavior={drift:0,orbit:1,burst:2,spiral:3}[l.particle_behavior]??0;
    const slot14=kind===7?(l.particle_count??96):transition,slot15=kind===4?textOffset:kind===5?effect:kind===7?transition:0,slot16=kind===4?textLength:kind===5?(l.effect_strength??.8):kind===7?behavior:0;
    encodedLayers.push([kind,l.start,l.end,l.opacity,l.fade_in,l.fade_out,...l.color,l.x??.1,l.y??.1,l.layer_width??.8,l.layer_height??.8,l.amplitude??.5,slot14,slot15,slot16,i,l.beat_reactive??0]);
    if(l.kind==="image"&&l.asset){try{const im=await loadImageBytes(l.asset_url||l.asset);sceneImageMeta[i*3]=imageOffset;sceneImageMeta[i*3+1]=im.width;sceneImageMeta[i*3+2]=im.height;imageParts.push(im.bytes);imageOffset+=im.bytes.length}catch(error){console.warn("Image layer could not be loaded:",l.asset_url||l.asset,error)}}
   }
   sceneLayers=encodedLayers;sceneLayerBuffer=new Float32Array(encodedLayers.flat());sceneImages=new Uint8Array(imageOffset);let cursor=0;for(const part of imageParts){sceneImages.set(part,cursor);cursor+=part.length}
   $("#layerList").textContent=(starter.layers||[]).map(l=>layerNames[l.kind]||l.kind.toUpperCase()).join(" / ")||"NO LAYERS";renderTimeline();if(sceneLayers.length)selectLayer(0);
   if(starter.captions)sceneCaptions=await fetch(starter.captions).then(r=>r.json());if(starter.audio_url){audio.src=starter.audio_url;audio.volume=+$("#volume").value}
  }
  picker.value="live:forged-in-code";
 }catch(error){$("#layerList").textContent="SCENE DATA UNAVAILABLE";console.error(error)}
 try{const mod=await import("./pkg/coded_video.js");await mod.default();rustRender=mod.render_frame_composited||mod.render_frame;$("#buildState").textContent="RUST WASM READY"}catch{$("#buildState").textContent="SOURCE PREVIEW"}
 try{const response=await fetch("pkg/blood_engine.wasm");if(response.ok){const bytes=await response.arrayBuffer(),instance=await WebAssembly.instantiate(bytes,{});bloodPulse=instance.instance.exports.coded_video_pulse||null}}catch{}
}
draw(0);wire();
