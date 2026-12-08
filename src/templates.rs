use crate::model::{Align, Canvas, Design, Element, ShapeKind};

fn t(id: &str, x: f32, y: f32, w: f32, h: f32, value: &str, size: f32, weight: u32, color: &str, align: Align, font: &str) -> Element {
    let mut el = Element::text(id, x, y, w, h, value);
    el.font_size = size;
    el.weight = weight;
    el.color = color.to_owned();
    el.align = align;
    el.font = font.to_owned();
    el
}

fn box_el(id: &str, x: f32, y: f32, w: f32, h: f32, shape: ShapeKind, fill: &str, radius: f32) -> Element {
    let mut el = Element::shape(id, x, y, w, h, shape);
    el.fill = fill.to_owned();
    el.radius = radius;
    el
}

fn design(name: &str, w: u32, h: u32, bg: &str, elements: Vec<Element>) -> Design {
    Design::new(name, Canvas::new(w, h, bg), elements)
}

pub struct Starter {
    pub id: &'static str,
    pub label: &'static str,
    pub size: &'static str,
    pub swatch: &'static str,
    pub build: fn() -> Design,
}

pub fn starters() -> Vec<Starter> {
    vec![
        Starter {
            id: "instagram-post", label: "Instagram post", size: "1080 x 1080", swatch: "#F6EFE7",
            build: || design("Instagram post", 1080, 1080, "#F6EFE7", vec![
                box_el("bg-circle", 820.0, 110.0, 160.0, 160.0, ShapeKind::Ellipse, "#E9D8C3", 0.0),
                box_el("accent-bar", 90.0, 110.0, 12.0, 300.0, ShapeKind::Rect, "#E0533D", 0.0),
                t("headline", 130.0, 100.0, 830.0, 340.0, "Make something\nworth sharing.", 104.0, 800, "#1E2A32", Align::Left, "sans"),
                t("subtitle", 130.0, 470.0, 830.0, 90.0, "Simple templates. Bold ideas.", 40.0, 400, "#6B7280", Align::Left, "sans"),
                box_el("rule", 130.0, 610.0, 260.0, 8.0, ShapeKind::Rect, "#E0533D", 0.0),
                t("handle", 130.0, 660.0, 830.0, 80.0, "@yourhandle", 32.0, 600, "#1E2A32", Align::Left, "sans"),
            ]),
        },
        Starter {
            id: "instagram-story", label: "Instagram story", size: "1080 x 1920", swatch: "#111827",
            build: || design("Instagram story", 1080, 1920, "#111827", vec![
                box_el("circle-a", -220.0, 1280.0, 820.0, 820.0, ShapeKind::Ellipse, "#1F2937", 0.0),
                box_el("circle-b", 720.0, -220.0, 640.0, 640.0, ShapeKind::Ellipse, "#1F2937", 0.0),
                box_el("bar", 90.0, 260.0, 10.0, 180.0, ShapeKind::Rect, "#F59E0B", 0.0),
                t("headline", 130.0, 240.0, 820.0, 440.0, "NEW\nDROP", 156.0, 900, "#F9FAFB", Align::Left, "sans"),
                t("details", 130.0, 760.0, 820.0, 200.0, "Friday, 8 PM\nLink in bio", 46.0, 400, "#9CA3AF", Align::Left, "sans"),
                box_el("pill", 130.0, 1050.0, 440.0, 110.0, ShapeKind::Rect, "#F59E0B", 55.0),
                t("cta", 130.0, 1050.0, 440.0, 110.0, "SHOP NOW", 42.0, 800, "#111827", Align::Center, "sans"),
            ]),
        },
        Starter {
            id: "youtube-thumbnail", label: "YouTube thumbnail", size: "1280 x 720", swatch: "#FDE047",
            build: || design("YouTube thumbnail", 1280, 720, "#FDE047", vec![
                box_el("circle", 980.0, 380.0, 260.0, 260.0, ShapeKind::Ellipse, "#F59E0B", 0.0),
                box_el("edge", 0.0, 0.0, 24.0, 720.0, ShapeKind::Rect, "#DC2626", 0.0),
                t("headline", 80.0, 80.0, 820.0, 320.0, "I BUILT THIS\nIN 10 MIN", 100.0, 900, "#111827", Align::Left, "sans"),
                box_el("badge", 80.0, 470.0, 340.0, 94.0, ShapeKind::Rect, "#DC2626", 12.0),
                t("cta", 80.0, 470.0, 340.0, 94.0, "WATCH NOW", 38.0, 800, "#FFFFFF", Align::Center, "sans"),
            ]),
        },
        Starter {
            id: "poster", label: "Poster / flyer", size: "794 x 1123", swatch: "#FFFFFF",
            build: || design("Poster / flyer", 794, 1123, "#FFFFFF", vec![
                box_el("header", 0.0, 0.0, 794.0, 220.0, ShapeKind::Rect, "#0F766E", 0.0),
                t("title", 70.0, 40.0, 660.0, 150.0, "COMMUNITY\nART FAIR", 62.0, 800, "#FFFFFF", Align::Left, "sans"),
                box_el("circle", 560.0, 300.0, 180.0, 180.0, ShapeKind::Ellipse, "#CCFBF1", 0.0),
                t("date", 70.0, 285.0, 620.0, 110.0, "Saturday, 10 AM - 4 PM", 40.0, 700, "#0F172A", Align::Left, "sans"),
                t("body", 70.0, 430.0, 650.0, 380.0, "Local artists, food, live music and workshops for all ages.\n\nBring a friend and spend the day with the neighborhood.", 32.0, 400, "#475569", Align::Left, "sans"),
                box_el("rule", 70.0, 880.0, 654.0, 4.0, ShapeKind::Rect, "#0F766E", 0.0),
                t("footer", 70.0, 915.0, 654.0, 100.0, "Riverside Park  -  Free entry", 30.0, 600, "#0F172A", Align::Left, "sans"),
            ]),
        },
        Starter {
            id: "sermon-card", label: "Sermon title card", size: "1080 x 1080", swatch: "#0B132B",
            build: || design("Sermon title card", 1080, 1080, "#0B132B", vec![
                box_el("rule", 80.0, 80.0, 920.0, 2.0, ShapeKind::Rect, "#C9A227", 0.0),
                t("title", 80.0, 150.0, 920.0, 260.0, "FAITH\nIN ACTION", 110.0, 800, "#F8FAFC", Align::Center, "sans"),
                t("verse", 180.0, 470.0, 720.0, 200.0, "\"Whatever you do, work at it\nwith all your heart.\"", 44.0, 400, "#CBD5E1", Align::Center, "serif"),
                t("reference", 80.0, 780.0, 920.0, 60.0, "COLOSSIANS 3:23", 32.0, 600, "#C9A227", Align::Center, "sans"),
            ]),
        },
        Starter {
            id: "quote-card", label: "Quote card", size: "1080 x 1080", swatch: "#FAF7F2",
            build: || design("Quote card", 1080, 1080, "#FAF7F2", vec![
                t("quote-mark", 90.0, 110.0, 320.0, 240.0, "\"", 250.0, 400, "#D6C7B4", Align::Left, "serif"),
                t("quote", 100.0, 390.0, 880.0, 360.0, "The best way to predict\nthe future is to create it.", 76.0, 600, "#2D3748", Align::Left, "serif"),
                box_el("rule", 100.0, 810.0, 120.0, 6.0, ShapeKind::Rect, "#B7791F", 0.0),
                t("author", 100.0, 850.0, 880.0, 80.0, "Peter Drucker", 36.0, 400, "#718096", Align::Left, "sans"),
            ]),
        },
        Starter {
            id: "announcement", label: "Announcement", size: "1080 x 1080", swatch: "#1D4ED8",
            build: || design("Announcement", 1080, 1080, "#1D4ED8", vec![
                box_el("badge-bg", 80.0, 90.0, 440.0, 74.0, ShapeKind::Rect, "#FFFFFF", 37.0),
                t("badge", 80.0, 90.0, 440.0, 74.0, "ANNOUNCEMENT", 28.0, 800, "#1D4ED8", Align::Center, "sans"),
                t("title", 80.0, 240.0, 920.0, 340.0, "WE'RE\nHIRING", 132.0, 900, "#FFFFFF", Align::Left, "sans"),
                t("body", 80.0, 640.0, 920.0, 160.0, "Join our team and build\nsomething great with us.", 44.0, 400, "#BFDBFE", Align::Left, "sans"),
                box_el("cta-bg", 80.0, 880.0, 320.0, 84.0, ShapeKind::Rect, "#FBBF24", 42.0),
                t("cta", 80.0, 880.0, 320.0, 84.0, "APPLY NOW", 32.0, 800, "#1D4ED8", Align::Center, "sans"),
            ]),
        },
        Starter {
            id: "business-card", label: "Business card", size: "1050 x 600", swatch: "#F8FAFC",
            build: || design("Business card", 1050, 600, "#F8FAFC", vec![
                box_el("edge", 0.0, 0.0, 18.0, 600.0, ShapeKind::Rect, "#0F172A", 0.0),
                box_el("circle", 820.0, 380.0, 150.0, 150.0, ShapeKind::Ellipse, "#DBEAFE", 0.0),
                t("name", 80.0, 120.0, 700.0, 90.0, "JORDAN LEE", 72.0, 800, "#0F172A", Align::Left, "sans"),
                t("role", 82.0, 235.0, 700.0, 60.0, "Product Designer", 36.0, 400, "#475569", Align::Left, "sans"),
                box_el("rule", 82.0, 330.0, 120.0, 5.0, ShapeKind::Rect, "#2563EB", 0.0),
                t("contact", 82.0, 380.0, 700.0, 170.0, "hello@jordandesign.com\n+1 (555) 010-2030\njordandesign.com", 30.0, 400, "#334155", Align::Left, "sans"),
            ]),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_starters_have_distinct_ids_and_presets() {
        let starters = starters();
        assert_eq!(starters.len(), 8);
        let mut ids = std::collections::HashSet::new();
        let mut sizes = std::collections::HashSet::new();
        for starter in &starters {
            assert!(ids.insert(starter.id), "duplicate template id {}", starter.id);
            let design = (starter.build)();
            assert!(!design.elements.is_empty(), "empty template {}", starter.id);
            sizes.insert((design.canvas.width, design.canvas.height));
        }
        assert_eq!(sizes.len(), 5);
    }
}
