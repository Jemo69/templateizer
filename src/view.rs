use rune::tok::{self, type_};
use rune::{
    Align as TextAlign, Cx, Drag, El, FileDialogOptions, Phase, ScrollSpec, TextStyle, Tx, col, el,
    row, text, text_input,
};

use crate::app::State;
use crate::draw::element_view;
use crate::model::{ElementKind, ItemKind};
use crate::templates;

fn button(label: impl Into<String>, key: impl Into<String>, action: impl Fn(&mut State) + 'static) -> El {
    let t = tok::theme(false);
    let label = label.into();
    el().key(key).role("button").label(label.clone()).focusable(true)
        .h(28.0).px(9.0).radius(6.0).fill(t.card).border(1.0, t.card_border)
        .hover(t.hover).press(t.press)
        .child(text(label).font(type_::LABEL).color(t.text))
        .on_press(move |s: &mut State| action(s))
}

fn section(title: &str, body: El) -> El {
    let t = tok::theme(false);
    col().gap(8.0).py(10.0).px(12.0)
        .child(text(title).font(type_::SECTION).color(t.text_secondary))
        .child(body)
}

fn field(label: &str, key: &'static str, s: &State, multiline: bool) -> El {
    let t = tok::theme(false);
    let input = text_input(s.fields.get(key), type_::BODY)
        .key(key).label(label).px(8.0)
        .h(if multiline { 84.0 } else { 30.0 })
        .radius(6.0).fill(t.card).border(1.0, t.card_border).color(t.text)
        .on_edit(move |state: &mut State| state.fields.get_mut(key))
        .on_input_change(move |state: &mut State, _: &mut Tx| state.apply_field(key));
    let input = if multiline { input.wrap() } else { input.single_line().align_y(TextAlign::Center) };
    col().gap(4.0)
        .child(text(label).font(type_::LABEL).color(t.text_secondary))
        .child(input)
}

fn file_button(label: &str, key: &'static str, image: bool, jpg: bool) -> El {
    let t = tok::theme(false);
    el().key(key).role("button").label(label).focusable(true)
        .h(28.0).px(9.0).radius(6.0).fill(t.card).border(1.0, t.card_border)
        .hover(t.hover).press(t.press)
        .child(text(label).font(type_::LABEL).color(t.text))
        .on_press_tx(move |_: &mut State, tx: &mut Tx| {
            let name = format!("templateizer-design.{}", if jpg { "jpg" } else { "png" });
            let options = FileDialogOptions {
                title: if image { "Open image".into() } else { "Export design".into() },
                file_name: if image { None } else { Some(name) },
                ..Default::default()
            };
            if image {
                tx.open_file(options.filter("Images", &["png", "jpg", "jpeg", "webp"]),
                    |s: &mut State, result, _| match result {
                        Ok(Some(path)) => s.import_image(path),
                        Ok(None) => {}
                        Err(error) => s.status = format!("File dialog error: {error}"),
                    });
            } else {
                let extension = if jpg { "jpg" } else { "png" };
                tx.save_file(options.filter("Image", &[extension]), move |s: &mut State, result, _| {
                    match result {
                        Ok(Some(path)) => {
                            let (rgba, w, h) = s.export_pixels();
                            match crate::export::write(&path, &rgba, w, h, jpg) {
                                Ok(()) => s.status = format!("Exported {w} x {h} image."),
                                Err(error) => s.status = format!("Export failed: {error}"),
                            }
                        }
                        Ok(None) => {}
                        Err(error) => s.status = format!("File dialog error: {error}"),
                    }
                });
            }
        })
}

fn grid_card(label: impl Into<String>, swatch: &str, key: impl Into<String>, action: impl Fn(&mut State) + 'static) -> El {
    let t = tok::theme(false);
    let label = label.into();
    col().key(key).role("button").label(label.clone()).focusable(true)
        .w(104.0).h(78.0).px(6.0).py(6.0).radius(8.0).gap(4.0)
        .fill(t.card).border(1.0, t.card_border).hover(t.hover).press(t.press)
        .on_press(move |s: &mut State| action(s))
        .child(el().w_full().h(24.0).radius(4.0)
            .fill(crate::draw::color(swatch, rune::Color::WHITE)))
        .child(text(label).font(TextStyle::new(10.0, 500.0)).color(t.text).h(16.0))
}

