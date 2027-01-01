#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/scenes/forged-in-code/assets"
mkdir -p "$DEST"
fetch() {
  local url="$1" output="$2"
  if [[ ! -s "$output" ]]; then
    curl -fL --retry 3 --retry-delay 2 --connect-timeout 15 --max-time 120 "$url" -o "$output.tmp.jpg"
    mv "$output.tmp.jpg" "$output"
  fi
}
optimize_still() {
  local source="$1" output="$2"
  if [[ ! -s "$output" || "$source" -nt "$output" ]]; then
    ffmpeg -hide_banner -loglevel error -y -i "$source" -vf "scale=1920:1080:force_original_aspect_ratio=decrease" -q:v 3 "$output.tmp.jpg"
    mv "$output.tmp.jpg" "$output"
  fi
}
fetch "https://upload.wikimedia.org/wikipedia/commons/c/c4/Macro_circuit_board.JPG" "$DEST/circuit-board.source.jpg"
fetch "https://upload.wikimedia.org/wikipedia/commons/9/91/Shower_of_Sparks.jpg" "$DEST/shower-of-sparks.source.jpg"
fetch "https://upload.wikimedia.org/wikipedia/commons/4/49/DALL%C2%B7E_2025-01-31_21.58.22_-_A_realistic_image_of_the_interior_of_a_modern_data_center._The_scene_features_long_rows_of_tall%2C_sleek_server_racks_filled_with_blinking_LED_lights._T.webp" "$DEST/data-center.webp"
fetch "https://upload.wikimedia.org/wikipedia/commons/8/83/Aluminium_melting_crucible_casting_process.jpg" "$DEST/molten-metal.source.jpg"
fetch "https://upload.wikimedia.org/wikipedia/commons/d/d0/Welding.webm" "$DEST/welding.webm"
fetch "https://upload.wikimedia.org/wikipedia/commons/5/5a/Lunar_sun-synchronous_data_centers_02.webm" "$DEST/lunar-data-centers.webm"
optimize_still "$DEST/circuit-board.source.jpg" "$DEST/circuit-board.jpg"
optimize_still "$DEST/shower-of-sparks.source.jpg" "$DEST/shower-of-sparks.jpg"
optimize_still "$DEST/molten-metal.source.jpg" "$DEST/molten-metal.jpg"
if [[ ! -s "$DEST/data-center.jpg" || "$DEST/data-center.webp" -nt "$DEST/data-center.jpg" ]]; then
  ffmpeg -hide_banner -loglevel error -y -i "$DEST/data-center.webp" -vf "scale=1920:1080:force_original_aspect_ratio=decrease" -q:v 3 "$DEST/data-center.jpg.tmp.jpg"
  mv "$DEST/data-center.jpg.tmp.jpg" "$DEST/data-center.jpg"
fi
for file in circuit-board.jpg shower-of-sparks.jpg data-center.jpg molten-metal.jpg welding.webm lunar-data-centers.webm; do
  test -s "$DEST/$file" || { echo "Missing story asset: $file" >&2; exit 1; }
done
echo "Fetched and optimized four licensed still images and two licensed video shots."
