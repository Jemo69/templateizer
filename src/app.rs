use std::collections::HashMap;
use std::path::PathBuf;

use rune::{ImageCache, Pixels, TextEdit, Waker};

use crate::model::{Align, Canvas, Comment, Design, Element, Fit, ItemKind, SavedItem, ShapeKind};
use crate::store::{self, Store};
use crate::templates;

pub const FIELDS: [&str; 21] = [
    "name", "canvas_w", "canvas_h", "canvas_bg", "text", "x", "y", "w", "h", "rotation",
    "font_size", "line_height", "opacity", "stroke_width", "radius", "fill", "stroke",
    "color", "save_name", "comment_author", "comment_body",
];

#[derive(Default)]
pub struct FieldMap {
    values: HashMap<&'static str, TextEdit>,
}

impl FieldMap {
    pub fn new() -> Self {
        Self {
            values: FIELDS.into_iter().map(|key| (key, TextEdit::new(""))).collect(),
        }
    }

    pub fn get(&self, key: &'static str) -> &TextEdit {
        &self.values[key]
    }

    pub fn get_mut(&mut self, key: &'static str) -> &mut TextEdit {
        self.values.get_mut(key).unwrap()
    }

    fn set(&mut self, key: &str, value: impl ToString) {
        if let Some(edit) = self.values.get_mut(key) {
            edit.replace_text(value.to_string());
        }
    }
}

pub struct State {
    pub design: Design,
    pub selected: Option<String>,
    pub zoom: f32,
    pub history: Vec<Design>,
    pub history_index: usize,
    pub status: String,
    pub store: Store,
    pub designs: Vec<SavedItem>,
    pub templates: Vec<SavedItem>,
    pub cache: Option<ImageCache>,
    pub images: HashMap<String, Pixels>,
    pub fields: FieldMap,
    pub drag_start: Option<Design>,
    pub comments: Vec<Comment>,
    pub disk_signature: String,
    pub last_poll: f64,
}

impl State {
    pub fn new() -> Self {
        let store = Store::new().unwrap_or_else(|error| panic!("cannot open local storage: {error}"));
        Self::with_store(store)
    }

    pub fn with_store(store: Store) -> Self {
        let comments = store.list_comments();
        let mut state = Self {
            design: (templates::starters()[0].build)(),
            selected: None,
            zoom: 0.5,
            history: Vec::new(),
            history_index: 0,
            status: "Pick a template, then click any element to edit it.".to_owned(),
            designs: store.list(ItemKind::Design),
            templates: store.list(ItemKind::Template),
            store,
            cache: None,
            images: HashMap::new(),
            fields: FieldMap::new(),
            drag_start: None,
            comments,
            disk_signature: String::new(),
            last_poll: 0.0,
        };
        state.update_signature();
        state.sync_fields();
        state.commit();
        state
    }

    pub fn setup(&mut self, waker: Waker) {
        self.cache = Some(ImageCache::new(waker));
        self.load_images();
    }

    pub fn selected_element(&self) -> Option<&Element> {
        self.design.selected(self.selected.as_deref())
    }

    pub fn selected_element_mut(&mut self) -> Option<&mut Element> {
        self.design.selected_mut(self.selected.as_deref())
    }

    pub fn sync_fields(&mut self) {
        self.fields.set("name", self.design.name.clone());
        self.fields.set("canvas_w", self.design.canvas.width);
        self.fields.set("canvas_h", self.design.canvas.height);
        self.fields.set("canvas_bg", self.design.canvas.background.clone());
        self.fields.set("save_name", self.design.name.clone());
        let selected = self.selected_element().cloned();
        match selected {
            Some(el) => {
                self.fields.set("text", el.text.clone());
                self.fields.set("x", el.x);
                self.fields.set("y", el.y);
                self.fields.set("w", el.w);
                self.fields.set("h", el.h);
                self.fields.set("rotation", el.rotation);
                self.fields.set("font_size", el.font_size);
                self.fields.set("line_height", el.line_height);
                self.fields.set("opacity", el.opacity);
                self.fields.set("stroke_width", el.stroke_width);
                self.fields.set("radius", el.radius);
                self.fields.set("fill", el.fill.clone());
                self.fields.set("stroke", el.stroke.clone());
                self.fields.set("color", el.color.clone());
            }
            None => {
                for key in ["text", "x", "y", "w", "h", "rotation", "font_size", "line_height",
                    "opacity", "stroke_width", "radius", "fill", "stroke", "color"] {
                    self.fields.set(key, "");
                }
            }
        }
    }

