#!/usr/bin/env python3
"""Discover additional permissively licensed stills from Wikimedia Commons."""
import json, pathlib, re, subprocess, sys, urllib.parse, urllib.request
ROOT=pathlib.Path(__file__).resolve().parents[1]
DEST=ROOT/"scenes/forged-in-code/assets"
DEST.mkdir(parents=True,exist_ok=True)
TOPICS={
 "robotics":("industrial robotic arm factory","robotics industrial automation machine"),
 "server-racks":("data center server rack","servers computing data center technology"),
 "city-night":("city skyline night aerial","city urban night scale"),
 "satellite":("satellite in orbit earth","space satellite orbital technology"),
 "industrial-control":("industrial control room machinery","control room industrial machine"),
 "microchip":("computer processor microchip macro","microchip circuit silicon technology"),
 "factory-robot":("automotive factory robot assembly line","factory robotics manufacturing"),
 "power-grid":("electrical power substation at night","power electricity grid infrastructure"),
}
UA="CodedVideoStoryAssetBot/1.0 (GitHub project; contact via repository issues)"
def get_json(url):
 req=urllib.request.Request(url,headers={"User-Agent":UA})
 with urllib.request.urlopen(req,timeout=25) as response:return json.load(response)
def clean(value):
 return re.sub(r"<[^>]+>"," ",value or "").strip()
catalog=[
 {"path":"assets/circuit-board.jpg","title":"Macro circuit board","media_type":"image","tags":["circuit","electronics","technology","code"]},
 {"path":"assets/welding.webm","title":"Industrial welding","media_type":"video","tags":["welding","machine","industrial","sparks"]},
 {"path":"assets/lunar-data-centers.webm","title":"Orbital data centers","media_type":"video","tags":["data","orbital","futuristic","technology"]},
 {"path":"assets/molten-metal.jpg","title":"Molten metal foundry","media_type":"image","tags":["molten","metal","heat","pressure"]},
 {"path":"assets/shower-of-sparks.jpg","title":"Shower of sparks","media_type":"image","tags":["sparks","impact","climax","energy"]}
]
credits=[]
seen=set()
for slug,(query,tags) in TOPICS.items():
 params={"action":"query","generator":"search","gsrsearch":"filetype:bitmap "+query,"gsrnamespace":6,"gsrlimit":12,"prop":"imageinfo","iiprop":"url|extmetadata","iiurlwidth":1920,"format":"json"}
 try:data=get_json("https://commons.wikimedia.org/w/api.php?"+urllib.parse.urlencode(params))
 except Exception as exc:print("Commons search skipped",slug,exc,file=sys.stderr);continue
 pages=(data.get("query",{}).get("pages",{}) or {}).values()
 selected=None
 for page in pages:
  info=(page.get("imageinfo") or [{}])[0];meta=info.get("extmetadata",{})
  license_name=clean(meta.get("LicenseShortName",{}).get("value",""))
  license_url=clean(meta.get("LicenseUrl",{}).get("value",""))
  author=clean(meta.get("Artist",{}).get("value",""))
  if not any(x in license_name.lower() for x in ("cc0","cc by","public domain")):continue
  if "nc" in license_name.lower() or "nd" in license_name.lower():continue
  source=info.get("thumburl") or info.get("url")
  if not source or page.get("pageid") in seen:continue
  selected=(page,info,license_name,license_url,author,source);break
 if not selected:print("No acceptable Commons still found for",slug);continue
 page,info,license_name,license_url,author,source=selected;seen.add(page.get("pageid"))
 output=DEST/(slug+".jpg");raw=DEST/(slug+".download")
 try:
  req=urllib.request.Request(source,headers={"User-Agent":UA})
  with urllib.request.urlopen(req,timeout=45) as response:raw.write_bytes(response.read())
  subprocess.run(["ffmpeg","-hide_banner","-loglevel","error","-y","-i",str(raw),"-frames:v","1","-vf","scale=1920:1080:force_original_aspect_ratio=increase,crop=1920:1080","-q:v","3",str(output)],check=True,timeout=60)
  raw.unlink(missing_ok=True)
 except Exception as exc:
  raw.unlink(missing_ok=True);print("Asset download skipped",slug,exc,file=sys.stderr);continue
 record={"path":"assets/"+output.name,"title":page.get("title","").removeprefix("File:"),"media_type":"image","tags":tags.split(),"source_url":info.get("descriptionurl",""),"author":author,"license":license_name,"license_url":license_url}
 catalog.append(record);credits.append(f"- **{record['title']}** — {author or 'author not listed'}; {license_name}; [source]({record['source_url']}); [license]({license_url})")
if catalog:
 (DEST/"catalog.json").write_text(json.dumps(catalog,indent=2)+"\n")
 credits_path=ROOT/"scenes/forged-in-code/ASSET-CREDITS.md"
 old=credits_path.read_text() if credits_path.exists() else "# Story asset credits\n"
 marker="\n## Dynamically discovered Commons assets\n"
 old=old.split(marker)[0]
 credits_path.write_text(old+marker+"\n".join(credits)+"\n")
 print(f"Added {len(catalog)} licensed stills to the scene-aware visual catalog.")
else:
 print("Commons returned no eligible extra stills; built-in licensed footage catalog remains active.")
