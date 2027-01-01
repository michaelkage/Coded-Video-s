# Coded-Video-s

An audio-reactive video generator built around a Blood procedural kernel, a Rust rendering/audio pipeline, and a static browser previewer.

## Implemented

- Scene metadata and caption timeline for Rust & Blood: Forged in Code.
- Blood scalar visual-response kernel with a WebAssembly build.
- Rust scene validation, procedural WAV fallback, WAV FFT analysis, deterministic RGBA frame generation, caption drawing, and FFmpeg MP4 encoding.
- Rust WebAssembly bindings for browser-side frame rendering.
- Static GitHub Pages player with transport controls, local audio input, live Web Audio frequency analysis, captions toggle, volume, and WebM canvas recording.
- CI for Rust native/WASM builds and Blood compilation; Pages workflow builds the artifacts and renders the starter scene.

## Requirements

- Rust stable and Cargo.
- FFmpeg with libx264 and AAC encoders for native MP4 output.
- Blood 0.0.28 and wasm-ld for the procedural kernel.
- A modern browser for preview and MediaRecorder.

## Build and run

```sh
cargo test --manifest-path rust-engine/Cargo.toml
cargo run --manifest-path rust-engine/Cargo.toml -- validate scenes/forged-in-code/scene.json
cargo run --release --manifest-path rust-engine/Cargo.toml -- render scenes/forged-in-code/scene.json --output out/forged-in-code.mp4
```

The starter scene generates a 48 kHz procedural WAV automatically when its audio file is absent. For imported audio, the native analyzer accepts WAV. Convert other formats first:

```sh
ffmpeg -i input.mp3 -ar 48000 -ac 2 assets/audio/input.wav
cargo run --manifest-path rust-engine/Cargo.toml -- analyze assets/audio/input.wav --fps 60 --output scenes/forged-in-code/audio_data.json
```

## Blood kernel

Install Blood from https://blood-lang.org/install.sh and use version 0.0.28:

```sh
blood check blood-engine/
blood build blood_engine.main --target wasm32-unknown-unknown --cdylib -o blood_engine.wasm
```

Blood is pre-alpha. The exported ABI is deliberately limited to a pure pulse-gain function; Rust owns frame memory and rendering.

## Browser preview

Open docs/index.html locally or enable GitHub Pages with the Actions deployment workflow. The page loads the generated Rust WASM module and Blood scalar kernel when available, falling back to a JavaScript procedural preview when artifacts are absent. Local audio uses Web Audio frequency analysis. Browser recording produces WebM; native FFmpeg produces MP4.

## Current limitations

- Native audio decoding accepts WAV; convert MP3 and other formats with FFmpeg first.
- ElevenLabs generation and Whisper transcription are not yet connected to the CLI.
- Imported-audio word timestamps must currently be supplied in captions.json.
- The browser UI currently exposes the starter scene; the manifest supports multiple rendered MP4 entries.
- CI is the authoritative build environment; the current editing runtime has no Rust or Blood compiler, so a local compile was not possible here.

## Layout

- blood-engine: pure Blood visual math
- rust-engine: Rust renderer, WAV FFT analyzer, captions, CLI, WASM exports
- scenes: scene configuration and timeline data
- docs: static previewer and generated manifest
- .github/workflows: CI and GitHub Pages build/deployment
