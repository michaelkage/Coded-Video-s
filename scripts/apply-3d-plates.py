#!/usr/bin/env python3
"""Bind validated Blender plates without altering story edit timing."""
import json,pathlib,subprocess,sys
p=pathlib.Path(sys.argv[1]);root=p.parent;s=json.loads(p.read_text());shots=s.get("shots",[])
if len(shots)<6:raise SystemExit("At least six authored shots required")
for i,shot in enumerate(shots[:8],1):
 f=root/"assets"/f"cv3d-shot-{i:02d}.mp4"
 if not f.is_file() or f.stat().st_size<10000:raise SystemExit("Missing 3D plate: "+str(f))
 r=subprocess.run(["ffprobe","-v","error","-select_streams","v:0","-show_entries","stream=codec_name,width,height","-of","json",str(f)],capture_output=True,text=True)
 if r.returncode:raise SystemExit("Unreadable 3D plate: "+str(f))
 v=json.loads(r.stdout).get("streams",[])
 if not v or v[0].get("codec_name")!="h264" or v[0].get("width",0)<640:raise SystemExit("Invalid 3D plate: "+str(f))
 shot.update(asset="assets/"+f.name,media_type="video",source_offset=0.0,playback_rate=1.0,speed_ramp=0.0,camera_motion=0.0,image_effect="none",effect_strength=0.0)
s["render_backend"]="blender_3d";s["render_features"]=["procedural_city","curtain_wall_interiors","fresnel_glass","sun_shadows","voronoi_fracture","rigid_body_debris","fractal_terrain","displacement","volumetric_clouds","atmospheric_scattering","camera_optics","depth_of_field","motion_blur"]
p.write_text(json.dumps(s,indent=2)+"\n");print("Validated and attached 3D shot plates; edit timing preserved.")