fn short_label(name: &str) -> String {
    let short = match name {
        "Instagram post" => "IG post",
        "Instagram story" => "IG story",
        "YouTube thumbnail" => "YouTube",
        "Poster / flyer" => "Poster",
        "Sermon title card" => "Sermon",
        "Quote card" => "Quote",
        "Announcement" => "News",
        "Business card" => "Business",
        _ => return name.chars().take(11).collect(),
    };
    short.to_owned()
}

fn template_grid(s: &State) -> El {
    let mut cards: Vec<El> = Vec::new();
    for starter in templates::starters() {
        let id = starter.id;
        cards.push(grid_card(short_label(starter.label), starter.swatch, format!("grid-starter-{id}"),
            move |s| s.load_starter(id)));
    }
    for item in &s.templates {
        let id = item.id.clone();
        let load = id.clone();
        let background = item.design.canvas.background.clone();
        cards.push(grid_card(short_label(&format!("T: {}", item.name)), &background,
            format!("grid-template-{id}"), move |s| s.load_saved(ItemKind::Template, &load)));
    }
    for item in &s.designs {
        let id = item.id.clone();
        let load = id.clone();
        let background = item.design.canvas.background.clone();
        cards.push(grid_card(short_label(&format!("D: {}", item.name)), &background,
            format!("grid-design-{id}"), move |s| s.load_saved(ItemKind::Design, &load)));
    }
    let mut grid = col().gap(6.0);
    for pair in cards.chunks(2) {
        grid = grid.child(row().gap(6.0).children(pair.iter().cloned()));
    }
    grid
}

fn left_panel(s: &State) -> El {
    let t = tok::theme(false);
    let add = row().gap(6.0)
        .child(button("Text", "add-text", |s| s.add(ElementKind::Text)))
        .child(button("Rect", "add-rect", |s| s.add_shape(crate::model::ShapeKind::Rect)))
        .child(button("Ellipse", "add-ellipse", |s| s.add_shape(crate::model::ShapeKind::Ellipse)))
        .child(button("Tri", "add-triangle", |s| s.add_shape(crate::model::ShapeKind::Triangle)))
        .child(button("Line", "add-line", |s| s.add_shape(crate::model::ShapeKind::Line)))
        .child(file_button("Image", "add-image", true, false));

    let mut presets = row().gap(6.0);
    for (label, w, h) in [
        ("Square", 1080u32, 1080u32), ("Story", 1080, 1920),
        ("Thumbnail", 1280, 720), ("A4", 794, 1123),
    ] {
        presets = presets.child(button(label, format!("preset-{w}-{h}"), move |s| s.preset(w, h)));
    }

    let mut starters = col().gap(5.0);
    for starter in templates::starters() {
        let id = starter.id;
        let swatch = crate::draw::color(starter.swatch, rune::Color::WHITE);
        let label = format!("{} ({})", starter.label, starter.size);
        starters = starters.child(row().gap(6.0).items_center()
            .child(el().w(10.0).h(10.0).radius(3.0).fill(swatch))
            .child(button(label, format!("starter-{id}"), move |s| s.load_starter(id))));
    }

    let mut designs = col().gap(5.0);
    for item in &s.designs {
        let id = item.id.clone();
        let name = item.name.clone();
        let load = id.clone();
        let remove = id.clone();
        designs = designs.child(row().gap(4.0)
            .child(button(name, format!("load-design-{id}"), move |s| s.load_saved(ItemKind::Design, &load)))
            .child(button("x", format!("delete-design-{id}"), move |s| s.delete_saved(ItemKind::Design, &remove))));
    }
    if s.designs.is_empty() {
        designs = designs.child(text("No saved designs yet.").font(type_::LABEL).color(t.text_secondary));
    }

    let mut saved_templates = col().gap(5.0);
    for item in &s.templates {
        let id = item.id.clone();
        let name = item.name.clone();
        let load = id.clone();
        let remove = id.clone();
        saved_templates = saved_templates.child(row().gap(4.0)
            .child(button(name, format!("load-template-{id}"), move |s| s.load_saved(ItemKind::Template, &load)))
            .child(button("x", format!("delete-template-{id}"), move |s| s.delete_saved(ItemKind::Template, &remove))));
    }
    if s.templates.is_empty() {
        saved_templates = saved_templates.child(text("No saved templates yet.").font(type_::LABEL).color(t.text_secondary));
    }

    let content = col().gap(2.0)
        .child(section("Add element", add))
        .child(section("Canvas size", presets))
        .child(section("Template grid", template_grid(s)))
        .child(section("Starter templates", starters))
        .child(section("Your templates", saved_templates))
        .child(section("Saved designs", designs));

    col().key("left").w(240.0).h_full().fill(t.card).border(1.0, t.card_border)
        .child(col().key("left-scroll").w_full().grow(1.0).min_h(0.0)
            .scroll(ScrollSpec::default()).child(content))
}

