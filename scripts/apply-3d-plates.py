#!/usr/bin/env python3
"""Attach validated Blender plates only where AI imagery is unavailable."""
import json
import pathlib
import subprocess
import sys

scene_path = pathlib.Path(sys.argv[1])
root = scene_path.parent
scene = json.loads(scene_path.read_text())
shots = scene.get("shots", [])
if len(shots) < 6:
    raise SystemExit("At least six authored shots required")

attached = 0
preserved_ai = 0
for index, shot in enumerate(shots[:8], 1):
    plate = root / "assets" / f"cv3d-shot-{index:02d}.mp4"
    if not plate.is_file() or plate.stat().st_size < 10000:
        raise SystemExit("Missing 3D plate: " + str(plate))
    probe = subprocess.run(
        ["ffprobe", "-v", "error", "-select_streams", "v:0",
         "-show_entries", "stream=codec_name,width,height", "-of", "json", str(plate)],
        capture_output=True, text=True
    )
    if probe.returncode:
        raise SystemExit("Unreadable 3D plate: " + str(plate))
    streams = json.loads(probe.stdout).get("streams", [])
    if not streams or streams[0].get("codec_name") != "h264" or streams[0].get("width", 0) < 640:
        raise SystemExit("Invalid 3D plate: " + str(plate))

    # A valid Gemini still is the selected shot asset; don't silently replace it
    # with the procedural plate after the provider has succeeded.
    selected = root / shot.get("asset", "")
    if shot.get("ai_generated") and selected.is_file():
        shot["media_type"] = "image"
        preserved_ai += 1
        continue

    shot.update(
        asset="assets/" + plate.name,
        media_type="video",
        source_offset=0.0,
        playback_rate=1.0,
        speed_ramp=0.0,
        camera_motion=0.0,
        image_effect="none",
        effect_strength=0.0,
    )
    attached += 1

scene["render_backend"] = "blender_3d_with_ai_stills" if preserved_ai else "blender_3d"
scene["render_features"] = [
    "procedural_city", "curtain_wall_interiors", "fresnel_glass", "sun_shadows",
    "voronoi_fracture", "rigid_body_debris", "fractal_terrain", "displacement",
    "volumetric_clouds", "atmospheric_scattering", "camera_optics", "depth_of_field",
    "motion_blur", "gemini_ai_stills" if preserved_ai else "licensed_and_3d_fallback",
]
scene_path.write_text(json.dumps(scene, indent=2, ensure_ascii=False) + "\n")
print(f"Validated 3D plates: {attached} attached as fallback; {preserved_ai} generated AI stills preserved. Shot timing unchanged.")