    fn signature(designs: &[SavedItem], templates: &[SavedItem], comments: &[Comment]) -> String {
        let mut parts = String::new();
        for item in designs.iter().chain(templates.iter()) {
            parts.push_str(&item.id);
            parts.push_str(&serde_json::to_string(&item.design).unwrap_or_default());
        }
        for comment in comments {
            parts.push_str(&serde_json::to_string(comment).unwrap_or_default());
        }
        parts
    }

    pub fn update_signature(&mut self) {
        self.disk_signature = Self::signature(&self.designs, &self.templates, &self.comments);
    }

    pub fn sync_from_disk(&mut self) -> bool {
        let designs = self.store.list(ItemKind::Design);
        let templates = self.store.list(ItemKind::Template);
        let comments = self.store.list_comments();
        let signature = Self::signature(&designs, &templates, &comments);
        if signature == self.disk_signature {
            return false;
        }
        self.designs = designs;
        self.templates = templates;
        self.comments = comments;
        self.disk_signature = signature;
        self.sync_fields();
        self.status = "Synced saved items and comments from disk.".to_owned();
        true
    }

    pub fn add_comment(&mut self) {
        let author = self.fields.get("comment_author").text.clone();
        let body = self.fields.get("comment_body").text.clone();
        if body.trim().is_empty() {
            self.status = "Write a comment first.".to_owned();
            return;
        }
        let author = if author.trim().is_empty() { "you" } else { author.trim() };
        let target = self.selected.clone().unwrap_or_else(|| self.design.name.clone());
        let comment = Comment::new(author, &body, &target);
        if self.store.save_comment(comment).is_ok() {
            self.comments = self.store.list_comments();
            self.update_signature();
            self.fields.set("comment_body", "");
            self.status = "Comment added.".to_owned();
        } else {
            self.status = "Could not save comment.".to_owned();
        }
    }

    pub fn resolve_comment(&mut self, id: &str) {
        let Some(mut comment) = self.comments.iter().find(|c| c.id == id).cloned() else { return };
        comment.resolved = true;
        if self.store.save_comment(comment).is_ok() {
            self.comments = self.store.list_comments();
            self.update_signature();
            self.status = "Comment resolved.".to_owned();
        }
    }

    pub fn delete_comment(&mut self, id: &str) {
        if self.store.delete_comment(id).is_ok() {
            self.comments = self.store.list_comments();
            self.update_signature();
            self.status = "Comment deleted.".to_owned();
        }
    }

    pub fn commit(&mut self) {
        self.history.truncate(self.history_index + 1);
        self.history.push(self.design.clone());
        if self.history.len() > 60 {
            self.history.remove(0);
        }
        self.history_index = self.history.len() - 1;
    }

    pub fn undo(&mut self) {
        if self.history_index == 0 { return; }
        self.history_index -= 1;
        self.restore_history();
    }

    pub fn redo(&mut self) {
        if self.history_index + 1 >= self.history.len() { return; }
        self.history_index += 1;
        self.restore_history();
    }

    fn restore_history(&mut self) {
        self.design = self.history[self.history_index].clone();
        if self.selected_element().is_none() {
            self.selected = None;
        }
        self.sync_fields();
        self.load_images();
        self.status = format!("History {}/{}", self.history_index + 1, self.history.len());
    }

    pub fn set_design(&mut self, design: Design, status: &str) {
        self.design = design;
        self.selected = None;
        self.status = status.to_owned();
        self.sync_fields();
        self.load_images();
        self.commit();
    }

    pub fn select(&mut self, id: Option<String>) {
        self.selected = id;
        self.sync_fields();
    }

    pub fn add(&mut self, kind: crate::model::ElementKind) {
        let w = self.design.canvas.width as f32;
        let h = self.design.canvas.height as f32;
        let id = store::new_id();
        let mut el = match kind {
            crate::model::ElementKind::Text => {
                let mut el = Element::text(&id, w * 0.15, h * 0.38, w * 0.7, h.max(70.0) * 0.13, "Type something");
                el.font_size = (w.min(h) * 0.07).round();
                el.weight = 700;
                el.align = Align::Center;
                el
            }
            crate::model::ElementKind::Shape => Element::shape(&id, w * 0.25, h * 0.3, w * 0.5, h * 0.4, ShapeKind::Rect),
            crate::model::ElementKind::Image => return,
        };
        el.align = Align::Center;
        self.design.elements.push(el);
        self.select(Some(id));
        self.commit();
        self.status = format!("Added {kind:?}. Drag it to move, use handles to resize.");
    }

