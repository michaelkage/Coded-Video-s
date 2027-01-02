# Coded-Video-s

An audio-reactive video generator built around a Blood procedural kernel, a Rust rendering/audio pipeline, and a static browser previewer.

## Implemented

- Prompt-directed cinematic trailer pipeline with explicit beginning/conflict/climax/payoff beats, an OpenAI-compatible story provider with deterministic local fallback, optional per-shot AI image generation with licensed-footage fallback, eight-shot asset selection, aggressive speed ramps, impact frames, match cuts, whip/glitch/flash/dip-black transitions, stronger camera moves and timed titles.
- Blood scalar visual-response kernel with a WebAssembly build.
- Rust scene validation, procedural WAV fallback, WAV FFT analysis with adaptive spectral-flux beat detection, RMS and speech-activity envelopes, deterministic RGBA rendering, multi-layer compositing (orb, bars, grid, vignette, text, PNG/JPEG image, waveform, particles and depth haze), story-shot sequencing with still-image and real video clip sources, frame-synchronous FFmpeg video decoding, cinematic crop-to-fill and Ken Burns camera motion, hard cuts, crossfades, whip wipes, glitch cuts, flash cuts and dip-to-black transitions, image color effects, drift/orbit/burst/spiral/rain/fountain/vortex particles, audio-directed shot transitions and pacing, beat/voice-reactive intensity, caption drawing, optional FFmpeg motion blur, and strict H.264 MP4/audio muxing.
- Render-pass profiling reports base-render, compositor, caption and FFmpeg-pipe costs per frame; the compositor reuses spatial data, avoids redundant glow-map memory, caches waveform trigonometry per column, and avoids parallel scheduling for small layer regions. Native rendering reuses spatial data and decoded assets, profiles each render pass, and renders rows in parallel across hardware-detected Rayon workers, reuses frame buffers, spatial maps and decoded assets, and lets FFmpeg select encoder threads automatically; measured throughput is recorded per CI render.
- Local WAV and HTTP(S) audio import, optional ElevenLabs timestamped TTS/SFX with automatic fallback, plus deterministic cinematic ambience and a separate shot-synchronous effects track: every cut receives its own whoosh, impact shots receive low hits and bright transients, and the effects bus is ducked under narration.
- Character alignment from ElevenLabs is grouped into timed word captions; Whisper.cpp CLI can transcribe imported audio into timed SRT-derived captions.
- Rust WebAssembly frame bindings and Blood pulse kernel integration in the browser.
- Static GitHub Pages player with live/MP4 picker, transport controls, local audio input, Web Audio analysis, captions toggle, volume, WebM recording, layer timeline/editor, live opacity/timing/transition controls, preview resolution, motion blur and export bitrate settings. A bounded eight-frame cache speeds up repeated timeline scrubbing.
- CI for Rust native/WASM builds and Blood compilation; Pages workflow builds the artifacts, renders the 1,440-frame story-driven starter film, creates a 4×2 storyboard contact sheet from the actual MP4, and verifies frame count, duration, AAC audio and the published storyboard before deployment.

## Requirements

- Rust stable and Cargo.
- FFmpeg with libx264, AAC, and libmp3lame encoders plus WebM/VP8 decoding; native PNG/JPEG image decoding for still shots and audio conversion/mixing.
- Blood 0.0.28 and wasm-ld for the procedural kernel.
- `GEMINI_API_KEY` only when enabling Gemini image generation (optional; image failures retain the existing footage/3D assets).
- `ELEVENLABS_API_KEY` only when selecting the ElevenLabs audio source.
- whisper-cli only when using the Transcribe command.
- A modern browser for preview and MediaRecorder.

## Build and run

```sh
cargo test --manifest-path rust-engine/Cargo.toml
cargo run --manifest-path rust-engine/Cargo.toml -- validate scenes/forged-in-code/scene.json
cargo run --manifest-path rust-engine/Cargo.toml -- parity-probe --output /tmp/native.rgba
cargo run --release --manifest-path rust-engine/Cargo.toml -- render scenes/forged-in-code/scene.json --output out/forged-in-code.mp4
```

