# maph-view

The rendering side of maph. The core stays dependency-free; this crate carries
three things:

| what | where | command |
| --- | --- | --- |
| the **shell**: one Bevy window, every scene as a plugin | `src/shell/` | `cargo run` (from the repo root) |
| the PNG example gallery (67 example programs, one per idea) | `examples/` | `cargo run -p maph-view --example anf` |
| helper binaries | `src/bin/` | `nca-verify`, `maph-play`, `pack-web` |

## The shell (`maph-shell`)

`cargo run` at the workspace root is the shell: `crates/maph-view` is the one
`default-members` entry and its `default-run` is `maph-shell`. The default
features are exactly what the shell needs — `default = ["registry", "bevy3d"]`
(`registry` keeps the graph editor's `#[maph]` row registered; `bevy3d` is
`dep:bevy`, `bevy/3d_bevy_render` and the skin's vector stack — `bevy_vello`
(Vello, SVG by `vello_svg`), `usvg` and `tiny-skia-path`). Nothing needs a
`--features` flag.

- `cargo donut` (`.cargo/config.toml` alias) adds the `fast` feature: Bevy as a
  dynamic library so rebuilds relink instead of relinking the engine.
- `cargo check -p maph-view --no-default-features` builds the crate without Bevy.

### Scenes

Scenes are a Bevy state (`shell::scene::Scene`). Digit keys `1..9` and `0`, or `Tab`,
switch; the current scene shows in the bottom-right scene bar and in the
window title; `--scene <name>` picks the start scene.

| # | name | title | what it is |
| --- | --- | --- | --- |
| 1 | `donut` | the donut | the certified class machine on the torus: `E` flips lap ↔ evolve, sub-views NCA, gauge, slice, atlas (`A`), party theme (`T`) |
| 2 | `nca` | the neural cellular automaton | the f32 MultiNCA on the GPU, bare grid `B`, palettes `P`, `F1`–`F4` channels, `H` raw readback |
| 3 | `graph` | node graph | the node graph editor: document (`#[maph]` statements), inspector, wire editing |
| 4 | `glyphs` | ABC flow | the ABC flow sampled as 3D arrows |
| 5 | `play` | play | the fullscreen `Material2d` piece (`assets/play.wesl`) |
| 6 | `em` | electromagnetic field (2d) | TMz on 128² cells, GPU compute |
| 7 | `em3` | electromagnetic field (3d) | the Yee cube, GPU compute |
| 8 | `standard` | the standard model | one generation's exact ledger beside three live gauge link fields (U(1)_Y 256², SU(2)_L Hurwitz 32², SU(3)_c monomials 32²) |
| 9 | `skin` | the skin | SVG-sourced skinning: the sheet and an ornament drawn by Vello (`UiVelloSvg`) and a live `UiVelloScene` beside the same shapes as nodes wearing the SDF `UiMaterial` (`SkinNode`) |
| 0 | `music` | cyclotomic music bench | a written melody ending in a 12-bit seed; rule 110 grows the cool half, the circle of fifths and the exact `Z[ζ₁₂]` DFT readout track every column, and the whole roll plays itself (synth + audio) |

Every scene is a `Plugin` in `src/shell/<scene>.rs` (or a folder): its systems gate on
`in_state(Scene::…)` and it builds entities in `OnEnter(Scene::…)`.
`shell::scene::clear_scene` despawns everything that is not app furniture on
`OnExit`, so a scene always enters an empty stage and there is no teardown to
write. App furniture (`Persistent`) is stamped once in the startup
`StateTransition` schedule, before the first `OnEnter`.

### The music bench (`src/shell/music/`, scene `0 music`)

`cargo run -- --scene music`, or `0music` from the bottom bar. A 12-step
"Ode to Joy" phrase in the warm half ends on a C-major seed chord; the seed is
a 12-bit mask over `μ₁₂`, rule 110 (the Bell machine's `lane_rule` in
`maph::pipeline::donut`) grows 12 cool generations from it, and every column
plays: written columns at octave 4, CA columns as the notes that are born at
octave 5 over the lowest active pitch class as a bass.

