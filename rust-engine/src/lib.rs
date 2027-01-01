pub mod audio;
pub mod captions;
pub mod render;
pub mod scene;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn render_frame(time: f32, width: u32, height: u32, bass: f32, mid: f32, treble: f32) -> Vec<u8> {
    render::render_frame(time, width, height, bass, mid, treble)
}

#[wasm_bindgen]
pub fn pulse_gain(time: f32, bass: f32, mid: f32, treble: f32) -> f32 {
    let b = bass.clamp(0.0, 1.0);
    let m = mid.clamp(0.0, 1.0);
    let t = treble.clamp(0.0, 1.0);
    1.0 + b * 0.75 + m * 0.25 + t * 0.10 + (time * std::f32::consts::TAU).sin() * b * 0.12
}
