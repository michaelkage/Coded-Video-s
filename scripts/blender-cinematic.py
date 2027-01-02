#!/usr/bin/env python3
"""Blender cinematic 3D plate generator with procedural city, terrain, bridge and fracture."""
import bpy,math,os,json,random,subprocess,hashlib
from mathutils import Vector
from math import sin,cos,pi
root=os.getenv("CV_ROOT",os.getcwd());out=os.path.join(root,"scenes/forged-in-code/assets");os.makedirs(out,exist_ok=True)
W=int(os.getenv("CV_3D_WIDTH","960"));H=int(os.getenv("CV_3D_HEIGHT","540"));FPS=int(os.getenv("CV_3D_FPS","24"));N=int(os.getenv("CV_3D_FRAMES","72"));random.seed(73191)
def mat(n,c,metal=0,rough=.4,trans=0,em=0):
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get("Principled BSDF");p.inputs["Base Color"].default_value=(*c,1);p.inputs["Metallic"].default_value=metal;p.inputs["Roughness"].default_value=rough
 if "Transmission Weight" in p.inputs:p.inputs["Transmission Weight"].default_value=trans
 elif "Transmission" in p.inputs:p.inputs["Transmission"].default_value=trans
 if em:p.inputs["Emission Color"].default_value=(*c,1);p.inputs["Emission Strength"].default_value=em
 if "glass" in n.lower():
  lw=m.node_tree.nodes.new("ShaderNodeLayerWeight");r=m.node_tree.nodes.new("ShaderNodeValToRGB");r.color_ramp.elements[0].color=(.06,.06,.06,1);r.color_ramp.elements[1].color=(.3,.3,.3,1);m.node_tree.links.new(lw.outputs["Facing"],r.inputs["Fac"]);m.node_tree.links.new(r.outputs["Color"],p.inputs["Roughness"])
 return m
def box(n,l,d,m,b=0):
 bpy.ops.mesh.primitive_cube_add(size=1,location=l);o=bpy.context.object;o.name=n;o.dimensions=d;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 if m:o.data.materials.append(m)
 if b:q=o.modifiers.new("Edge bevel","BEVEL");q.width=b;q.segments=3;o.modifiers.new("Weighted normals","WEIGHTED_NORMAL")
 return o
