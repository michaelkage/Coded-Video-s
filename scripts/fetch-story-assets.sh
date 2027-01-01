#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/scenes/forged-in-code/assets"
mkdir -p "$DEST"
fetch() {
  local url="$1" output="$2"
  if [[ ! -s "$output" ]]; then
    curl -fL --retry 3 --retry-delay 2 --connect-timeout 15 --max-time 90 "$url" -o "$output.tmp"
    mv "$output.tmp" "$output"
  fi
}
fetch "https://upload.wikimedia.org/wikipedia/commons/c/c4/Macro_circuit_board.JPG" "$DEST/circuit-board.jpg"
fetch "https://upload.wikimedia.org/wikipedia/commons/9/91/Shower_of_Sparks.jpg" "$DEST/shower-of-sparks.jpg"
fetch "https://upload.wikimedia.org/wikipedia/commons/4/49/DALL%C2%B7E_2025-01-31_21.58.22_-_A_realistic_image_of_the_interior_of_a_modern_data_center._The_scene_features_long_rows_of_tall%2C_sleek_server_racks_filled_with_blinking_LED_lights._T.webp" "$DEST/data-center.webp"
fetch "https://upload.wikimedia.org/wikipedia/commons/8/83/Aluminium_melting_crucible_casting_process.jpg" "$DEST/molten-metal.jpg"
fetch "https://upload.wikimedia.org/wikipedia/commons/d/d0/Welding.webm" "$DEST/welding.webm"
if [[ ! -s "$DEST/data-center.jpg" || "$DEST/data-center.webp" -nt "$DEST/data-center.jpg" ]]; then
  ffmpeg -hide_banner -loglevel error -y -i "$DEST/data-center.webp" -q:v 3 "$DEST/data-center.jpg"
fi
for file in circuit-board.jpg shower-of-sparks.jpg data-center.jpg molten-metal.jpg welding.webm; do
  test -s "$DEST/$file" || { echo "Missing story asset: $file" >&2; exit 1; }
done
echo "Fetched four licensed still images and one licensed video shot."
