# Coded-Video-s

An audio-reactive video generator built around a Blood procedural kernel, a Rust rendering/audio pipeline, and a static browser previewer.

## Implemented

- Scene metadata and caption timeline for Rust & Blood: Forged in Code.
- Blood scalar visual-response kernel with a WebAssembly build.
- Rust scene validation, procedural WAV fallback, WAV FFT analysis, deterministic RGBA rendering, caption drawing, and FFmpeg MP4 encoding.
- Local WAV and HTTP(S) audio import, plus ElevenLabs timestamped TTS and sound-effect generation.
- Character alignment from ElevenLabs is grouped into timed word captions; Whisper.cpp CLI can transcribe imported audio into timed SRT-derived captions.
- Rust WebAssembly frame bindings and Blood pulse kernel integration in the browser.
- Static GitHub Pages player with live/MP4 picker, transport controls, local audio input, Web Audio analysis, captions toggle, volume, and WebM recording.
- CI for Rust native/WASM builds and Blood compilation; Pages workflow builds the artifacts and renders the starter scene.

## Requirements

- Rust stable and Cargo.
- FFmpeg with libx264, AAC, and libmp3lame encoders for native rendering and audio conversion/mixing.
- Blood 0.0.28 and wasm-ld for the procedural kernel.
- ELEVENLABS_API_KEY only when selecting the ElevenLabs audio source.
- whisper-cli only when using the Transcribe command.
- A modern browser for preview and MediaRecorder.

## Build and run

```sh
cargo test --manifest-path rust-engine/Cargo.toml
cargo run --manifest-path rust-engine/Cargo.toml -- validate scenes/forged-in-code/scene.json
cargo run --release --manifest-path rust-engine/Cargo.toml -- render scenes/forged-in-code/scene.json --output out/forged-in-code.mp4
```

The starter scene generates a 48 kHz procedural WAV automatically when its source file is absent. Imported media can be downloaded from an HTTP(S) URL by setting audio.source to url and audio.url in scene.json. Native audio is normalized to 48 kHz stereo WAV with FFmpeg.

Analyze a WAV into 60 Hz frequency envelopes:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- analyze assets/audio/input.wav --fps 60 --output scenes/forged-in-code/audio_data.json
```

Generate captions from imported audio using whisper.cpp:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- transcribe assets/audio/input.wav --output scenes/forged-in-code/captions.json
```

## ElevenLabs

Set ELEVENLABS_API_KEY in the environment and set audio.source to elevenlabs, audio.path to an MP3 output path, and audio.voiceover_text in scene.json. Optionally set audio.voice_id and audio.sfx_prompt. Rendering requests the official timestamped TTS endpoint, derives word-level caption intervals from character alignment, optionally generates an SFX layer, mixes it with the voiceover, and converts the result to WAV for FFT and video muxing.

No ElevenLabs request is made for the starter scene; it uses deterministic local procedural audio by default. Generated audio is not committed to Git.

## Blood kernel

Install Blood from https://blood-lang.org/install.sh and use version 0.0.28:

```sh
blood check blood-engine/
blood build blood_engine.main --target wasm32-unknown-unknown --cdylib -o blood_engine.wasm
```

Blood is pre-alpha. The exported ABI is deliberately limited to a pure pulse-gain function; Rust owns frame memory and rendering.

## Browser preview

Open docs/index.html locally or enable GitHub Pages with the Actions deployment workflow. The page loads the generated Rust WASM module and Blood scalar kernel when available, falling back to a JavaScript procedural preview when artifacts are absent. Local audio uses Web Audio frequency analysis. The media picker switches between live scenes and published MP4 renders. Browser recording produces WebM; native FFmpeg produces MP4.

## Current limitations

- Native imported audio requires FFmpeg for conversion; WAV is the analysis format.
- Whisper is an optional external whisper.cpp CLI binary, not bundled into the repository.
- ElevenLabs API access is optional and incurs provider usage charges; credentials are never stored in the repository.
- Caption generation from Whisper is segment-level; ElevenLabs TTS uses character alignment grouped into words.
- The browser currently has one authored starter scene; the manifest can list additional scenes and rendered MP4s.
- CI is the authoritative build environment; local Rust/Blood compilation was not available in the editing runtime.

## Layout

- blood-engine: pure Blood visual math
- rust-engine: Rust renderer, WAV FFT analyzer, audio ingestion, captions, CLI, WASM exports
- scenes: scene configuration and timeline data
- docs: static previewer and generated manifest
- .github/workflows: CI and GitHub Pages build/deployment