def setup():
 global concrete,steel,glass,room,road,rock,water,gold
 concrete=mat("Weathered concrete",(.19,.23,.25),.18,.72);steel=mat("Anodized steel",(.025,.045,.06),.82,.25);glass=mat("Fresnel curtain glass",(.055,.2,.28),.72,.12,.22);room=mat("Warm interior room", (1,.43,.13),.12,.3,0,2.2);road=mat("Asphalt",(.035,.045,.05),.05,.92);rock=mat("Mountain stone",(.18,.21,.2),.05,.88);water=mat("River water",(.018,.11,.16),.48,.12,.35);gold=mat("Brushed titanium",(.42,.29,.14),.86,.22)
 s=bpy.context.scene;s.render.engine="BLENDER_EEVEE" if bpy.app.version >= (5,0,0) else "BLENDER_EEVEE_NEXT";s.render.resolution_x=W;s.render.resolution_y=H;s.render.fps=FPS;s.frame_end=N;s.view_settings.view_transform="AgX"
 # Keep headless software-EGL rendering practical while preserving high-quality EEVEE output.
 if hasattr(s,"eevee") and hasattr(s.eevee,"taa_render_samples"):s.eevee.taa_render_samples=max(8,min(32,int(os.getenv("CV_3D_SAMPLES","4"))))
 if hasattr(s,"eevee") and hasattr(s.eevee,"volumetric_samples"):s.eevee.volumetric_samples=max(8,min(32,int(os.getenv("CV_3D_VOLUME_SAMPLES","8"))))
 if hasattr(s.render.image_settings,"media_type"):s.render.image_settings.media_type="IMAGE"
 s.render.image_settings.file_format="PNG";s.render.image_settings.color_mode="RGBA"
 w=bpy.data.worlds.new("Blue-hour sky");s.world=w;w.use_nodes=True;w.node_tree.nodes["Background"].inputs["Color"].default_value=(.025,.055,.095,1);w.node_tree.nodes["Background"].inputs["Strength"].default_value=.35
 bpy.ops.object.light_add(type="SUN",location=(0,-15,35));sun=bpy.context.object;sun.data.energy=3;sun.data.angle=math.radians(.35);sun.rotation_euler=(.42,-.56,-.49)
 if hasattr(sun.data,"use_shadow"):sun.data.use_shadow=True
 if hasattr(sun.data,"shadow_cascade_count"):sun.data.shadow_cascade_count=4
 if hasattr(sun.data,"shadow_cascade_max_distance"):sun.data.shadow_cascade_max_distance=180
 bpy.ops.object.light_add(type="AREA",location=(4,-18,18));fill=bpy.context.object;fill.data.energy=1800;fill.data.shape="DISK";fill.data.size=12;fill.rotation_euler=(Vector((0,0,7))-fill.location).to_track_quat("-Z","Y").to_euler()
 if hasattr(s,"compositing_node_group"):
  nt=bpy.data.node_groups.new("Cinematic compositor","CompositorNodeTree");s.compositing_node_group=nt;nt.interface.new_socket(name="Image",in_out="OUTPUT",socket_type="NodeSocketColor");rl=nt.nodes.new("CompositorNodeRLayers");co=nt.nodes.new("NodeGroupOutput");nt.links.new(rl.outputs["Image"],co.inputs["Image"])
 else:
  s.use_nodes=True;nt=s.node_tree;nt.nodes.clear();rl=nt.nodes.new("CompositorNodeRLayers");gl=nt.nodes.new("CompositorNodeGlare");gl.glare_type="FOG_GLOW";co=nt.nodes.new("CompositorNodeComposite");nt.links.new(rl.outputs["Image"],gl.inputs["Image"]);nt.links.new(gl.outputs["Image"],co.inputs["Image"])
 s.render.use_motion_blur=True;s.render.motion_blur_shutter=.35
 vm=mat("Atmospheric volume",(.2,.3,.4));vm.use_nodes=True;nt=vm.node_tree;nt.nodes.clear();o=nt.nodes.new("ShaderNodeOutputMaterial");v=nt.nodes.new("ShaderNodeVolumePrincipled");v.inputs["Density"].default_value=.006;v.inputs["Anisotropy"].default_value=.4;nt.links.new(v.outputs["Volume"],o.inputs["Volume"]);bpy.ops.mesh.primitive_cube_add(size=2,location=(0,0,24));f=bpy.context.object;f.scale=(180,180,65);f.data.materials.append(vm)
 return s
def building(x,y,w,d,h,n,hero=False):
 box("Tower structural core",(x,y,h/2),(w,d,h),concrete,.12);floors=max(3,int(h/4.5));fh=h/floors
 for f in range(floors):
  z=f*fh+fh/2
  for side in range(4):
   count=max(2,int((w if side<2 else d)/2.6))
   for j in range(count):
    u=(j+.5)/count-.5
    if side==0:p=(x+u*w,y-d/2-.04,z);dim=(w/count*.8,.06,fh*.68)
    elif side==1:p=(x+u*w,y+d/2+.04,z);dim=(w/count*.8,.06,fh*.68)
    elif side==2:p=(x-w/2-.04,y+u*d,z);dim=(.06,d/count*.8,fh*.68)
    else:p=(x+w/2+.04,y+u*d,z);dim=(.06,d/count*.8,fh*.68)
    box("Curtain wall glazing",p,dim,glass,.02)
    if random.random()<(.5 if hero else .16):box("Visible warm room cavity",(p[0],p[1],z),(dim[0]*.7,dim[1]*.2,fh*.4),room,.01)
  box("Floor reveal",(x,y,f*fh),(w+.15,d+.15,.12),steel,.02)
 if hero:box("Rooftop mechanical plant",(x,y,h+.8),(w*.6,d*.6,1.6),steel,.1)
