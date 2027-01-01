#[cfg(not(target_arch = "wasm32"))]
pub mod audio;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod audio_ingest;
#[cfg(not(target_arch = "wasm32"))]
pub mod captions;
pub mod render;
#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_dimensions_and_alpha_are_valid() {
        let frame = render::render_frame(0.5, 64, 32, 0.8, 0.2, 0.1);
        assert_eq!(frame.len(), 64 * 32 * 4);
        assert!(frame.chunks_exact(4).all(|pixel| pixel[3] == 255));
    }

    #[test]
    fn frame_generation_is_deterministic() {
        let a = render::render_frame(1.25, 80, 45, 0.4, 0.3, 0.2);
        let b = render::render_frame(1.25, 80, 45, 0.4, 0.3, 0.2);
        assert_eq!(a, b);
    }

    #[test]
    fn pulse_gain_is_bounded_for_normalized_bands() {
        let gain = pulse_gain(0.0, 1.0, 1.0, 1.0);
        assert!(gain >= 1.0 && gain <= 2.1);
    }
}
