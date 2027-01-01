# Blood language project skill

Source of truth:
- https://github.com/anomalyco/blood/blob/dev/README.md
- https://github.com/anomalyco/blood/blob/dev/docs/targets.md
- https://github.com/anomalyco/blood/blob/dev/docs/guide/ffi.md
- https://github.com/anomalyco/blood/tree/dev/skills/blood

Blood is early pre-alpha. Pin the compiler and verify syntax against the selected release. The upstream project documents native and WebAssembly compilation, and its wasm benchmark uses package.blood manifests, @export symbols, and blood build with --target wasm32-unknown-unknown --cdylib. WebAssembly linking requires wasm-ld.

Project boundary: Blood exports deterministic scalar visual math only. Rust and JavaScript own memory, audio, media I/O, and FFmpeg.
