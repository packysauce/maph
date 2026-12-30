# the playground — one workstation, many views

The rendering surface of maph collapses into a single Bevy application.
`bevy_donut.rs` (2,768 lines) and `bevy_nca.rs` (1,310)
each re-implement an app skeleton, and jscpd (min-tokens 30, mild) measures
3,468 duplicated lines — 18.56% — across the old `play/` tree and the
`maph-view` examples. This file is the spec the refactor implements against.

(The fold already happened: the whole `play/` tree lives under
`crates/maph-view/src/bin/` now — each bin a directory carrying its own
modules — and the wasm lane rides the workspace's `[profile.web]`.)

## Measured duplication (the work list, ordered by payoff)

| lines | clones | resolution |
|---|---|---|
| 446 | bevy_em.rs ↔ bevy_em3.rs | one `em` module, dimension as a parameter |
| 195 | bevy_donut.rs (self) | mode scaffolding copied per mode: panel writers, material inits, key handlers, spawn blocks — dissolved by the view table |
| ~500 | maph-view `catalog.rs` ↔ 10+ examples | the catalog scaffolding moves into `maph-view/src/lib.rs`; examples import it |
| 162 | bevy_em.rs ↔ bevy_nca.rs | shared skeleton |
| 134 | bevy_glyphs.rs ↔ bevy_main.rs | glyph machinery into `glyphs.rs` |
| 120 | funnel_geography ↔ run_geography (maph-view) | shared geography helpers |
| 110 | bevy_donut.rs ↔ bevy_nca.rs | shared skeleton |
| 88 | bevy_donut.rs ↔ bevy_em.rs | shared skeleton |

## The shape

One binary — the playground — hosting every renderer as a **view**:

- **donut PC** — the certified machine: census lap, rule-110 evolve, NCA
  texture, gauge surface, slice bulk (the five modes are already a mode
  enum; the view is the mode).
- **em / em3** — the electromagnetic field renders (one module, two
  dimensionalities).
- **glyphs** — the glyph browser.
- **gallery** — the maph-view examples as an image view: the PNG outputs
  are textures, the example binaries remain the generators.

## Modules (the skeleton written once)

- `shell` — window bootstrap, feathers theme, orbit camera, keyboard
  routing, screenshot, `web_arguments`, the control-register writer
  pattern. Every view registers itself; nothing re-implements bootstrap.
- `machine` — Host/Frame/pipeline/dispatch/readback/dots (the certified
  machine's runtime).
- `gauge` — the U(1) field: field computation, the six-level ladder, the
  two shader strings (surface + slice) with their shared WGSL prelude as
  one string, the materials, the control register, the CSG march.
- `em` — the em/em3 pair.
- `glyphs` — the glyph browser.
- `gallery` — the maph-view PNG view.

## The UI

bevy_feathers, already in the tree (the donut's theme is its
`create_dark_theme`), full workstation widget set: `pane`/`subpane`/
`group` containers, `slider`, `number_input`, `select`, `checkbox`,
`toggle_switch`, `listview`, `menu`, `dialog`, `text_input`, labels,
icons. The chrome:

- a mode strip (the views, as select/buttons);
- a parameters pane whose sliders are **control registers**: hue drift,
  optical depth, wedge width, absorption, exposure — sliders write
  registers, never data RAM (the FPGA discipline, applied to the UI);
- a readout pane (the machine's VERIFY line, the ladder coherence
  receipt, the mode's own text).

egui was considered and declined: it adds an immediate-mode second
worldview to a crate that already speaks bevy's retained UI, for no
capability feathers lacks.

## The verification lane

No server, no background processes. The web build is packed into ONE
self-contained HTML by the committed bin `pack-web`
(`cargo run -p maph-view --bin pack-web -- <dist> <out.html> [--probe]`;
std-only, so building it never compiles bevy):
the loader's module import and the wasm become data: URLs — data: imports
and fetches work from `file://`, where the dist folder's relative fetches
are CORS-blocked at origin 'null'. `--probe` injects a never-hiding status
corner (console/error capture + adapter probe) for diagnosing a black
frame inside an embedded webview. The loop is:

    cd crates/maph-view
    trunk build --release --cargo-profile web -C Trunk-donut.toml --features bevy3d
    cargo run -p maph-view --bin pack-web -- dist-donut /tmp/web/donut.html --probe

and the preview pane or chat widget opens `/tmp/web/donut.html?mode=<mode>`
directly. Query strings survive on file:// paths — the URL is still the
CLI. The headless-CDP rig verifies the same file silently (boot text + lit
pixels; readback-gated modes report via the console stream, since the
readback loop starves CDP evaluates). Native windows open only on an
explicit ask — they steal focus. Measured lane map (29 Dec): the pane's
browser tab loads LAN http live but refuses WebGPU (insecure origin), its
internal proxy will not fetch loopback at all, and the chat ::preview
widget carries a secure context + WebGPU — it is the in-app surface for
the packed file.

## The discipline carried through

- data registers hold state; controls ride in their own register —
  the UI writes uniforms, never re-burns a ShaderBuffer;
- the field RAM is uploaded once per view setup;
- the URL is still the command line (`?view=slice&…`);
- the transcendental stays a leaf; the algebra stays exact.

## Bite order

1. `shell` extracted; bevy-donut consumes it (orbit/panel/keys/screenshot/
   web_arguments dedupe).
2. `gauge` extracted from bevy-donut (shaders, field, ladder, materials,
   control register) with the WGSL prelude as one shared string.
3. `machine` extracted; bevy-donut becomes a thin view over
   shell + machine + gauge.
4. em/em3 collapsed into `em`; bevy-nca folded in as the NCA view.
5. The playground binary: mode strip + parameters pane (feathers), all
   views registered.
6. maph-view `src/lib.rs`: the catalog scaffolding; examples rewired;
   the gallery view reads the outputs.