    pub fn add_shape(&mut self, shape: ShapeKind) {
        let w = self.design.canvas.width as f32;
        let h = self.design.canvas.height as f32;
        let id = store::new_id();
        let mut el = if shape == ShapeKind::Line {
            let mut el = Element::shape(&id, w * 0.2, h * 0.5, w * 0.6, 8.0, ShapeKind::Line);
            el.stroke_width = 6.0;
            el.stroke = "#111827".to_owned();
            el
        } else {
            Element::shape(&id, w * 0.25, h * 0.3, w * 0.5, h * 0.4, shape)
        };
        el.align = Align::Center;
        self.design.elements.push(el);
        self.select(Some(id));
        self.commit();
        self.status = format!("Added {shape:?} shape.");
    }

    pub fn duplicate(&mut self) {
        let Some(el) = self.selected_element().cloned() else { return };
        let mut copy = el;
        copy.id = store::new_id();
        copy.x += 24.0;
        copy.y += 24.0;
        let id = copy.id.clone();
        self.design.elements.push(copy);
        self.select(Some(id));
        self.commit();
        self.status = "Duplicated element.".to_owned();
    }

    pub fn delete(&mut self) {
        let Some(id) = self.selected.clone() else { return };
        self.design.elements.retain(|el| el.id != id);
        self.select(None);
        self.commit();
        self.status = "Deleted element.".to_owned();
    }

    pub fn reorder(&mut self, offset: isize) {
        let Some(id) = self.selected.clone() else { return };
        let index = self.design.elements.iter().position(|el| el.id == id);
        let Some(index) = index else { return };
        let target = if offset == isize::MAX {
            self.design.elements.len() as isize - 1
        } else if offset == isize::MIN {
            0
        } else {
            index as isize + offset
        };
        self.design.reorder(&id, target);
        self.commit();
        self.status = "Changed layer order.".to_owned();
    }

