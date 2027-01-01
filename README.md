# Coded-Video-s

An audio-reactive video generator built around a small Blood procedural kernel, a Rust rendering/audio pipeline, and a static browser previewer.

## Current implementation

- Scene metadata and caption timeline for “Rust & Blood: Forged in Code”.
- Blood scalar visual-response kernel with a WebAssembly build workflow.
- Rust scene validation, WAV FFT analysis, deterministic RGBA frame generation, caption drawing, and FFmpeg MP4 encoding.
- Rust WebAssembly bindings for browser-side frame rendering.
- Static GitHub Pages player with timeline controls, local audio input, captions toggle, volume, and WebM canvas recording.
- CI for Rust native/WASM builds and Blood compilation; Pages workflow builds assets and renders the starter scene.

## Requirements

- Rust stable and Cargo.
- FFmpeg with libx264 and AAC encoders for native MP4 output.
- Blood compiler and wasm-ld for the procedural kernel.
- A modern browser for the previewer and MediaRecorder.

## Build and run

```sh
cargo fmt --manifest-path rust-engine/Cargo.toml
cargo test --manifest-path rust-engine/Cargo.toml
cargo run --manifest-path rust-engine/Cargo.toml -- validate scenes/forged-in-code/scene.json
cargo run --release --manifest-path rust-engine/Cargo.toml -- render scenes/forged-in-code/scene.json --output out/forged-in-code.mp4
```

The native audio analyzer currently accepts WAV input. Convert MP3 or other formats first:

```sh
ffmpeg -i input.mp3 -ar 48000 -ac 2 assets/audio/input.wav
```

To analyze a WAV file into 60 Hz frequency envelopes:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- analyze assets/audio/input.wav --fps 60 --output scenes/forged-in-code/audio_data.json
```

## Blood kernel

Install Blood from https://blood-lang.org/install.sh, then:

```sh
blood check blood-engine/
blood build blood_engine.main --target wasm32-unknown-unknown --cdylib -o blood_engine.wasm
```

Blood is pre-alpha, so the CI workflow uses its installer and checks the compiler on every build. The exported ABI is intentionally limited to a pure pulse-gain function.

## Browser preview

Open docs/index.html locally or enable GitHub Pages with the GitHub Actions deployment workflow. The page uses a JavaScript source-preview fallback if the generated Rust WASM module is unavailable. The browser recorder produces WebM; native FFmpeg produces MP4.

## Current limitations

- Audio input for native rendering is WAV; MP3 decoding is not built into Rust.
- ElevenLabs and Whisper are documented extension points, not yet wired into the CLI.
- Word-level timestamps for imported/generated audio must currently be supplied in captions.json.
- The browser UI currently includes one starter scene; its preview fallback is procedural JavaScript, while the Rust WASM package is built for subsequent integration.
- The CI pipeline is the authoritative build environment because the current editing runtime does not include Rust or the Blood compiler.

## Project structure

- blood-engine: pure Blood visual math
- rust-engine: Rust renderer, WAV FFT analyzer, captions, CLI, WASM exports
- scenes: scene configuration and timeline data
- docs: static previewer and generated manifest
- .github/workflows: CI and GitHub Pages build/deployment
