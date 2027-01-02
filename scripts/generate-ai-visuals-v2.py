#!/usr/bin/env python3
"""OpenAI/Stability provider fallback plus canonical character/location continuity references."""
import os,sys,json,pathlib,base64,hashlib,urllib.request,uuid,time
p=pathlib.Path(sys.argv[1] if len(sys.argv)>1 else "scenes/forged-in-code/generated-scene.json");s=json.loads(p.read_text());a=p.parent/"assets";r=a/"references";a.mkdir(parents=True,exist_ok=True);r.mkdir(parents=True,exist_ok=True)
def valid(f):
 try:
  with f.open("rb") as h:return f.stat().st_size>12000 and h.read(8)==b"\x89PNG\r\n\x1a\n"
 except OSError:return False
def multipart(fields,files):
 b="----CV"+uuid.uuid4().hex;parts=[]
 for k,v in fields.items():parts.append(f'--{b}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'.encode())
 for k,(n,d,m) in files.items():parts.extend([f'--{b}\r\nContent-Disposition: form-data; name="{k}"; filename="{n}"\r\nContent-Type: {m}\r\n\r\n'.encode(),d,b"\r\n"])
 parts.append(f"--{b}--\r\n".encode());return b"".join(parts),"multipart/form-data; boundary="+b
def openai(prompt,out,ref=None):
 key=os.getenv("OPENAI_API_KEY","").strip()
 if not key:raise RuntimeError("OpenAI key missing")
 fields={"model":(os.getenv("OPENAI_IMAGE_MODEL","").strip() or "gpt-image-1"),"prompt":prompt,"size":"1536x1024","quality":"low","n":"1"}
 if ref and valid(ref):body,ct=multipart(fields,{"image":(ref.name,ref.read_bytes(),"image/png")});ep="/images/edits"
 else:body=json.dumps(fields).encode();ct="application/json";ep="/images/generations"
 req=urllib.request.Request((os.getenv("OPENAI_BASE_URL","").strip().rstrip("/") or "https://api.openai.com/v1")+ep,data=body,headers={"Authorization":"Bearer "+key,"Content-Type":ct})
 with urllib.request.urlopen(req,timeout=110) as h:d=json.loads(h.read())
 raw=base64.b64decode(d["data"][0]["b64_json"],validate=True)
 if not 12000<len(raw)<25000000:raise RuntimeError("OpenAI image size invalid")
 out.write_bytes(raw);return "openai"
def stability(prompt,out,ref=None):
 key=os.getenv("STABILITY_API_KEY","").strip()
 if not key:raise RuntimeError("Stability key missing")
 fields={"prompt":prompt,"output_format":"png","aspect_ratio":"16:9"};files={}
 if ref and valid(ref):fields["strength"]="0.62";files["image"]=(ref.name,ref.read_bytes(),"image/png")
 body,ct=multipart(fields,files);req=urllib.request.Request("https://api.stability.ai/v2beta/stable-image/generate/ultra",data=body,headers={"Authorization":"Bearer "+key,"Accept":"image/*","Content-Type":ct})
 with urllib.request.urlopen(req,timeout=110) as h:raw=h.read()
 if not 12000<len(raw)<25000000 or not raw.startswith(b"\x89PNG\r\n\x1a\n"):raise RuntimeError("Stability PNG invalid")
 out.write_bytes(raw);return "stability"
def generate(prompt,out,ref=None):
 for name in [x.strip().lower() for x in (os.getenv("AI_IMAGE_PROVIDER_ORDER","").strip() or "openai,stability").split(",") if x.strip()]:
  fn={"openai":openai,"stability":stability}.get(name)
  if not fn:continue
  for attempt in range(2):
   tmp=out.with_suffix(".tmp.png")
   try:q=fn(prompt,tmp,ref);tmp.replace(out);print(out.name,"via",q);return q
   except Exception as e:tmp.unlink(missing_ok=True);print(name,"fallback:",type(e).__name__,e);time.sleep(.5)
 print("No provider succeeded; retain footage/3D plate for",out.name)
s0=s.get("story",{});c=s.get("continuity",{});story=str(s0.get("prompt",""))[:12000];character=str(c.get("character_description",s0.get("character_description","")))[:3000];location=str(c.get("location_description",s0.get("location_description","")))[:3000]
if not any(os.getenv(k,"").strip() for k in ("OPENAI_API_KEY","STABILITY_API_KEY")):print("No AI image credentials; licensed footage and procedural 3D remain active.");raise SystemExit(0)
cr=r/"character-master.png";lr=r/"location-master.png"
if character and not valid(cr):generate("One canonical character, head portrait and full body, gray neutral background, flat light, single identity, no text. "+character,cr)
if location and not valid(lr):generate("Canonical wide location reference; lock architecture, geography, time of day, weather and motivated light. "+location,lr)
ok=0
for i,shot in enumerate(s.get("shots",[])[:8],1):
 title=str(shot.get("title",""));purpose=str(shot.get("purpose",""))[:3000];digest=hashlib.sha256(json.dumps([story,title,purpose,character,location],ensure_ascii=False).encode()).hexdigest()[:16];out=a/f"ai-shot-{i:02d}-{digest}.png"
 if valid(out):ok+=1;continue
 ident=("IDENTITY LOCK: same single person, not a lookalike or second person; preserve face, age, hair, skin and wardrobe. "+character if character else "")
 place=("LOCATION LOCK: preserve architecture, geography, time, weather and light direction. "+location if location else "")
 prompt=f"Photoreal feature-film frame, no text/logos/UI, wide 16:9, detailed materials and layered depth, hard upper-left key, cool ambient fill. Story {story}. Shot {i}: {title}. Purpose: {purpose}. "+ident+" "+place+" Camera low three-quarter, 40mm lens."
 if generate(prompt,out,cr if valid(cr) else lr if valid(lr) else None):ok+=1
print(f"AI visual results {ok}/{min(8,len(s.get('shots',[])))}; all provider failures are non-fatal.")
