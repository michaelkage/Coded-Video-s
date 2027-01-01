# AGENTS.md — Coded-Video-s

## Mission
Build a deterministic audio-reactive video pipeline with a Blood procedural kernel, Rust native/WASM renderer, audio analysis, and a static GitHub Pages player.

## Engineering rules
- Work directly on main; do not create branches.
- Never claim a build or deployment passed unless its result is inspected.
- Keep generated media, WASM binaries, caches, and secrets out of Git.
- Blood is pre-alpha: pin the toolchain and keep its ABI boundary tiny.
- Rust owns media I/O, audio analysis, frame scheduling, and encoding. Blood owns pure procedural visual math.
- Native and browser outputs consume the same scene metadata, caption timeline, and audio envelope format.
- Validate dimensions, duration, URLs, paths, and output locations.
- Optional APIs must fail clearly; offline builds must not require ElevenLabs.
- Update README when behavior or commands change.

## Canonical commands
cargo test --manifest-path rust-engine/Cargo.toml
cargo run --manifest-path rust-engine/Cargo.toml -- validate scenes/forged-in-code/scene.json
cargo run --release --manifest-path rust-engine/Cargo.toml -- render scenes/forged-in-code/scene.json --output out/forged-in-code.mp4

## Boundaries
Blood exports a pure scalar pulse function. Rust owns frame buffers and FFmpeg. The browser owns playback controls and MediaRecorder. The cross-language ABI is intentionally narrow.