def city():
 box("City foundation",(0,0,-.5),(100,100,1),road)
 for i in range(-2,3):
  box("Avenue",(i*13,0,.01),(5,100,.04),steel);box("Cross street",(0,i*13,.02),(100,5,.04),steel)
  for y in range(-45,46,7):box("Lane marking",(i*13,y,.05),(.12,2,.02),gold)
 n=0
 for x in range(-1,2):
  for y in range(-1,2):
   if x==0 and y==0:continue
   building(x*13+random.uniform(-1,1),y*13+random.uniform(-1,1),random.uniform(6,9),random.uniform(6,9),random.uniform(10,34),n,n%7==2);n+=1
 # Distant skyline towers stay lightweight behind the detailed foreground blocks.
 for gx in (-2,2):
  for gy in range(-2,3):
   h=random.uniform(24,48);box("Distant skyline tower",(gx*13,gy*13,h/2),(random.uniform(7,10),random.uniform(7,10),h),steel,.08)
 for gy in (-2,2):
  for gx in (-1,0,1):
   h=random.uniform(18,36);box("Distant skyline tower",(gx*13,gy*13,h/2),(random.uniform(7,10),random.uniform(7,10),h),concrete,.08)
 for y in (-18,18):
  box("Elevated transit deck",(0,y,5),(96,2.4,.55),concrete,.12)
  for x in range(-44,45,8):box("Transit pier",(x,y,2.4),(.65,.75,4.8),steel,.06)
def terrain():
 nx=72;ny=72;verts=[];faces=[]
 def noise(x,y):return sum(a*sin(f*x*.19+sin(y*.11))*cos(f*y*.16+sin(x*.13)) for f,a in ((1,.9),(2,.46),(4,.24),(8,.12),(16,.055)))
 for j in range(ny+1):
  y=(j/ny-.5)*100
  for i in range(nx+1):
   x=(i/nx-.5)*100;verts.append((x,y,max(0,abs(noise(x,y))*9+max(0,noise(x*.35,y*.35))*13-2.3)))
 for j in range(ny):
  for i in range(nx):
   a=j*(nx+1)+i;faces.append((a,a+1,a+nx+2,a+nx+1))
 me=bpy.data.meshes.new("Fractal terrain mesh");me.from_pydata(verts,[],faces);me.update();o=bpy.data.objects.new("Multi-octave mountain range",me);bpy.context.collection.objects.link(o);me.materials.append(rock)
 for p in me.polygons:p.use_smooth=True
 o.modifiers.new("Terrain subdivision","SUBSURF");t=bpy.data.textures.new("Eroded stone displacement",type="CLOUDS");d=o.modifiers.new("True displacement mapping","DISPLACE");d.texture=t;d.strength=1.25
 box("River basin",(0,0,-.8),(100,13,.4),water)
 for y in (-8,8):box("Stone river bank",(0,y,-.1),(100,3,.8),rock,.2)
def bridge():
 box("Cable stayed bridge deck",(0,0,12),(82,9,1.15),concrete,.25)
 for x in (-27,27):
  for y in (-2.7,2.7):box("Bridge pylon",(x,y,24),(1.25,1.25,25),steel,.15)
  box("Pylon crossbeam",(x,0,34),(7,1.4,1.5),gold,.12)
  for side in (-1,1):
   for i in range(12):
    end=x+side*(i+1)*2.2;o=box("Tension cable",((x+end)/2,0,18+i*.65),(.075,.075,math.sqrt((end-x)**2+14**2)),gold);o.rotation_euler[1]=math.atan2(end-x,14)
 for x in range(-39,40,3):
  for y in (-4.2,4.2):box("Bridge guard post",(x,y,13.3),(.18,.18,2.1),steel,.03)
def seed_rigid_body(obj,linear=(0,0,0),angular=(0,0,0)):
 rb=obj.rigid_body;rb.kinematic=True;rb.keyframe_insert(data_path="kinematic",frame=1)
 obj.keyframe_insert(data_path="location",frame=1);obj.keyframe_insert(data_path="rotation_euler",frame=1)
 obj.location+=Vector(linear)/max(FPS,1);obj.rotation_euler.x+=angular[0]/max(FPS,1);obj.rotation_euler.y+=angular[1]/max(FPS,1);obj.rotation_euler.z+=angular[2]/max(FPS,1)
 obj.keyframe_insert(data_path="location",frame=2);obj.keyframe_insert(data_path="rotation_euler",frame=2)
 rb.kinematic=False;o.keyframe_insert(data_path="rigid_body.kinematic",frame=2)

