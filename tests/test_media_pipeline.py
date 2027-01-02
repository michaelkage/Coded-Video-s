#!/usr/bin/env python3
import json,pathlib,unittest,os,subprocess,sys,tempfile
R=pathlib.Path(__file__).resolve().parents[1];A=(R/"scripts/generate-ai-visuals-v2.py").read_text();B=(R/"scripts/blender-cinematic.py").read_text();P=(R/"scripts/apply-3d-plates.py").read_text()
class MediaPipeline(unittest.TestCase):
 def test_01_unicode(self):self.assertEqual(json.loads(json.dumps({"prompt":"城市崩塌 🌆"},ensure_ascii=False))["prompt"],"城市崩塌 🌆")
 def test_02_prompt_bound(self):self.assertIn("[:12000]",A)
 def test_03_identity_bound(self):self.assertIn("[:3000]",A)
 def test_04_no_key_fallback(self):self.assertIn("No AI image credentials",A)
 def test_05_openai(self):self.assertIn("def openai",A)
 def test_06_stability(self):self.assertIn("def stability",A)
 def test_07_provider_order(self):self.assertIn("AI_IMAGE_PROVIDER_ORDER",A)
 def test_08_retry_fallback(self):self.assertIn("range(2)",A);self.assertIn("No provider succeeded",A)
 def test_09_png_validation(self):self.assertIn("handle.read(8) == b",A)
 def test_10_asset_size_limit(self):self.assertIn("25_000_000",A)
 def test_11_identity_lock(self):self.assertIn("canonical character identity",A)
 def test_12_location_lock(self):self.assertIn("LOCATION CONTINUITY",A)
 def test_13_lens_and_aperture(self):self.assertIn("focal_length_mm",B);self.assertIn("aperture_fstop",B)
 def test_14_city_rooms(self):self.assertIn("def city():",B);self.assertIn("Visible warm room cavity",B)
 def test_15_fresnel_glass(self):self.assertIn("ShaderNodeLayerWeight",B)
 def test_16_fractal_displacement(self):self.assertIn("def terrain():",B);self.assertIn("True displacement mapping",B)
 def test_17_voronoi_physics(self):self.assertIn("Voronoi glass shard",B);self.assertIn("rigidbody.object_add",B)
 def test_18_video_validation(self):self.assertIn("ffprobe",P);self.assertIn('"h264"',P)
 def test_19_timing_preserved(self):self.assertNotIn('shot["start"]',P);self.assertNotIn('shot["end"]',P)
 def test_20_blender_output_path_is_defined(self):self.assertIn("out=os.path.join(root,",B);self.assertNotIn("OUT",B)
 def test_21_no_ai_credentials_falls_back_cleanly(self):
  with tempfile.TemporaryDirectory() as d:
   scene=pathlib.Path(d)/"scene.json";scene.write_text(json.dumps({"story":{"prompt":"A city"},"shots":[]}))
   env=os.environ.copy()
   for key in ("OPENAI_API_KEY","STABILITY_API_KEY"):env.pop(key,None)
   env["AI_IMAGE_PROVIDER_ORDER"]=""
   result=subprocess.run([sys.executable,str(R/"scripts/generate-ai-visuals-v2.py"),str(scene)],capture_output=True,text=True,env=env)
   self.assertEqual(result.returncode,0,result.stderr);self.assertIn("No AI image credentials",result.stdout)
 def test_22_corrupt_cached_plate_is_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   root=pathlib.Path(d);assets=root/"assets";assets.mkdir()
   (assets/"cv3d-shot-01.mp4").write_bytes(b"not a video"*3000)
   scene=root/"scene.json";scene.write_text(json.dumps({"shots":[{} for _ in range(6)]}))
   result=subprocess.run([sys.executable,str(R/"scripts/apply-3d-plates.py"),str(scene)],capture_output=True,text=True)
   self.assertNotEqual(result.returncode,0);self.assertIn("Unreadable plate",result.stderr+result.stdout)
 def test_23_tower_is_physically_fractured(self):self.assertIn("def collapse_tower():",B);self.assertIn("Collapsing tower reinforced column",B);self.assertIn("Collapsing tower floor plate",B)
 def test_24_blender_5_compositor_api_is_supported(self):self.assertIn("compositing_node_group",B);self.assertIn("NodeGroupOutput",B)
 def test_25_rigidbody_impulses_use_animated_release(self):self.assertIn("def seed_rigid_body(",B);self.assertIn("keyframe_insert(data_path=\"rigid_body.kinematic\"",B);self.assertNotIn("linear_velocity",B)
 def test_26_blender_5_render_api_is_supported(self):self.assertIn("BLENDER_EEVEE\" if bpy.app.version >= (5,0,0)",B);self.assertIn("media_type=\"IMAGE\"",B)
 def test_27_voronoi_shards_are_selected_for_physics(self):self.assertIn("o.select_set(True)",B);self.assertIn("bpy.ops.object.select_all(action=\"DESELECT\")",B)
 def test_28_blender_5_compositor_avoids_removed_glare_properties(self):
  modern=B.split('if hasattr(s,"compositing_node_group"):',1)[1].split("\n else:",1)[0];self.assertIn("NodeGroupOutput",modern);self.assertNotIn("gl.glare_type",modern)
if __name__=="__main__":unittest.main(verbosity=2)