fn handle(s: &State, element: &crate::model::Element, mode: &'static str, key: &'static str) -> El {
    let t = tok::theme(false);
    let zoom = s.zoom;
    let x = element.x * zoom;
    let y = element.y * zoom;
    let w = element.w * zoom;
    let h = element.h * zoom;
    let (px, py) = match mode {
        "nw" => (x - 5.0, y - 5.0),
        "ne" => (x + w - 5.0, y - 5.0),
        "sw" => (x - 5.0, y + h - 5.0),
        "se" => (x + w - 5.0, y + h - 5.0),
        _ => (x + w / 2.0 - 5.0, y - 30.0),
    };
    let id = element.id.clone();
    el().key(key).absolute(px, py).size(10.0, 10.0)
        .radius(if mode == "rotate" { 5.0 } else { 2.0 })
        .fill(t.indicator).border(1.0, t.text)
        .on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| {
            match d.phase {
                Phase::Down => {
                    s.drag_start = Some(s.design.clone());
                    s.selected = Some(id.clone());
                }
                Phase::Move => {
                    let zoom = s.zoom;
                    let original = s.drag_start.as_ref()
                        .and_then(|start| start.selected(Some(&id)).cloned());
                    if let (Some(orig), Some(current)) = (original, s.design.selected_mut(Some(&id))) {
                        if mode == "rotate" {
                            current.rotation = (orig.rotation + d.dy.atan2(d.dx).to_degrees()).round();
                        } else {
                            let dx = d.dx / zoom;
                            let dy = d.dy / zoom;
                            let mut x = orig.x;
                            let mut y = orig.y;
                            let mut w = orig.w;
                            let mut h = orig.h;
                            if mode.contains('e') { w = (orig.w + dx).max(20.0); }
                            if mode.contains('s') { h = (orig.h + dy).max(20.0); }
                            if mode.contains('w') {
                                w = (orig.w - dx).max(20.0);
                                x = orig.x + orig.w - w;
                            }
                            if mode.contains('n') {
                                h = (orig.h - dy).max(20.0);
                                y = orig.y + orig.h - h;
                            }
                            current.x = x.round(); current.y = y.round();
                            current.w = w.round(); current.h = h.round();
                        }
                    }
                    tx.instant();
                }
                Phase::Up => {
                    if d.cancelled() {
                        if let Some(start) = s.drag_start.take() { s.design = start; }
                    } else {
                        s.drag_start = None;
                        s.commit();
                    }
                    s.sync_fields();
                }
            }
        })
}