Every Pages build now runs the story director before rendering, using the starter scene's saved story prompt by default or the optional `story_prompt` input on a manual workflow run. The director writes a fresh eight-shot scene with a hook, four-act narrative, selected footage, title beats, transitions, speed ramps and impact frames; it uses the configured OpenAI-compatible provider when available and otherwise runs the local story director. The generated scene—not the static starter template—is what gets rendered and published. The render tries ElevenLabs when `ELEVENLABS_API_KEY` is configured; missing keys, quota exhaustion, rate limits, provider errors, malformed responses or conversion failures automatically use a 48 kHz procedural WAV. Optional SFX failures retain the voice-only track. Generated voice, SFX and aligned captions are cached in GitHub Actions by scene configuration to avoid repeated free-tier usage. The published render is checked for exactly 1,440 frames, a 24-second duration, and an AAC audio stream. Imported media can be downloaded from an HTTP(S) URL by setting audio.source to url and audio.url in scene.json. Native audio is normalized to 48 kHz stereo WAV with FFmpeg.

Analyze a WAV into 60 Hz frequency envelopes, including bass/mid/treble, adaptive spectral-flux beat pulses, RMS and smoothed speech-activity likelihood:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- analyze assets/audio/input.wav --fps 60 --output scenes/forged-in-code/audio_data.json
```

Generate captions from imported audio using whisper.cpp:

```sh
cargo run --manifest-path rust-engine/Cargo.toml -- transcribe assets/audio/input.wav --output scenes/forged-in-code/captions.json
```

## Gemini image generation

Gemini is the first-choice AI image provider. Add a repository Actions secret named `GEMINI_API_KEY` (Settings → Secrets and variables → Actions → New repository secret). The key is read only by the image-generation workflow and is never written to scene files, logs, or the repository. The default model is `gemini-2.5-flash-image`; optionally override it with the Actions variable `GEMINI_IMAGE_MODEL`.

The generator uses Gemini's `generateContent` image response, retries transient network/server errors and rate-limit responses with bounded backoff, validates returned PNG data, and falls through to other configured providers if present. The default provider order is `gemini,openai,stability`; it is safe to leave the latter two unconfigured.

When the scene describes a character or location, the pipeline creates canonical reference images once and reuses both references in each shot request. Successful generated stills are assigned to the corresponding shot in the generated scene. If credentials are absent, quota is exhausted, a request is blocked, or image output is invalid, that shot keeps its existing licensed footage and procedural 3D fallback. No AI image provider is required for the video build to complete.

## ElevenLabs

Set ELEVENLABS_API_KEY in the environment and set audio.source to elevenlabs, audio.path to an MP3 output path, and audio.voiceover_text in scene.json. Optionally set audio.voice_id and audio.sfx_prompt. Rendering requests the official timestamped TTS endpoint, derives word-level caption intervals from character alignment, optionally generates an SFX layer, mixes it with the voiceover, and converts the result to WAV for FFT and video muxing.

The starter scene calls ElevenLabs when the `ELEVENLABS_API_KEY` Actions secret is present; otherwise it uses a deterministic local procedural fallback. The sample story fetches three openly licensed still images, a Ghanaian welding clip and a CC0 orbital data-center animation at build time; credits and license terms are in `scenes/forged-in-code/ASSET-CREDITS.md`. Generated audio is not committed to Git.

## Blood kernel

Install Blood from https://blood-lang.org/install.sh and use version 0.0.28:

```sh
blood check blood-engine/
blood build blood_engine.main --target wasm32-unknown-unknown --cdylib -o blood_engine.wasm
```

Blood is pre-alpha. The exported ABI is deliberately limited to a pure pulse-gain function; Rust owns frame memory, multi-layer compositing, transitions, and rendering. The same Rust pixel renderer and layer-compositing kernel are compiled for native and WASM targets; the browser live preview calls the composited WASM export with exact layer timings, text, decoded image pixels and transition values. Native rendering caches static spatial maps, reuses frame buffers, and composites rows in parallel with Rayon. CI runs a pixel-level native/WASM parity probe and allows at most a two-value channel delta for cross-target floating-point math. wasm-pack's optional binary optimizer is disabled because its bundled optimizer does not support the WASM instructions emitted by the current Rust toolchain.

## Browser preview

Open docs/index.html locally or enable GitHub Pages with the Actions deployment workflow. The page loads the generated Rust WASM module and Blood scalar kernel when available, falling back to a JavaScript procedural preview when artifacts are absent. Local audio uses Web Audio frequency analysis. The media picker switches between live scenes and published MP4 renders. Browser recording produces WebM; native FFmpeg produces MP4.

## Current limitations

- Native imported audio requires FFmpeg for conversion; WAV is the analysis format.
- Whisper is an optional external whisper.cpp CLI binary, not bundled into the repository.
- ElevenLabs API access is optional and incurs provider usage charges; credentials are never stored in the repository.
- Caption generation from Whisper is segment-level; ElevenLabs TTS uses character alignment grouped into words.
- The browser currently publishes the latest automatically directed starter film; the manifest can list additional scenes and rendered MP4s. Scenes contain a story logline, opening hook, and timed shots that can use still images or moving video clips, with titles, purposes, camera motion and transitions. Image layers accept local PNG/JPEG assets with none, grayscale, sepia, invert and duotone effects. Layer transitions support fade, smooth, ease-out, ease-in-out, cinematic, directional wipe, flash, hard cut, crossfade, whip, glitch and dip-to-black styles. Still shots use crop-to-fill and subtle animated camera moves; video shots are decoded frame-by-frame and composited in sync with the scene timeline. Particle layers support deterministic drift, orbit, burst, spiral, rain, fountain and vortex motion. The audio director can select `auto` transitions and adapt shot choices, motion intensity and pacing from beat density and speech activity. Browser editor changes are session-local; native MP4 exports use the committed scene configuration. Beat detection and voice-activity likelihood both drive reactive layer intensity and transitions.
- CI is the authoritative build environment; it verifies native tests, WebAssembly compilation, native/WASM pixel parity, the 1,440-frame 1080p/60fps MP4, AAC mux, manifest assets, and the published GitHub Pages player.

## Layout

- blood-engine: pure Blood visual math
- rust-engine: Rust renderer, WAV FFT analyzer, audio ingestion, captions, CLI, WASM exports
- scenes: scene configuration and timeline data
- docs: static previewer and generated manifest
- .github/workflows: CI and GitHub Pages build/deployment


## Audio reliability and free-tier fallback

ElevenLabs is an optional best-effort provider. The render never depends on its free-tier quota or availability. CI also tests the no-key path and checks that a valid WAV and fallback captions are produced: missing credentials, exhausted quota, rate limits, provider errors, malformed responses, or audio conversion failures automatically switch the scene to locally generated 48 kHz procedural audio. If optional sound-effect generation fails after voice generation succeeds, the voiceover is retained and rendering continues without the SFX. When remote word alignment is unavailable, fallback captions are generated with approximate timings from the narration text. No paid ElevenLabs capability is assumed. Successful voice and SFX outputs are cached by scene configuration in GitHub Actions, so normal repeat deployments reuse the generated media instead of spending the free quota again.

## Creative engine and browser editing

- The audio director analyzes bass, midrange, treble, beat density and voice activity, then adapts authored fade pacing, transition selection for `auto` layers, and reactive intensity while preserving layer time bounds.
- Extra visual layer: depth haze/parallax. Particle motion adds rain, fountain and vortex variants. Transitions add cinematic easing, wipe-style easing and flash easing.
- Browser timeline editor selects layers and edits opacity, start/end time and transition in the live preview. Preview resolution, motion blur and WebM bitrate are adjustable. A bounded 8-frame cache reuses recently previewed frames during scrubbing.
- Motion blur is currently a browser-preview effect; native MP4 rendering remains deterministic and uses the scene's Rust compositor. Browser editor changes are session-local and do not rewrite the source scene.
- Native rendering uses Rayon row parallelism and a reusable spatial cache; browser frame caching is bounded to avoid unbounded memory growth. Parallel frame-batch rendering is scheduled in the native renderer with hardware-aware worker sizing.


## Story and shot direction

The starter film is authored as a short narrative rather than a continuous audio visualizer. Its nine shots move from a direct-to-viewer hook, through the reveal that no camera or set is involved, machine awakening, escalating pressure and a rhythmic drop, into a final cinematic payoff. Each shot has a purpose, source image, in/out points, transition, camera-motion amount and title overlay. The scene director selects whip/glitch/crossfade/cinematic transitions from beat density and voice activity while preserving authored cut points. Images are reframed to fill the frame and receive an animated push/pan. Sample imagery is downloaded by `scripts/fetch-story-assets.sh`; source creators and Creative Commons licenses are listed in `scenes/forged-in-code/ASSET-CREDITS.md`.

Fetch the sample film's source imagery before running a local render:

```sh
bash scripts/fetch-story-assets.sh
cargo run --release --manifest-path rust-engine/Cargo.toml -- render scenes/forged-in-code/scene.json --output out/forged-in-code.mp4
```


## Story director and cinematic finishing

Generate a new eight-shot story from a prompt:

```sh
OPENAI_API_KEY=... cargo run --release --manifest-path rust-engine/Cargo.toml -- story "A city that runs on memories" --output scenes/forged-in-code/generated-scene.json
```

The story director requests a structured beginning, conflict, climax and payoff from an OpenAI-compatible chat-completions provider when `OPENAI_API_KEY` is present. Configure `OPENAI_BASE_URL` and `OPENAI_MODEL` for compatible providers. Without credentials or when the provider fails, a local deterministic story director still creates a complete eight-shot narrative, voiceover, shot purposes and overlays. It selects from the licensed local image/video catalog using shot-purpose tags and avoids repetitive adjacent assets where possible.

The native renderer preserves the full transition enum, including flash, glitch, whip, dip-to-black and match-cut composition punches. Shot footage supports smooth speed ramps; stills receive stronger push/pan camera movement; impact frames are composited into the actual MP4. Every render builds an original procedural sound-design bed with mechanical ambience, risers, whooshes and impacts. FFmpeg sidechain compression ducks the bed under narration and limits the final mix. This local sound layer does not consume ElevenLabs quota.


The visual asset fetch step also queries Wikimedia Commons for additional CC0, CC BY and CC BY-SA stills, filters out non-commercial/no-derivatives licenses, records source/author/license metadata, and writes a scene-aware asset catalog. The story director ranks this catalog against shot-purpose tags, avoids repeating the immediately preceding asset, alternates moving footage where relevant, and assigns per-shot color treatments. If Commons is unavailable, the original checked-in starter assets remain usable.


For a hosted prompt-driven render, open **Actions → Build and deploy media preview → Run workflow** and enter a story prompt. Add `OPENAI_API_KEY` under repository Actions secrets to use the external story model; without it, the local story director automatically creates the four-act/eight-shot fallback. The optional `OPENAI_BASE_URL` and `OPENAI_MODEL` repository variables support compatible endpoints.

## AI visuals, shot sound and visual proof

The hosted build attempts scene-specific images through an automatic OpenAI-compatible Images API then Stability AI fallback. Configure OPENAI_API_KEY and/or STABILITY_API_KEY; optional variables are OPENAI_BASE_URL, OPENAI_IMAGE_MODEL, and AI_IMAGE_PROVIDER_ORDER (default openai,stability). If both providers fail, the build retains its procedural 3D plates and licensed footage. Character-led scenes can define story.character_description and story.location_description; the generator creates canonical reference sheets and locks identity, geography, time of day and light direction into shot prompts. Image generation is optional and may incur provider charges when enabled.

The native renderer creates a separate sound-effects track from the actual shot timeline. It places a short stereo whoosh before each cut and adds a low hit plus a bright transient at impact shots. This track is mixed with the cinematic bed and ducked beneath narration, so sound events follow the edit rather than playing as an unrelated loop.

After MP4 rendering, CI extracts eight evenly spaced frames into a 4×2 contact sheet at `docs/renders/forged-in-code-storyboard.jpg`. The manifest exposes it as `storyboard_url`. This is generated from the encoded output—not the editor preview—so it provides a quick visual check of what was actually rendered. View it at [the published storyboard](https://michaelkage.github.io/Coded-Video-s/renders/forged-in-code-storyboard.jpg).


## Procedural 3D cinematic renderer

The Pages pipeline now installs Blender and renders eight 3-second 3D shot plates before the Rust edit. The Blender backend generates a varied city grid, curtain-wall facades with visible warm interior rooms, angle-dependent Fresnel glass, hard upper-left sunlight and shadowing, a multi-octave displaced mountain range, a cable-stayed bridge with structural details, atmospheric scattering volumes, volumetric cloud banks, explicit lens/focus/aperture settings, depth of field, camera choreography and directional motion blur. Destruction shots build clipped Voronoi glass shards and send them through Blender Bullet rigid-body simulation with mass, momentum, angular velocity and collisions. The validated H.264 plates replace story shots without changing authored start/end times; Rust still owns shot sequencing, audio, captions, final 1080p/60 encoding and the final-render storyboard.

The CI workflow uses Blender headless EEVEE at 960×540/24 fps for source plates, then the existing Rust pipeline produces the final 1920×1080/60 MP4. Eight plates are cached between matching scene builds. Run scripts/blender-cinematic.py locally with Blender 4.x and FFmpeg; scripts/apply-3d-plates.py validates clips with ffprobe before binding. Camera metadata is published as data/cinematic-camera-manifest.json.

Run the 28 offline media-pipeline regression checks with:

    python3 -m unittest discover -s tests -p 'test_*.py' -v

Optional interactive-engine integrations are catalogued in ENGINE-TOOLING.md and engine-tooling.json: Jolt Physics, Terrain3D, Effekseer (FXea in supplied ASR), Voxel Tools, and Recast/Detour. They are intentionally not linked into the video renderer; Blender Bullet is the offline destruction solver.
