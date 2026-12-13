# Templateizer

Templateizer is a small native desktop image editor built with Rune, the GPU-rendered Rust UI framework from anomalyco. Designs are made of layers you can move, resize, rotate, and restyle. Eight starter templates are included, and any design can be saved as a reusable template.

The app stores designs, templates, and comments as JSON on disk with a SQLite mirror. Images you add are copied into the same folder. There is no backend and no publishing step.

The repository is at https://github.com/Jemo69/templateizer.

## Requirements

Rust with edition 2024 support. Rune is pinned to the `dev` revision recorded in `Cargo.toml`, and the matching `[patch.crates-io]` entries are in the same file. Keep every Rune URL and revision identical when changing the pin.

On Linux, windowed runs need `libxkbcommon.so.0` and `libwayland-client.so.0`. Headless rendering needs neither a display server nor a Vulkan driver.

## Run

From this folder:

```
cargo run
```

Build a release binary with:

```
cargo build --release
```

Run the test suite with:

```
cargo test --profile dev
```

The plain `cargo test` profile also works. It optimises every Rune dependency, so it takes much longer to compile.

## Use it

Pick a template in the left panel to load a fully editable design. Click a layer to select it. Drag the layer to move it, drag a corner handle to resize it, and drag the round handle above it to rotate it. Arrow keys nudge the selection by one point, and Shift with an arrow key nudges by ten. `Ctrl/Cmd+Z` undoes, `Ctrl/Cmd+Shift+Z` or `Ctrl/Cmd+Y` redoes, and `Ctrl/Cmd+D` duplicates. `Delete` and `Escape` delete and deselect.

The right panel edits the selected layer: text, font family, weight, size, colour, alignment, fill, border, opacity, rotation, position, and dimensions. The Document section changes the canvas name, size, and background colour. Buttons in the left panel add text and shapes, and load templates from both the thumbnail grid and the text lists. Saved templates and designs appear in both.

"Image" opens a native file picker and places the image on the canvas as a new layer. "PNG" and "JPG" open a native save dialog and export the design at its native canvas size.

The canvas presets are 1080 x 1080, 1080 x 1920, 1280 x 720, and 794 x 1123 for A4 posters. Any size can also be typed into the Document fields.

## Comments and agents

The Comments section in the right panel holds notes tied to a design or a selected layer. Add a comment, then press "ok" on it once the requested change is done. Comments are stored in `comments.json` and mirrored into SQLite. The open app checks the store every second, so changes made by an agent appear without restarting.

The MCP server is a second binary that reads and writes the same store:

```
cargo run --bin mcp
```

Register it with an agent as a stdio MCP server pointing at the built `mcp` binary. It offers tools to list, read, save, and delete templates and designs, and to list, add, resolve, and delete comments. The `address_comments` prompt and `templateizer://workflow` resource tell the agent to fetch comments once, make the requested edits with `save_template` or `save_design`, then resolve each addressed comment. Repeated polling without edits is called out as incomplete work. This keeps the human and the agent working on the same templates while they are open.

## Releases

`.github/workflows/release.yml` runs on a `v*` tag or manual dispatch. It builds release binaries for Linux, Windows, and macOS, packs the binary, README, and LICENSE into archives, and builds signed debug APKs for Android arm64 and x86_64 using the vendored Rune Kotlin host and `scripts/android-apk.sh`. All artifacts attach to a GitHub Release. The APK carries an adaptive launcher icon from `android/res`. Before publishing, CI checks the manifest version against the release tag and the Rune revision in `Cargo.toml` against the workflow pin, so a release cannot ship with stale metadata. `.github/workflows/android-test-build.yml` runs on a push to `main` or manual dispatch. It runs the headless library checks, then uploads both signed debug APKs as downloadable build artifacts.

## Local storage

Designs, templates, and imported images live under `templateizer` in your data directory: `~/.local/share/templateizer` on Linux when `XDG_DATA_HOME` is unset, and `%LOCALAPPDATA%\Templateizer` on Windows. The files are `designs.json`, `templates.json`, `templateizer.sqlite`, and the `media` folder. Every save and delete updates both the JSON files and the SQLite database. If the JSON files are lost or emptied, the app recovers the entries from SQLite. Saving a design again creates a new entry, so earlier versions stay available.

## Headless checks

Debug builds include Rune's tooling flags. They render with the same layout and renderer as the window:

```
cargo run -- --list-scenes
cargo run -- --snap poster.png --scene poster --settle --size 1360x860 --scale 1
cargo run -- --tree tree.json --scene poster --settle
cargo run -- --script script.json --frames 24 --every 3 --strip strip.png
```

Run the Android library's spec checks on the build host, no device or window needed:

```
cargo test --lib --no-default-features
```

The `poster`, `story`, and `thumbnail` scenes load matching starter templates. Script events can tap keys such as `starter-quote-card` or `add-text`, and drag the canvas handles. Release builds need Rune's `tooling` feature for these flags.

## Source layout

`src/model.rs` defines designs, layers, and saved items. `src/templates.rs` holds the eight starter templates. `src/store.rs` reads and writes the JSON files and the mirrored SQLite database on disk. `src/app.rs` owns state, editing, history, and actions. `src/draw.rs` builds the view for a layer. `src/view.rs` holds the Rune view functions. `src/export.rs` renders a design offscreen and writes PNG or JPG. `src/main.rs` wires up the desktop app, keyboard shortcuts, scenes, and tests. `src/bin/mcp.rs` is the agent-facing MCP server. `src/lib.rs` shares the modules between the app, server, and Android host. `android/` and `scripts/android-apk.sh` hold the Android host and APK build.
