#!/usr/bin/env python3
"""Generate shot-specific stills with an optional OpenAI-compatible image provider."""
import base64, hashlib, json, os, pathlib, sys, time, urllib.request
scene_path=pathlib.Path(sys.argv[1] if len(sys.argv)>1 else "scenes/forged-in-code/generated-scene.json")
scene=json.loads(scene_path.read_text())
key=os.environ.get("OPENAI_API_KEY","").strip()
base=os.environ.get("OPENAI_BASE_URL","https://api.openai.com/v1").strip().rstrip("/")
model=os.environ.get("OPENAI_IMAGE_MODEL","gpt-image-1").strip() or "gpt-image-1"
asset_dir=scene_path.parent/"assets";asset_dir.mkdir(parents=True,exist_ok=True)
if not key:
 print("AI visuals: no OPENAI_API_KEY configured; keeping scene-matched licensed footage and procedural fallback.")
 raise SystemExit(0)
success=0
for index,shot in enumerate(scene.get("shots",[])[:8],1):
 prompt=("Create a premium cinematic film still, not a poster and with absolutely no text, letters, logos, watermarks or UI. "
 "Wide landscape composition, photorealistic material detail, intentional foreground/midground/background depth, "
 "strong motivated lighting, rich but controlled contrast, natural film grain, bold composition with a clear subject. "
 f"Film concept: {scene.get('story',{}).get('prompt','')}. Story beat: {shot.get('title','')}. "
 f"Visual direction: {shot.get('purpose','')}. Make this shot visually distinct while preserving the same film's visual world.")
 digest=hashlib.sha256((model+'|'+prompt).encode()).hexdigest()[:16]
 target=asset_dir/f"ai-shot-{index:02d}-{digest}.png"
 if target.exists() and target.stat().st_size>20000:
  shot["asset"]="assets/"+target.name;shot["media_type"]="image";success+=1;continue
 payload=json.dumps({"model":model,"prompt":prompt,"size":"1536x1024","quality":"low","n":1}).encode()
 request=urllib.request.Request(base+"/images/generations",data=payload,headers={"Authorization":"Bearer "+key,"Content-Type":"application/json","User-Agent":"Coded-Videos/1.0"})
 last_error=None
 for attempt in range(2):
  try:
   with urllib.request.urlopen(request,timeout=100) as response: data=json.loads(response.read())
   encoded=data.get("data",[{}])[0].get("b64_json")
   if not encoded: raise ValueError("image provider returned no b64_json image")
   raw=base64.b64decode(encoded,validate=True)
   if len(raw)<20000: raise ValueError("generated image is unexpectedly small")
   temporary=target.with_suffix(".tmp");temporary.write_bytes(raw);temporary.replace(target)
   shot["asset"]="assets/"+target.name;shot["media_type"]="image";success+=1
   print(f"AI visual {index}/8 generated: {target.name}");last_error=None;break
  except Exception as error:
   last_error=error
   if attempt==0: time.sleep(2)
 if last_error: print(f"AI visual {index}/8 unavailable ({last_error}); retaining selected licensed footage.")
scene_path.write_text(json.dumps(scene,indent=2)+"\n")
print(f"AI visual generation complete: {success}/{min(8,len(scene.get('shots',[])))} scene-specific images available.")