The right side is drawn on a small RGB software canvas into three images: the
circle of fifths (fifth order, active notes joined as a polygon), the sheet →
CA roll, and the 12 DFT energy bars (sqrt-scaled, species-coloured). The left
side is the exact readout from `score::analyze`, the same
`maph::unitary::dft::<Root<12>, 12>` as the receipt: `X(1)`, interval vector,
`E(1)`, the twelve `a + b√3` energies, playback state and `fps · paint ms`.
The playhead and the backdrop are the only things that move at frame rate; the
canvases repaint once per column.

Keys: `space` play/pause, `N` step, `R` rewind, `C` cycles rule 110/90, `M`
sheet only/sheet+CA, `[`/`]` tempo, `←`/`→` scrub; click a written cell to
toggle a note (the seed column is the last written column and the CA's initial
condition, so editing it rewrites the automaton). `rodio` is native-only
(`playback`, no decoders); the browser scene runs silent and the status line
says so.

Measurements with `--music-profile`: per-column paints are 2.6–7.8 ms (wheel
0.6–3.2 ms as the chord fills up, roll 0.5–1.5 ms, spectrum 0.3–0.6 ms), and
steady state is 60–75 fps (the first ~2 s after the window appears can sit near
50 fps while the GPU pipelines warm; the profile logs the rolling rate).
A direct cold start spends a few seconds in Bevy's first-frame pipeline
warm-up before the first presented frame — the donut does the same, and
switching from the donut to `0music` has no such stall.

### Flags

App-level (read by `main.rs` / `shot.rs`):

- `--scene <name>` — start scene (default `donut`).
- `--screenshot <path>` — settle, save the primary window to `<path>`, exit.
  One shared system (`shot.rs`); each scene names its settle frame count
  (donut 150, nca 120, standard 90, graph 30, em/em3 `--frames` or 120/40).
- `--quit-after <frames>` — exit after n frames.
- `--auto-switch <frame>:<name>` — switch scenes at a frame (switch tests with
  no keyboard).

