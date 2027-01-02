#[cfg(not(target_arch = "wasm32"))]
pub mod audio;
#[cfg(not(target_arch = "wasm32"))]
pub mod audio_ingest;
#[cfg(not(target_arch = "wasm32"))]
pub mod captions;
pub mod render;
#[cfg(not(target_arch = "wasm32"))]
pub mod scene;
#[cfg(not(target_arch = "wasm32"))]
pub mod story;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn render_frame(time: f32, width: u32, height: u32, bass: f32, mid: f32, treble: f32) -> Vec<u8> {
    render::render_frame(time, width, height, bass, mid, treble)
}

#[wasm_bindgen]
pub fn render_frame_composited(time: f32, width: u32, height: u32, bass: f32, mid: f32, treble: f32, beat: f32, layers: &[f32], text: &str, images: &[u8], image_meta: &[u32]) -> Vec<u8> {
    render::render_composited_frame(time, width, height, bass, mid, treble, beat, layers, text, images, image_meta)
}

#[wasm_bindgen]
pub fn pulse_gain(_time: f32, bass: f32, mid: f32, treble: f32) -> f32 {
    let b = bass.clamp(0.0, 1.0);
    let m = mid.clamp(0.0, 1.0);
    let t = treble.clamp(0.0, 1.0);
    1.0 + b * 0.75 + m * 0.25 + t * 0.10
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
    fn composited_renderer_matches_shared_native_kernel() {
        let layers = [0.0, 0.0, 2.0, 0.8, 0.4, 0.4, 238.0, 116.0, 24.0, 0.1, 0.1, 0.8, 0.8, 0.5, 96.0, 0.0, 0.0, 0.0, 0.0];
        let direct = render_frame_composited(0.8, 64, 48, 0.7, 0.3, 0.2, 0.0, &layers, "", &[], &[]);
        let mut expected = render::render_frame(0.8, 64, 48, 0.7, 0.3, 0.2);
        render::composite_layer_data(&mut expected, 64, 48, 0.8, 0.7, 0.3, 0.2, 0.0, &layers, "", &[], &[]);
        assert_eq!(direct, expected);
    }

    #[test]
    fn transition_is_zero_at_fade_in_start() {
        let layers = [0.0, 0.0, 2.0, 1.0, 1.0, 0.0, 255.0, 255.0, 255.0, 0.1, 0.1, 0.8, 0.8, 0.5, 96.0, 0.0, 0.0, 0.0, 0.0];
        let base = render::render_frame(0.0, 64, 48, 0.5, 0.2, 0.1);
        assert_eq!(render_frame_composited(0.0, 64, 48, 0.5, 0.2, 0.1, 0.0, &layers, "", &[], &[]), base);
    }

    #[test]
    fn image_layers_blend_decoded_rgba_pixels() {
        let layer=[5.0,0.0,1.0,1.0,0.0,0.0,255.0,255.0,255.0,0.0,0.0,1.0,1.0,0.0,0.0,0.0,0.0,0.0,0.0];
        let mut frame=vec![0u8;4];frame[3]=255;
        render::composite_layer_data(&mut frame,1,1,0.5,0.0,0.0,0.0,0.0,&layer,"",&[255,32,16,255],&[0,1,1]);
        assert_eq!(&frame[..3],&[255,32,16]);
    }

    #[test]
    fn text_and_particle_layers_change_the_frame() {
        let text=[4.0,0.0,1.0,1.0,0.0,0.0,255.0,255.0,255.0,0.0,0.0,1.0,0.5,0.0,0.0,0.0,4.0,0.0,0.0];
        let mut frame=vec![0u8;64*32*4];for p in frame.chunks_exact_mut(4){p[3]=255;}
        let before=frame.clone();render::composite_layer_data(&mut frame,64,32,0.5,0.4,0.2,0.1,0.0,&text,"TEST",&[],&[]);
        assert_ne!(frame,before);
    }

    #[test]
    fn pulse_gain_is_bounded_for_normalized_bands() {
        let gain = pulse_gain(0.0, 1.0, 1.0, 1.0);
        assert!(gain >= 1.0 && gain <= 2.1);
    }
}