    pub fn nudge(&mut self, dx: f32, dy: f32) {
        let Some(el) = self.selected_element_mut() else { return };
        el.x += dx;
        el.y += dy;
        let values = (el.x, el.y);
        self.commit();
        self.fields.set("x", values.0);
        self.fields.set("y", values.1);
    }

    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(0.1, 4.0);
        self.status = format!("Zoom {}%", (self.zoom * 100.0).round() as i32);
    }

    fn apply_hex(value: &str) -> Option<String> {
        let color = rune::color::hex(value.trim())?;
        Some(color.hex()[..7].to_owned())
    }

    pub fn apply_field(&mut self, key: &'static str) {
        let value = self.fields.get(key).text.clone();
        let number = value.parse::<f32>();
        match key {
            "name" => self.design.name = value,
            "save_name" | "comment_author" | "comment_body" => {}
            "canvas_bg" => {
                if let Some(hex) = Self::apply_hex(&value) {
                    self.design.canvas.background = hex;
                }
            }
            "canvas_w" | "canvas_h" => {
                if let Ok(n) = number {
                    let n = (n as u32).clamp(50, 5000);
                    if key == "canvas_w" { self.design.canvas.width = n; } else { self.design.canvas.height = n; }
                }
            }
            "text" => if let Some(el) = self.selected_element_mut() { el.text = value },
            "x" | "y" | "w" | "h" | "rotation" | "font_size" | "line_height" | "opacity" | "stroke_width" | "radius" => {
                if let Ok(n) = number {
                    if let Some(el) = self.selected_element_mut() {
                        match key {
                            "x" => el.x = n, "y" => el.y = n,
                            "w" => el.w = n.max(20.0), "h" => el.h = n.max(20.0),
                            "rotation" => el.rotation = n, "font_size" => el.font_size = n.clamp(4.0, 600.0),
                            "line_height" => el.line_height = n.clamp(0.7, 3.0),
                            "opacity" => el.opacity = n.clamp(0.0, 1.0),
                            "stroke_width" => el.stroke_width = n.clamp(0.0, 64.0),
                            "radius" => el.radius = n.clamp(0.0, 500.0),
                            _ => {}
                        }
                    }
                }
            }
            "fill" | "stroke" | "color" => {
                if let Some(hex) = Self::apply_hex(&value) {
                    if let Some(el) = self.selected_element_mut() {
                        match key {
                            "fill" => el.fill = hex, "stroke" => el.stroke = hex, _ => el.color = hex,
                        }
                    }
                }
            }
            _ => return,
        }
        self.commit();
    }

    pub fn cycle(&mut self, field: &str) {
        let Some(el) = self.selected_element_mut() else { return };
        match field {
            "font" => el.font = match el.font.as_str() { "serif" => "mono", "mono" => "sans", _ => "serif" }.to_owned(),
            "weight" => el.weight = if el.weight >= 900 { 400 } else { el.weight + 100 },
            "align" => el.align = match el.align {
                Align::Left => Align::Center, Align::Center => Align::Right, Align::Right => Align::Left,
            },
            "shape" => el.shape = match el.shape {
                ShapeKind::Rect => ShapeKind::Ellipse, ShapeKind::Ellipse => ShapeKind::Triangle,
                ShapeKind::Triangle => ShapeKind::Line, ShapeKind::Line => ShapeKind::Rect,
            },
            "fit" => el.fit = if el.fit == Fit::Cover { Fit::Contain } else { Fit::Cover },
            _ => return,
        }
        self.commit();
    }

    pub fn preset(&mut self, w: u32, h: u32) {
        self.design.canvas = Canvas::new(w, h, &self.design.canvas.background.clone());
        self.sync_fields();
        self.commit();
        self.status = format!("Canvas {w} x {h}");
    }

    pub fn save_design(&mut self) {
        let name = self.fields.get("save_name").text.clone();
        let name = if name.trim().is_empty() { "Untitled design".to_owned() } else { name.trim().to_owned() };
        self.design.name = name.clone();
        let id = store::new_id();
        let item = SavedItem { id, name: name.clone(), design: self.design.clone() };
        if self.store.save(ItemKind::Design, item).is_ok() {
            self.designs = self.store.list(ItemKind::Design);
            self.update_signature();
            self.status = format!("Saved design \"{name}\" on disk.");
        } else {
            self.status = "Could not save design.".to_owned();
        }
    }

    pub fn save_template(&mut self) {
        let name = self.fields.get("save_name").text.clone();
        let name = if name.trim().is_empty() { "My template".to_owned() } else { name.trim().to_owned() };
        let mut design = self.design.clone();
        design.name = name.clone();
        let item = SavedItem { id: store::new_id(), name: name.clone(), design };
        if self.store.save(ItemKind::Template, item).is_ok() {
            self.templates = self.store.list(ItemKind::Template);
            self.update_signature();
            self.status = format!("Saved template \"{name}\" on disk.");
        } else {
            self.status = "Could not save template.".to_owned();
        }
    }

    pub fn load_saved(&mut self, kind: ItemKind, id: &str) {
        if let Some(item) = self.store.load(kind, id) {
            let name = item.name.clone();
            self.set_design(item.design, &format!("Loaded \"{name}\"."));
        }
    }

    pub fn delete_saved(&mut self, kind: ItemKind, id: &str) {
        if self.store.delete(kind, id).is_ok() {
            self.designs = self.store.list(ItemKind::Design);
            self.templates = self.store.list(ItemKind::Template);
            self.update_signature();
            self.status = "Deleted saved item.".to_owned();
        }
    }

    pub fn load_starter(&mut self, id: &str) {
        if let Some(starter) = templates::starters().into_iter().find(|starter| starter.id == id) {
            let design = (starter.build)();
            let name = starter.label.to_owned();
            self.set_design(design, &format!("Loaded template \"{name}\"."));
        }
    }

    pub fn load_images(&mut self) {
        let Some(cache) = &self.cache else { return };
        self.images.clear();
        for name in self.design.elements.iter().filter(|el| el.kind == crate::model::ElementKind::Image)
            .map(|el| el.image.clone()).collect::<Vec<_>>() {
            if name.is_empty() { continue; }
            if let Ok(bytes) = std::fs::read(self.store.media_path(&name)) {
                let image = cache.load(bytes);
                let _ = image.wait();
                self.images.insert(name, image.pixels().clone());
            }
        }
    }

    pub fn import_image(&mut self, path: PathBuf) {
        let Ok(name) = self.store.import_media(&path) else {
            self.status = "Could not copy image into local storage.".to_owned();
            return;
        };
        let (size, pixels) = match &self.cache {
            Some(cache) => {
                let loaded = std::fs::read(self.store.media_path(&name)).ok().map(|bytes| {
                    let image = cache.load(bytes);
                    let _ = image.wait();
                    (image.intrinsic_size().unwrap_or([400.0, 400.0]), image.pixels().clone())
                });
                loaded.unwrap_or(([400.0, 400.0], Pixels::new()))
            }
            None => ([400.0, 400.0], Pixels::new()),
        };
        self.images.insert(name.clone(), pixels);
        let max_w = self.design.canvas.width as f32 * 0.7;
        let max_h = self.design.canvas.height as f32 * 0.7;
        let scale = (max_w / size[0]).min(max_h / size[1]).min(2.0);
        let id = store::new_id();
        let mut el = Element::image(&id, 0.0, 0.0, (size[0] * scale).round(), (size[1] * scale).round(), &name);
        el.x = (self.design.canvas.width as f32 - el.w) / 2.0;
        el.y = (self.design.canvas.height as f32 - el.h) / 2.0;
        self.design.elements.push(el);
        self.select(Some(id));
        self.commit();
        self.status = "Image added to canvas.".to_owned();
    }

    pub fn export_pixels(&self) -> (Vec<u8>, u32, u32) {
        crate::export::render_design(self)
    }
}