fn canvas_element(s: &State, el: &crate::model::Element, selected: bool) -> El {
    let id = el.id.clone();
    let mut node = element_view(el, s.zoom, &s.images).key(format!("canvas/{}", el.id));
    let tap_id = id.clone();
    node = node.on_press(move |s: &mut State| {
        if s.selected.as_deref() != Some(tap_id.as_str()) {
            s.select(Some(tap_id.clone()));
        }
    });
    let move_id = id.clone();
    node = node.on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| {
        match d.phase {
            Phase::Down => {
                s.drag_start = Some(s.design.clone());
                if s.selected.as_deref() != Some(move_id.as_str()) {
                    s.select(Some(move_id.clone()));
                }
                let x = s.design.selected(Some(&move_id)).map(|el| el.x).unwrap_or(0.0);
                let y = s.design.selected(Some(&move_id)).map(|el| el.y).unwrap_or(0.0);
                d.set_data_rect([x, y, 0.0, 0.0]);
            }
            Phase::Move => {
                let origin = d.data_rect();
                let zoom = s.zoom;
                if let Some(current) = s.design.selected_mut(Some(&move_id)) {
                    current.x = (origin[0] + d.dx / zoom).round();
                    current.y = (origin[1] + d.dy / zoom).round();
                }
                tx.instant();
            }
            Phase::Up => {
                if d.cancelled() {
                    if let Some(start) = s.drag_start.take() { s.design = start; }
                } else {
                    s.drag_start = None;
                    s.commit();
                }
                s.sync_fields();
            }
        }
    });
    if selected {
        node = node.border(1.0, tok::theme(false).indicator);
    }
    node
}

fn workspace(s: &State) -> El {
    let t = tok::theme(false);
    let tools = row().gap(6.0).items_center()
        .child(button("Undo", "undo", |s| s.undo()))
        .child(button("Redo", "redo", |s| s.redo()))
        .child(button("-", "zoom-out", |s| s.set_zoom(s.zoom - 0.1)))
        .child(text(format!("{}%", (s.zoom * 100.0).round() as i32)).font(type_::LABEL).color(t.text))
        .child(button("+", "zoom-in", |s| s.set_zoom(s.zoom + 0.1)))
        .child(button("Deselect", "deselect", |s| s.select(None)))
        .child(button("Front", "front", |s| s.reorder(isize::MAX)))
        .child(button("Fwd", "forward", |s| s.reorder(1)))
        .child(button("Back", "backward", |s| s.reorder(-1)))
        .child(button("Bottom", "bottom", |s| s.reorder(isize::MIN)))
        .child(button("Dup", "duplicate", |s| s.duplicate()))
        .child(button("Del", "delete", |s| s.delete()));

    let mut stage = el().key("stage")
        .size(s.design.canvas.width as f32 * s.zoom, s.design.canvas.height as f32 * s.zoom)
        .fill(crate::draw::color(&s.design.canvas.background, rune::Color::WHITE))
        .border(1.0, t.card_border)
        .clip_soft(0.0);
    for element in &s.design.elements {
        stage = stage.child(canvas_element(s, element, Some(element.id.as_str()) == s.selected.as_deref()));
    }
    if let Some(id) = &s.selected {
        if let Some(el) = s.design.selected(Some(id)) {
            for (mode, key) in [
                ("nw", "handle-nw"), ("ne", "handle-ne"), ("sw", "handle-sw"),
                ("se", "handle-se"), ("rotate", "handle-rotate"),
            ] {
                stage = stage.child(handle(s, el, mode, key));
            }
        }
    }

    col().key("workspace").grow(1.0).min_h(0.0).fill(t.bg)
        .child(col().key("toolbar").h(40.0).px(10.0).fill(t.card)
            .border(1.0, t.card_border).child(tools))
        .child(col().key("stage-scroll").grow(1.0).min_h(0.0).center()
            .scroll(ScrollSpec::default()).child(stage))
        .child(row().key("status").h(26.0).px(10.0)
            .child(text(s.status.clone()).font(type_::LABEL).color(t.text_secondary)))
}

