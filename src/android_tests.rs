//! Headless checks for the spec the Android shared library runs.
//!
//! These exercise the closures the Kotlin host drives, without a device or window.
//! Run with `cargo test --lib --no-default-features`.

use super::android_app_spec;
use crate::{app, store::Store};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn test_state() -> (app::State, PathBuf) {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("templateizer-android-{nanos}"));
    let state = app::State::with_store(Store::at(root.clone()).expect("temp store"));
    (state, root)
}

#[test]
fn android_spec_loads_the_poster_scene() {
    let spec = android_app_spec();
    assert_eq!(spec.title, "Templateizer");
    assert_eq!(spec.size, (360.0, 800.0));
    assert_eq!(spec.scenes.len(), 1);
    assert_eq!(spec.scenes[0].0, "poster");
    assert!(spec.setup.is_some());

    let (mut state, root) = test_state();
    assert_eq!(state.design.name, "Instagram post");
    spec.scenes[0].1(&mut state);
    assert_eq!(state.design.name, "Poster / flyer");
    fs::remove_dir_all(root).expect("remove temp store");
}

#[test]
fn android_spec_poll_runs_at_most_once_a_second() {
    let spec = android_app_spec();
    let poll = spec.poll.expect("poll");
    let (mut state, root) = test_state();
    let mut tx = rune::Tx::default();

    // Inside the one-second window the poll is skipped, so the clock does not advance.
    assert!(!poll(&mut state, 0.5, &mut tx));
    assert_eq!(state.last_poll, 0.0);

    // Past the window the poll runs; an unchanged store reports no change.
    assert!(!poll(&mut state, 1.5, &mut tx));
    assert_eq!(state.last_poll, 1.5);
    assert!(!poll(&mut state, 1.5, &mut tx));
    assert_eq!(state.last_poll, 1.5);

    poll(&mut state, 2.5, &mut tx);
    assert_eq!(state.last_poll, 2.5);
    fs::remove_dir_all(root).expect("remove temp store");
}
