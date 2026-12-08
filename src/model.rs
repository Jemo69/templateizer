use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ElementKind {
    #[default]
    Text,
    Shape,
    Image,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeKind {
    #[default]
    Rect,
    Ellipse,
    Triangle,
    Line,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    #[default]
    Center,
    Right,
}

impl Align {
    pub fn label(self) -> &'static str {
        match self {
            Align::Left => "Left",
            Align::Center => "Center",
            Align::Right => "Right",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    #[default]
    Cover,
    Contain,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub background: String,
}

impl Canvas {
    pub fn new(width: u32, height: u32, background: &str) -> Self {
        Self { width, height, background: background.to_owned() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Element {
    pub id: String,
    pub kind: ElementKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rotation: f32,
    pub opacity: f32,
    pub text: String,
    pub font: String,
    pub font_size: f32,
    pub weight: u32,
    pub color: String,
    pub align: Align,
    pub line_height: f32,
    pub shape: ShapeKind,
    pub fill: String,
    pub stroke: String,
    pub stroke_width: f32,
    pub radius: f32,
    pub image: String,
    pub fit: Fit,
}

impl Element {
    pub fn base(id: &str, kind: ElementKind, x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            id: id.to_owned(), kind, x, y, w, h,
            rotation: 0.0, opacity: 1.0,
            text: String::new(), font: "sans".to_owned(), font_size: 48.0,
            weight: 600, color: "#111827".to_owned(), align: Align::Left, line_height: 1.2,
            shape: ShapeKind::Rect, fill: "#4F46E5".to_owned(), stroke: "#000000".to_owned(),
            stroke_width: 0.0, radius: 0.0,
            image: String::new(), fit: Fit::Cover,
        }
    }

    pub fn text(id: &str, x: f32, y: f32, w: f32, h: f32, value: &str) -> Self {
        let mut el = Self::base(id, ElementKind::Text, x, y, w, h);
        el.text = value.to_owned();
        el
    }

    pub fn shape(id: &str, x: f32, y: f32, w: f32, h: f32, shape: ShapeKind) -> Self {
        let mut el = Self::base(id, ElementKind::Shape, x, y, w, h);
        el.shape = shape;
        el
    }

    pub fn image(id: &str, x: f32, y: f32, w: f32, h: f32, name: &str) -> Self {
        let mut el = Self::base(id, ElementKind::Image, x, y, w, h);
        el.image = name.to_owned();
        el
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Design {
    pub name: String,
    pub canvas: Canvas,
    pub elements: Vec<Element>,
}

impl Design {
    pub fn new(name: &str, canvas: Canvas, elements: Vec<Element>) -> Self {
        Self { name: name.to_owned(), canvas, elements }
    }

    pub fn selected(&self, id: Option<&str>) -> Option<&Element> {
        id.and_then(|id| self.elements.iter().find(|el| el.id == id))
    }

    pub fn selected_mut(&mut self, id: Option<&str>) -> Option<&mut Element> {
        id.and_then(move |id| self.elements.iter_mut().find(|el| el.id == id))
    }

    pub fn reorder(&mut self, id: &str, to: isize) {
        let Some(from) = self.elements.iter().position(|el| el.id == id) else { return };
        let last = self.elements.len() as isize - 1;
        let target = to.clamp(0, last) as usize;
        if target == from { return; }
        let el = self.elements.remove(from);
        self.elements.insert(target, el);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItemKind {
    Design,
    Template,
}

impl ItemKind {
    pub fn file_name(self) -> &'static str {
        match self {
            ItemKind::Design => "designs.json",
            ItemKind::Template => "templates.json",
        }
    }

    pub fn db_name(self) -> &'static str {
        match self {
            ItemKind::Design => "design",
            ItemKind::Template => "template",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedItem {
    pub id: String,
    pub name: String,
    pub design: Design,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub author: String,
    pub body: String,
    pub target: String,
    pub resolved: bool,
    pub created_at: i64,
}

impl Comment {
    pub fn new(author: &str, body: &str, target: &str) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
        Self {
            id: crate::store::new_id(),
            author: author.trim().to_owned(),
            body: body.trim().to_owned(),
            target: target.trim().to_owned(),
            resolved: false,
            created_at: now,
        }
    }

    pub fn summary(&self) -> String {
        format!("{}: {}", self.author, self.body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorder_moves_elements_without_losing_any() {
        let mut design = Design::new("test", Canvas::new(10, 10, "#fff"),
            (0..4).map(|i| Element::text(&format!("e{i}"), 0.0, 0.0, 10.0, 10.0, "")).collect());
        fn ids(design: &Design) -> Vec<&str> {
            design.elements.iter().map(|el| el.id.as_str()).collect()
        }

        design.reorder("e1", 3);
        assert_eq!(ids(&design), ["e0", "e2", "e3", "e1"]);
        design.reorder("e1", -5);
        assert_eq!(ids(&design), ["e1", "e0", "e2", "e3"]);
        design.reorder("missing", 2);
        assert_eq!(design.elements.len(), 4);
    }

    #[test]
    fn selected_lookup_returns_none_for_stale_id() {
        let design = Design::new("test", Canvas::new(10, 10, "#fff"), vec![]);
        assert!(design.selected(Some("gone")).is_none());
        assert!(design.selected(None).is_none());
    }
}
