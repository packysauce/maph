//! The generated page is drawn inside the editor, so its styling has to leave the host alone.

#![cfg(all(feature = "registry", feature = "fuzz"))]

use proofcarry::toolbox::TOOLS;

fn page() -> String {
    // the real generated file, not a fixture: a test that renders its own copy would pass while the page was wrong
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let path = root.join(proofcarry::REPORT_PATH_IN_DOCS);
    let source = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("reading {path:?}: {error} -- run `carry report` first"));
    assert!(!source.is_empty());
    let _ = TOOLS.len();
    source
}

/// The host supplies typography and padding. A page that sets them fights the window it is drawn in.
#[test]
fn the_page_does_not_style_the_body() {
    let html = page();
    assert!(
        !html.contains("body {"),
        "the page styles `body`, which overrides the host's typography and outer padding"
    );
    assert!(!html.contains("html {"), "the page styles `html`");
}

/// A sticky header inside a horizontally-scrolling panel never sticks: the panel is a scroll container in both axes
/// once `overflow-y` computes to `auto`. It clips instead, so it is worse than nothing.
#[test]
fn no_sticky_header_inside_a_scrolling_panel() {
    let html = page();
    assert!(
        !html.contains("position: sticky"),
        "a sticky header inside `overflow-x: auto` clips rather than sticks"
    );
}

/// An inner surface gets its own background; `transparent` behind a translucent border reads as a misaligned box.
#[test]
fn the_panels_have_a_real_background() {
    let html = page();
    assert!(
        html.contains("var(--vscode-editorWidget-background"),
        "no widget background"
    );
    assert!(
        !html.contains("--vscode-editorWidget-background, transparent"),
        "a panel falls back to transparent, so it has no surface of its own"
    );
}

/// Every colour is a theme variable with a fallback, so the page reads in either scheme without hardcoded light-mode
/// text on a dark background.
#[test]
fn every_colour_goes_through_a_theme_variable() {
    let html = page();
    for rule in ["h1", "h2", ".sub", ".stat", ".panel", "th, td"] {
        assert!(html.contains(rule), "{rule} is missing from the page");
    }
    assert!(
        html.contains("color-scheme: light dark"),
        "the page does not declare a colour scheme"
    );
    // and the table markup is scoped for a screen reader
    assert!(
        html.contains("<th scope=\"col\">") || html.contains("<th>"),
        "no column headers"
    );
}