def collapse_tower():
 if bpy.context.scene.rigidbody_world is None:bpy.ops.rigidbody.world_add()
 # A six-storey structural frame is assembled from independent columns, beams and floor plates.
 # Every member has mass and angular momentum, so the whole frame buckles under gravity and impact.
 for floor in range(6):
  z=2.2+floor*4.6
  for x in (-5.1,5.1):
   for y in (-4.1,4.1):
    o=box("Collapsing tower reinforced column",(x,y,z),(1.05,1.05,4.35),concrete,.08);bpy.context.view_layer.objects.active=o;bpy.ops.rigidbody.object_add();o.rigid_body.mass=18;o.rigid_body.friction=.78;o.rigid_body.restitution=.06;seed_rigid_body(o,(x*.16,random.uniform(-1.2,1.2),random.uniform(-1.5,.5)),(random.uniform(-1.4,1.4),random.uniform(-1.4,1.4),random.uniform(-1.4,1.4)))
  for y in (-4.1,4.1):
   beam=box("Collapsing tower cross beam",(0,y,z+2.05),(10.2,.75,.8),steel,.08);bpy.context.view_layer.objects.active=beam;bpy.ops.rigidbody.object_add();beam.rigid_body.mass=24;beam.rigid_body.friction=.7;seed_rigid_body(beam,(random.uniform(-2,2),random.uniform(-1,1),-1.0),(random.uniform(-1,1),random.uniform(-1,1),random.uniform(-1,1)))
  slab=box("Collapsing tower floor plate",(0,0,z+2.25),(10.5,8.5,.32),concrete,.08);bpy.context.view_layer.objects.active=slab;bpy.ops.rigidbody.object_add();slab.rigid_body.mass=38;slab.rigid_body.friction=.8;seed_rigid_body(slab,(random.uniform(-1,1),random.uniform(-1,1),-1.5),(random.uniform(-.8,.8),random.uniform(-.8,.8),random.uniform(-.8,.8)))

def fracture():
 if bpy.context.scene.rigidbody_world is None:bpy.ops.rigidbody.world_add()
 world=bpy.context.scene.rigidbody_world;world.substeps_per_frame=8;world.solver_iterations=20
 floor=box("Debris collision floor",(0,0,-.5),(120,120,1),road);bpy.context.view_layer.objects.active=floor;bpy.ops.rigidbody.object_add();floor.rigid_body.type="PASSIVE"
 w,h,n=11.6,24,54;seeds=[(random.uniform(-w/2,w/2),random.uniform(-h/2,h/2)) for _ in range(n)]
 def clip(poly,a,b,c):
  out=[]
  for i,p in enumerate(poly):
   q=poly[(i+1)%len(poly)];fp=a*p[0]+b*p[1]-c;fq=a*q[0]+b*q[1]-c
   if fp<=0:out.append(p)
   if (fp<0<fq) or (fq<0<fp):
    t=fp/(fp-fq);out.append((p[0]+t*(q[0]-p[0]),p[1]+t*(q[1]-p[1])))
  return out
 for i,(sx,sy) in enumerate(seeds):
  poly=[(-w/2,-h/2),(w/2,-h/2),(w/2,h/2),(-w/2,h/2)]
  for j,(tx,ty) in enumerate(seeds):
   if i==j:continue
   poly=clip(poly,tx-sx,ty-sy,(tx*tx+ty*ty-sx*sx-sy*sy)/2)
   if len(poly)<3:break
  if len(poly)<3:continue
  me=bpy.data.meshes.new("Voronoi glass shard");me.from_pydata([(x,-5.12,18+y) for x,y in poly],[],[tuple(range(len(poly)))]);me.update();o=bpy.data.objects.new(f"Fractured shard {i}",me);bpy.context.collection.objects.link(o);me.materials.append(glass);o.modifiers.new("Glass thickness","SOLIDIFY")
  bpy.ops.object.select_all(action="DESELECT");o.select_set(True);bpy.context.view_layer.objects.active=o;bpy.ops.rigidbody.object_add();o.rigid_body.mass=random.uniform(.2,1.7);o.rigid_body.friction=.58;seed_rigid_body(o,(random.uniform(-8,8),random.uniform(-4,4),random.uniform(2,12)),(random.uniform(-7,7),random.uniform(-7,7),random.uniform(-7,7)))
 for i in range(20):
  o=box("Fractured structural concrete debris",(random.uniform(-7,7),random.uniform(-7,7),random.uniform(7,32)),(random.uniform(.8,2.6),random.uniform(.7,2),random.uniform(.7,2.8)),concrete,.1);bpy.context.view_layer.objects.active=o;bpy.ops.rigidbody.object_add();o.rigid_body.mass=random.uniform(2,12);o.rigid_body.friction=.72;o.rigid_body.restitution=.08;seed_rigid_body(o,(random.uniform(-5,5),random.uniform(-3,3),random.uniform(-1,4)),(random.uniform(-3,3),random.uniform(-3,3),random.uniform(-3,3)))

