use std::collections::HashMap;

use rune::shape::{LineCap, Shape};
use rune::tok::Family;
use rune::{Align as TextAlign, Color, El, Pixels, SurfaceFit, TextStyle, el, text};

use crate::model::{Align, Element, ElementKind, Fit, ShapeKind};

pub fn color(hex: &str, fallback: Color) -> Color {
    rune::color::hex(hex).unwrap_or(fallback)
}

fn family(name: &str) -> Family {
    match name {
        "serif" => Family::Named("Georgia"),
        "mono" => Family::SystemMono,
        _ => Family::Sans,
    }
}

fn text_align(align: Align) -> TextAlign {
    match align {
        Align::Left => TextAlign::Start,
        Align::Center => TextAlign::Center,
        Align::Right => TextAlign::End,
    }
}

pub fn element_view(element: &Element, scale: f32, images: &HashMap<String, Pixels>) -> El {
    let x = element.x * scale;
    let y = element.y * scale;
    let w = element.w * scale;
    let h = element.h * scale;
    let node = match element.kind {
        ElementKind::Text => {
            let style = TextStyle::new(element.font_size * scale, element.weight as f32)
                .lh(element.font_size * element.line_height * scale)
                .family(family(&element.font));
            text(element.text.clone())
                .absolute(x, y)
                .size(w, h)
                .font(style)
                .color(color(&element.color, Color::BLACK))
                .align(text_align(element.align))
                .align_y(TextAlign::Center)
                .wrap()
        }
        ElementKind::Shape => match element.shape {
            ShapeKind::Rect | ShapeKind::Ellipse => {
                let radius = if element.shape == ShapeKind::Ellipse {
                    w.min(h) / 2.0
                } else {
                    element.radius * scale
                };
                el().absolute(x, y).size(w, h)
                    .radius(radius)
                    .fill(color(&element.fill, Color::TRANSPARENT))
                    .border(element.stroke_width * scale, color(&element.stroke, Color::BLACK))
            }
            ShapeKind::Triangle => {
                let points = [[w / 2.0, 0.0], [w, h], [0.0, h]];
                let mut shape = Shape::new().view_box(w.max(1.0), h.max(1.0))
                    .fill(points, color(&element.fill, Color::BLACK));
                if element.stroke_width > 0.0 {
                    shape = shape.stroke(points, element.stroke_width * scale,
                        color(&element.stroke, Color::BLACK));
                }
                el().absolute(x, y).size(w, h).shape(shape)
            }
            ShapeKind::Line => {
                let shape = Shape::new().view_box(w.max(1.0), h.max(1.0)).line(
                    [0.0, h / 2.0], [w, h / 2.0], element.stroke_width.max(1.0) * scale,
                    LineCap::Round, color(&element.stroke, Color::BLACK));
                el().absolute(x, y).size(w, h).shape(shape)
            }
        },
        ElementKind::Image => {
            let mut node = el().absolute(x, y).size(w, h);
            if let Some(pixels) = images.get(&element.image) {
                node = node.pixels_fit(pixels, match element.fit {
                    Fit::Cover => SurfaceFit::Fill,
                    Fit::Contain => SurfaceFit::Fit,
                });
                if element.radius > 0.0 {
                    node = node.clip_rounded(element.radius * scale);
                }
            } else {
                node = node.fill(color("#CBD5E1", Color::BLACK));
            }
            node
        }
    };
    node.opacity(element.opacity).rotate(element.rotation.to_radians())
}
