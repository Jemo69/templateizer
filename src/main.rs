//! Templateizer: a small native image editor built with Rune.
//! `cargo run` opens the window; `-- --snap out.png --tree tree.json` renders headlessly.

#![forbid(unsafe_code)]

use rune::{AppSpec, Key, KeyEvent, Tx};

#[cfg(test)]
use rune::{Env, Runtime};

use templateizer::app::State;

fn on_key(s: &mut State, event: &KeyEvent, _: &mut Tx) -> bool {
    let command = match &event.key {
        Key::Command(c) => Some(*c),
        Key::Text(text) if event.mods.cmd => text.chars().next(),
        _ => None,
    };
    if let Some(c) = command {
        match c {
            'z' if event.mods.shift => s.redo(),
            'z' => s.undo(),
            'y' => s.redo(),
            'd' => s.duplicate(),
            _ => return false,
        }
        return true;
    }
    let step = if event.mods.shift { 10.0 } else { 1.0 };
    match event.key {
        Key::Delete | Key::Backspace => s.delete(),
        Key::Escape => s.select(None),
        Key::Left => s.nudge(-step, 0.0),
        Key::Right => s.nudge(step, 0.0),
        Key::Up => s.nudge(0.0, -step),
        Key::Down => s.nudge(0.0, step),
        _ => return false,
    }
    true
}

fn setup(s: &mut State, waker: rune::Waker) {
    s.setup(waker);
}

fn poll(s: &mut State, now: f64, _: &mut Tx) -> bool {
    if now - s.last_poll < 1.0 {
        return false;
    }
    s.last_poll = now;
    s.sync_from_disk()
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("poster", |s| s.load_starter("poster")),
            ("story", |s| s.load_starter("instagram-story")),
            ("thumbnail", |s| s.load_starter("youtube-thumbnail")),
        ],
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("Templateizer", (1360.0, 860.0), State::new, templateizer::view::view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use templateizer::model::ItemKind;
    use templateizer::store;

    fn test_state(root: std::path::PathBuf) -> State {
        let store = store::Store::at(root).unwrap();
        State::with_store(store)
    }

    fn frame(rt: &mut Runtime<State>) {
        rt.frame(0.0);
    }

    #[test]
    fn starter_template_loads_and_is_editable() {
        let root = std::env::temp_dir().join(format!("templateizer-ui-{}", store::new_id()));
        let mut rt = Runtime::new(test_state(root.clone()), templateizer::view::view, (1360.0, 860.0), Env::new(true, 1.0));
        frame(&mut rt);
        assert_eq!(rt.state.design.elements.len(), 6);

        let (x, y) = rt.find("starter-poster").expect("poster button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        frame(&mut rt);
        assert_eq!(rt.state.design.canvas.width, 794);
        assert_eq!(rt.state.design.canvas.height, 1123);
        assert_eq!(rt.state.design.elements.len(), 7);

        let (x, y) = rt.find("add-text").expect("add text button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        frame(&mut rt);
        assert_eq!(rt.state.design.elements.len(), 8);
        assert!(rt.state.selected_element().is_some());

        let before = rt.state.selected_element().unwrap().x;
        rt.state.nudge(10.0, 0.0);
        assert_eq!(rt.state.selected_element().unwrap().x, before + 10.0);
        rt.state.undo();
        assert_eq!(rt.state.selected_element().unwrap().x, before);
        rt.state.redo();
        assert_eq!(rt.state.selected_element().unwrap().x, before + 10.0);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn disk_storage_saves_design_and_template() {
        let root = std::env::temp_dir().join(format!("templateizer-save-{}", store::new_id()));
        let mut state = test_state(root.clone());
        state.fields.get_mut("save_name").replace_text("Smoke design");
        state.save_design();
        state.save_template();
        assert_eq!(state.store.list(ItemKind::Design).len(), 1);
        assert_eq!(state.store.list(ItemKind::Template).len(), 1);
        let id = state.store.list(ItemKind::Template)[0].id.clone();
        state.load_starter("quote-card");
        state.load_saved(ItemKind::Template, &id);
        assert_eq!(state.design.name, "Smoke design");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn offscreen_export_produces_native_size_rgba() {
        let root = std::env::temp_dir().join(format!("templateizer-export-{}", store::new_id()));
        let state = test_state(root.clone());
        let (rgba, width, height) = state.export_pixels();
        assert_eq!((width, height), (1080, 1080));
        assert_eq!(rgba.len(), (width * height * 4) as usize);
        std::fs::remove_dir_all(root).unwrap();
    }
}