def add_ai_billboard(i,shot,data):
 story=str(data.get("story",{}).get("prompt",""))[:12000];continuity=data.get("continuity",{});story_config=data.get("story",{});character=str(continuity.get("character_description",story_config.get("character_description","")))[:3000];location=str(continuity.get("location_description",story_config.get("location_description","")))[:3000]
 title=str(shot.get("title",""));purpose=str(shot.get("purpose",""))[:3000]
 digest=hashlib.sha256(json.dumps([story,title,purpose,character,location],ensure_ascii=False).encode()).hexdigest()[:16]
 path=os.path.join(out,f"ai-shot-{i:02d}-{digest}.png")
 if not os.path.isfile(path):return
 image=bpy.data.images.load(path,check_existing=True);m=bpy.data.materials.new(f"AI generated story visual {i}");m.use_nodes=True;nodes=m.node_tree.nodes;links=m.node_tree.links;p=nodes.get("Principled BSDF");tex=nodes.new("ShaderNodeTexImage");tex.image=image;links.new(tex.outputs["Color"],p.inputs["Base Color"]);links.new(tex.outputs["Color"],p.inputs["Emission Color"]);p.inputs["Emission Strength"].default_value=.35
 bpy.ops.mesh.primitive_plane_add(size=1,location=(0,-4.16,17));screen=bpy.context.object;screen.name="Scene-specific AI visual | emissive architectural display";screen.dimensions=(7.2,4.6,1);screen.rotation_euler[0]=math.radians(90);screen.data.materials.append(m)