Scene-level (read by that scene's plugin): `--atlas`, `--evolve`, `--nca`,
`--gauge` (donut); `--preset <name>`, `--seed`, `--palette`, `--bare`,
`--channel`, `--under-the-hood` (nca); `--frames` (em/em3 shot frame);
`--seed` (standard); `--music-step N`, `--music-paused`, `--music-silent`,
`--music-rule 90`, `--music-bpm N`, `--music-profile` (music). A `--screenshot`
run of the music scene is silent, paused and settles on the first CA column by
default.

### Live bridge

`bevy::remote` is on natively, so the bevy-mcp bridge drives the window at
`127.0.0.1:15702` — entities, components and resources, no restarts. (No web
transport; the browser build has no BRP.) A `maph_shell::shot::Snap { path }`
entity spawned over BRP captures the window to `path` without exiting (in any
scene) — see `shot::bridge`.

### The skin (`src/shell/skin/`, scene `9 skin`)

SVG is the source of truth for interface visuals, two ways:

- **SDF atlas + `UiMaterial`** (`sdf.rs`, `material.rs`, `assets/skin/skin.wgsl`).
  On the first entry to the `skin` scene, `usvg` parses `assets/skin/shell.svg`;
  every `<path id="…">` is flattened (`usvg` segments: lines, subdivided quads
  and cubics, arcs already converted), moved into sheet space by the node's
  absolute transform, and rasterised as the **exact signed distance** per texel
  — unsigned distance to the nearest segment, sign from the fill rule's winding
  / even-odd crossings. Entries become cells in an `R8Unorm` atlas
  (`0.5 + 0.5·d/SPREAD`, clamped to ±1; `SPREAD = 10` texels, so cell borders
  all decode to +1 and bilinear filtering cannot bleed between cells).
  Any `Node` carrying [`skin::SkinNode`] gets a `SkinMaterial` in its layout
  rect (`MaterialNode`): the fragment shader samples the distance, derives
  anti-aliasing from `fwidth(sd)`, and composes fill (with a sheen), a rim band
  (`rim_width`, `rim_inset`) carrying a slow running wave, and an outside halo
  (`glow_radius`). Heat: `Hovered` (picking) → 1.0, `Pressed` (`Button` from
  `bevy::ui_widgets`) → 1.7, animated into the uniform by `material::animate`:

  ```rust
  commands.spawn((
      Node { width: px(210.0), height: px(79.0), ..default() },
      SkinNode::new("button")
          .fill(Color::srgb(0.07, 0.05, 0.2))
          .rim(CYAN)
          .glow(CYAN, 5.0)
          .rim_width(2.2)
          .rim_inset(2.2),
      bevy::ui_widgets::Button,          // PointerPress inserts `Pressed`
  ));
  ```

  The sheet's shape ids: `card`, `button`, `chip`, `ring`, `star4`, `diamond`,
  `chevron`, `hex` (add a path with an `id` and it is in the atlas on the next
  run; `SkinNode` logs a warning for unknown names).
- **Vello** (`bevy_vello 0.15`, `VelloPlugin` in `main.rs`): the same sheet and
  an ornament (`assets/skin/ornament.svg`) as `UiVelloSvg` nodes in UI space,
  plus a hand-built `UiVelloScene` (kurbo shapes → `vello::Scene`) rewritten
  every frame in `skin/scene.rs`. Vello composes on cameras carrying
  `VelloView` (the `skin` scene's camera is the only one that has it).

Note: the `SDF` cell pads ~7% on each side (the 10-texel SPREAD margin), so a
node's visible silhouette is inset from its layout rect by that fraction; give
children padding accordingly (the demo card uses 56/44 px on a 360×340 node).

### Layout of `src/shell/`

```
main.rs     the one App::new: window, assets, theme, BRP, Vello, scene plugins, dev flags
scene.rs    Scene state, ActiveScene, Persistent furniture, scene bar, clear_scene
shot.rs     --screenshot, flag(), and the BRP `Snap` live-shot bridge
palette.rs  shared card palette, heat ramp, sheet/label/card/img builders
orbit.rs    the shared orbit camera used by glyphs and play
donut/      mod.rs (the app), machine (GPU readback machine), gauge (WGSL surface),
            party (theme), feathers (chrome), atlas (every torus on one screen)
graph/      the editor: mod.rs, editor.rs, editor/{doc,inspector,interact,view}.rs
skin/       mod.rs (atlas resource, attach/animate wiring), sdf.rs (usvg → SDF atlas,
            tests), material.rs (SkinMaterial UiMaterial, SkinNode, heat test),
            scene.rs (the `skin` showcase + the live vello scene)
music/      mod.rs (the scene, UI and playhead), score.rs (sheet, rule 110/90,
            exact DFT in Z[ζ₁₂]), draw.rs (the software canvas), audio.rs (rodio synth)
em_pump.rs  the one compute pump, included twice via #[path] (em.rs, em3.rs)
nca.rs, glyphs.rs, play.rs, standard.rs
```

To add a scene: a `Scene` variant in `scene.rs` (`ALL`, `name`, `title`, and
the digit row), a module exporting a `Plugin`, one line in the `add_plugins`
list in `main.rs`, and `shot::install(app, Scene::X, <settle frames>)` if it
takes screenshots.

## Helper binaries

- `nca-verify` — CPU verification of the NCA kernels against the GPU readback.
- `maph-play` — the CPU renderer and shader tool: `list`, `render`, `check`,
  `em3`, `shader`, `probe`, and `bevy-shader <piece>` which writes
  `assets/play.wesl` for the play scene.
- `pack-web` — packs a trunk `dist/` into one self-contained HTML file.

## The web lane

One page, the whole shell: `index.html` loads `maph-shell` and `Trunk.toml` is
the only trunk config. The scene bar works in the browser (digit keys); the
page starts on the donut because the web has no `--scene`.

```
trunk serve                                     # dev
trunk build --release --cargo-profile web       # dist/ (profile.web)
cargo run -p maph-view --bin pack-web -- dist out/shell.html   # one file
```

## Examples

`examples/` are standalone PNG renderers (each `fn main` writes an image into
`out/`), one per idea: `cargo run -p maph-view --example de_bruijn`.