fn right_panel(s: &State) -> El {
    let t = tok::theme(false);
    let mut content = col().gap(2.0)
        .child(section("Document", col().gap(8.0)
            .child(field("Name", "name", s, false))
            .child(row().gap(6.0)
                .child(field("Width", "canvas_w", s, false))
                .child(field("Height", "canvas_h", s, false)))
            .child(field("Background hex", "canvas_bg", s, false))))
        .child(section("Save on disk", col().gap(6.0)
            .child(field("Save name", "save_name", s, false))
            .child(row().gap(6.0)
                .child(button("Save design", "save-design", |s| s.save_design()))
                .child(button("Template", "save-template", |s| s.save_template())))))
        .child(section("Export", row().gap(6.0)
            .child(file_button("PNG", "export-png", false, false))
            .child(file_button("JPG", "export-jpg", false, true))));

    let mut comments = col().gap(6.0)
        .child(field("Comment author", "comment_author", s, false))
        .child(field("Comment", "comment_body", s, true))
        .child(button("Add comment", "add-comment", |s| s.add_comment()));
    for comment in &s.comments {
        let id = comment.id.clone();
        let resolve = id.clone();
        let remove = id.clone();
        let label = if comment.resolved {
            format!("done: {}", comment.summary())
        } else {
            format!("{} -> {}", comment.target, comment.summary())
        };
        comments = comments.child(row().gap(4.0).items_center()
            .child(text(label).font(type_::LABEL).color(t.text).h(30.0).shrink())
            .child(if comment.resolved { el() } else {
                button("Done", format!("resolve-{id}"), move |s| s.resolve_comment(&resolve))
            })
            .child(button("x", format!("delete-comment-{id}"), move |s| s.delete_comment(&remove))));
    }
    if s.comments.is_empty() {
        comments = comments.child(text("No comments yet.").font(type_::LABEL).color(t.text_secondary));
    }
    content = content.child(section("Comments", comments));

    if let Some(el) = s.selected_element() {
        let mut editor = col().gap(8.0);
        editor = editor.child(row().gap(6.0)
            .child(button("Deselect", "clear-selection", |s| s.select(None)))
            .child(button("Duplicate", "editor-duplicate", |s| s.duplicate()))
            .child(button("Delete", "editor-delete", |s| s.delete())));
        if el.kind == ElementKind::Text {
            editor = editor.child(field("Text", "text", s, true));
        }
        editor = editor.child(row().gap(6.0)
            .child(button(format!("Font: {}", el.font), "cycle-font", |s| s.cycle("font")))
            .child(button(format!("Weight: {}", el.weight), "cycle-weight", |s| s.cycle("weight"))));
        editor = editor.child(row().gap(6.0)
            .child(button(format!("Align: {}", el.align.label()), "cycle-align", |s| s.cycle("align")))
            .child(button(format!("Shape: {:?}", el.shape), "cycle-shape", |s| s.cycle("shape"))));
        editor = editor.child(row().gap(6.0)
            .child(button(format!("Fit: {:?}", el.fit), "cycle-fit", |s| s.cycle("fit"))));
        editor = editor.child(row().gap(6.0)
            .child(field("Size", "font_size", s, false))
            .child(field("Line height", "line_height", s, false)));
        editor = editor.child(row().gap(6.0)
            .child(field("Colour", "color", s, false))
            .child(field("Fill", "fill", s, false)));
        editor = editor.child(row().gap(6.0)
            .child(field("Border", "stroke", s, false))
            .child(field("Border px", "stroke_width", s, false)));
        editor = editor.child(row().gap(6.0)
            .child(field("X", "x", s, false))
            .child(field("Y", "y", s, false)));
        editor = editor.child(row().gap(6.0)
            .child(field("W", "w", s, false))
            .child(field("H", "h", s, false)));
        editor = editor.child(row().gap(6.0)
            .child(field("Rotation", "rotation", s, false))
            .child(field("Opacity", "opacity", s, false)));
        editor = editor.child(field("Radius", "radius", s, false));
        content = content.child(section("Selected element", editor));
    } else {
        content = content.child(section("Selected element",
            text("Select an element on the canvas. Drag to move, corner handles resize, round handle rotates.")
                .font(type_::LABEL).color(t.text_secondary)));
    }

    col().key("right").w(280.0).h_full().fill(t.card).border(1.0, t.card_border)
        .child(col().key("right-scroll").grow(1.0).min_h(0.0)
            .scroll(ScrollSpec::default()).child(content))
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let _ = cx;
    let t = tok::theme(false);
    row().key("root").w_full().h_full().fill(t.bg)
        .child(left_panel(s))
        .child(workspace(s))
        .child(right_panel(s))
}