def render(i,title,mode,shot,data):
 plate=os.path.join(out,f"cv3d-shot-{i:02d}.mp4")
 if os.path.isfile(plate) and os.path.getsize(plate)>10000:
  cached=subprocess.run(["ffprobe","-v","error","-select_streams","v:0","-show_entries","stream=codec_name,width,height","-of","json",plate],capture_output=True,text=True)
  try:
   streams=json.loads(cached.stdout).get("streams",[])
   if cached.returncode==0 and streams and streams[0].get("codec_name")=="h264" and streams[0].get("width",0)>=640:print("Reusing cached 3D plate",i,flush=True);return
  except Exception:pass
 bpy.ops.wm.read_factory_settings(use_empty=True);s=setup()
 if mode in ("city","hybrid","destruction"):city()
 if mode in ("terrain","bridge","hybrid"):
  terrain();bridge()
  for j in range(4):
   bpy.ops.mesh.primitive_uv_sphere_add(segments=20,ring_count=10,radius=1,location=(random.uniform(-40,40),random.uniform(25,45),random.uniform(20,30)));o=bpy.context.object;o.name="Volumetric cloud";o.scale=(12,7,3);m=mat("Cloud density",(.2,.3,.4));nt=m.node_tree;nt.nodes.clear();q=nt.nodes.new("ShaderNodeOutputMaterial");v=nt.nodes.new("ShaderNodeVolumePrincipled");v.inputs["Density"].default_value=.04;nt.links.new(v.outputs["Volume"],q.inputs["Volume"]);o.data.materials.append(m)
 if mode=="destruction" or (mode=="hybrid" and i in (5,7)):collapse_tower();fracture()
 elif mode=="city" or mode=="hybrid":building(0,0,10,8,28,998,True)
 if mode in ("city","destruction","hybrid"):add_ai_billboard(i,shot,data)
 target=(0,0,11) if mode=="terrain" else (0,0,15) if mode=="bridge" else (0,0,16) if mode=="destruction" else (0,0,12);loc=(44,-65,36) if mode=="terrain" else (38,-48,25) if mode=="bridge" else (34,-47,24) if mode=="destruction" else (36,-48,28);lens=32 if mode=="terrain" else 48 if mode=="bridge" else 52 if mode=="destruction" else 44
 bpy.ops.object.camera_add(location=loc);cam=bpy.context.object;cam.data.lens=lens;cam.data.dof.use_dof=True;cam.data.dof.focus_distance=(Vector(target)-cam.location).length;cam.data.dof.aperture_fstop=2.8 if i in (1,6) else 4;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat("-Z","Y").to_euler();s.camera=cam;base=cam.rotation_euler.copy()
 for f in (1,N):
  t=(f-1)/(N-1);cam.location=Vector(loc)+Vector((-8*t,4*sin(t*pi),2.5*sin(t*pi*.8)));cam.rotation_euler=base;cam.keyframe_insert(data_path="location",frame=f);cam.keyframe_insert(data_path="rotation_euler",frame=f)
 s.frame_set(1);s.render.filepath=os.path.join(out,f"cv3d-{i:02d}-")
 if s.rigidbody_world:s.rigidbody_world.point_cache.frame_start=1;s.rigidbody_world.point_cache.frame_end=N
 bpy.ops.render.render(animation=True);prefix=os.path.join(out,f"cv3d-{i:02d}-")
 subprocess.run(["ffmpeg","-hide_banner","-loglevel","error","-y","-framerate",str(FPS),"-start_number","1","-i",prefix+"%04d.png","-c:v","libx264","-preset","veryfast","-crf","19","-pix_fmt","yuv420p","-movflags","+faststart",os.path.join(out,f"cv3d-shot-{i:02d}.mp4")],check=True)
 for n in os.listdir(out):
  if n.startswith(f"cv3d-{i:02d}-") and n.endswith(".png"):os.remove(os.path.join(out,n))
 print("3D plate",i,title,mode,flush=True)
def main():
 data=json.loads(open(os.getenv("SCENE_PATH","scenes/forged-in-code/generated-scene.json")).read());auth=data.get("shots",[]);defs=[("CITY WAKES","city"),("CITY SCALE","city"),("THE BRIDGE","bridge"),("MOUNTAIN RANGE","terrain"),("PRESSURE BUILDS","hybrid"),("THE FRACTURE","destruction"),("THE COLLAPSE","hybrid"),("NEW WORLD","terrain")];manifest=[]
 for i,(title,mode) in enumerate(defs,1):
  sh=auth[i-1] if i<=len(auth) else {};txt=(sh.get("title",title)+" "+sh.get("purpose","")+" "+data.get("story",{}).get("prompt","")).lower()
  if any(k in txt for k in ("mountain","terrain","valley","river","landscape")):mode="terrain"
  elif "bridge" in txt:mode="bridge"
  elif any(k in txt for k in ("destroy","collapse","fracture","shatter","crash","explosion")):mode="destruction"
  elif any(k in txt for k in ("city","tower","building","urban","skyscraper")):mode="city"
  title=sh.get("title",title);manifest.append({"shot":i,"title":title,"mode":mode,"angle":"low three-quarter aerial","focal_length_mm":32 if mode=="terrain" else 48 if mode=="bridge" else 52 if mode=="destruction" else 44,"aperture_fstop":2.8 if i in (1,6) else 4.0,"light_direction":"hard sun upper-left, cool sky fill"});render(i,title,mode,sh,data)
 json.dump(manifest,open(os.path.join(out,"cinematic-camera-manifest.json"),"w"),indent=2)
if __name__=="__main__":main()
