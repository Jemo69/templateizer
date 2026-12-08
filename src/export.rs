use std::collections::HashMap;
use std::path::Path;

use image::ImageEncoder;
use rune::render::{Gpu, Offscreen, Renderer, OFFSCREEN_FORMAT, write_png};
use rune::{Cx, El, Env, Pixels, Runtime, col, el};

use crate::app::State;
use crate::draw::{color, element_view};
use crate::model::Design;

struct ExportState {
    design: Design,
    images: HashMap<String, Pixels>,
}

fn export_view(s: &ExportState, _: &mut Cx<ExportState>) -> El {
    let d = &s.design;
    let mut canvas = el()
        .key("export-canvas")
        .size(d.canvas.width as f32, d.canvas.height as f32)
        .fill(color(&d.canvas.background, rune::Color::WHITE))
        .clip_soft(0.0);
    for element in &d.elements {
        canvas = canvas.child(element_view(element, 1.0, &s.images));
    }
    col().w_full().h_full().fill(rune::Color::TRANSPARENT).child(canvas)
}

pub fn render_design(state: &State) -> (Vec<u8>, u32, u32) {
    let width = state.design.canvas.width;
    let height = state.design.canvas.height;
    let export_state = ExportState { design: state.design.clone(), images: state.images.clone() };
    let mut runtime = Runtime::new(export_state, export_view, (width as f32, height as f32), Env::new(true, 1.0));
    runtime.frame(0.0);

    let gpu = Gpu::headless();
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let target = Offscreen::new(&gpu.device, width, height);
    renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, &mut runtime);
    (target.read(&gpu.device), width, height)
}

pub fn write(path: &Path, rgba: &[u8], width: u32, height: u32, jpg: bool) -> Result<(), String> {
    if !jpg {
        return write_png(path, width, height, rgba).map_err(|error| error.to_string());
    }
    let mut rgb = Vec::with_capacity(width as usize * height as usize * 3);
    for pixel in rgba.chunks_exact(4) {
        let alpha = pixel[3] as f32 / 255.0;
        rgb.extend(pixel[..3].iter().map(|c| (*c as f32 * alpha + 255.0 * (1.0 - alpha)).round() as u8));
    }
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 92)
        .write_image(&rgb, width, height, image::ExtendedColorType::Rgb8)
        .map_err(|error| error.to_string())?;
    std::fs::write(path, jpeg).map_err(|error| error.to_string())
}
