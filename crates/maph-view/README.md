# maph-view

The rendering side of maph. The core stays dependency-free; this crate carries
three things:

| what | where | command |
| --- | --- | --- |
| the **shell**: one Bevy desktop, every scene as a windowed app | `src/shell/` | `cargo run` (from the repo root) |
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

Scenes are a Bevy state (`shell::scene::Scene`) and each one lives in its own
window of the workbench's desktop (`shell/wm.rs`): a classic-Mac windowing
system inside the one app window, defaulting to the classic desktop. Digit
keys `1..9` and `0` (music), the bottom-right taskbar tabs or `Tab` open /
focus an app's window; Hyperspace opens from the desktop's pink `Hyperspace`
menu-bar portal, the taskbar (`H hyperspace`), the classic Layers list or a
portal card. The focused window's scene is the `State<Scene>` active scene;
`--scene <name>` picks which window the desktop starts with.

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
| 9 | `classic` | back to classic | the workbench in the Back to Classic Figma kit's classic Mac design, built as real Bevy UI from the `classic/kit.rs` widget kit (SDF skin shapes + nodes + text): click a layer row, LOGIN / QUIT / Enter; `V` flips to the Figma export drawn by Vello; the desktop taskbar wears the skin sheet's `tab` |
| 0 | `music` | cyclotomic music bench | a written melody ending in a 12-bit seed; rule 110 grows the cool half, the circle of fifths and the exact `Z[ζ₁₂]` DFT readout track every column, and the whole roll plays itself (synth + audio) |
| H | `hyperspace` | hyperspace | the synthwave grid world: a live sunset/neon-grid `Material2d` with four real portal cards (music, donut, NCA, classic) and a pink `Hyperspace` portal on the desktop menu bar |

Every scene is a `Plugin` in `src/shell/<scene>.rs`: its systems gate on
`in_state(Scene::…)` and it builds entities in `OnEnter(Scene::…)`.
`shell::scene::clear_scene` despawns everything that is not app furniture on
`OnExit`, so a scene always enters an empty stage and there is no teardown to
write. App furniture (`Persistent`) is stamped once in the startup
`StateTransition` schedule, before the first `OnEnter`. The desktop chrome is
marked `Chrome`, which `clear_scene` also spares.

### Windows and sub-viewports (`shell/wm.rs`)

- **Desktop**: a 1292×820 lavender surface. One *screen* camera renders the
  chrome UI (menu bar, window frames with pinstriped title bars and the three
  boxes, the taskbar) cleared to `kit::DESKTOP`; its target is the OS window
  (or the headless offscreen image).
- **Windowing**: `Windows` (Reflect) holds open windows (`Win { scene, x, y,
  width, height, collapsed, zoomed, saved, z }`), the focused scene and the
  scenes that have rendered already. `WmActs { queue: Vec<WmAct> }` (Reflect)
  is the action layer: title-bar drag (`PointerDragStart/Drag/End`), the
  close / collapse / zoom boxes (`PointerClick`), the taskbar tabs, the digit
  keys, classic's LOGIN and layer-list double-click, and BRP all push
  `WmAct::Open(Scene) | Focus(Scene) | Close(Scene) | ToggleCollapse(Scene) |
  ToggleZoom(Scene) | Move(Scene, x, y) | Resize(Scene, w, h)`. `wm_apply` is
  the only place window state moves; focusing a window forwards its scene to
  `NextState<Scene>` only when it is not already active (`set_if_different`),
  so the press-to-focus path that runs on every click in a window body never
  re-enters a focused app and despawns its UI mid-click. Over BRP: `world_insert_resources
  resource=maph_shell::wm::WmActs value={"queue":[{"Open":"Nca"}]}` (tuple
  fields are JSON arrays: `{"Move":["Classic",80.0,60.0]}`).
- **Sub-viewport**: each scene owns a `DESKTOP × DESKTOP` view image
  (`ViewImages`, scale = window scale factor, 1 in headless). The active
  scene's camera targets its view image with `Camera.viewport` = the active
  window's content rect, so the scene's world and its UI render only inside
  the window; scene root UI nodes carry `UiTargetCamera(scene camera)`, chrome
  roots target the screen camera. Bevy UI sizes a camera's UI root to its
  viewport, so the scene's layout is window-local. Each window body is a
  clipped box showing the cropped view image (`WinShot` shifted by the content
  origin): inactive windows just show their last frame (frozen), a scene
  never focused yet shows a title placeholder.
- **Resize handles**: each window carries six invisible pickable `Edge`
  handles over its frame — N (top 2 px, above the title bar so the boxes stay
  clickable), S (bottom 5 px), E/W (5 px sides), and 10×10 SW/SE corners —
  each with a resize `EntityCursor`. Dragging one records `EdgeDrag` from the
  window rect at `PointerDragStart`; `drag_edge` computes the new rect with
  `resized_rect` (min 220×(TITLE_H+32), clamped to the desktop) and pushes
  `WmAct::Move` (for W/N, which shift the origin) + `WmAct::Resize` into
  `WmActs`. Handles hide while a window is collapsed. The taskbar floats above
  windows (`GlobalZIndex 100`), so a window's bottom-right corner sitting
  under it is covered by the taskbar tabs (resize from another edge, or move
  it clear). The scene picking mirror skips the outer 5 px of the content
  area (the resize-handle thickness) so an edge press is not also a scene-UI
  press.
- **Headless verification**: `--edge-probe` drives this exact path — see
  Flags; it verifies title drag, E, S, SE, W, N and SW drags end to end.
- **Picking**: Bevy UI's picking backend only serves pointers whose render
  target equals the camera's target — and a scene camera targets an image.
  `wm_pointer_stage` / `wm_pointer_emit` mirror the mouse's `PointerInput`
  messages onto a fixed custom `PointerId::Custom(Uuid)` whose `Location`
  target is the active scene's view image (same logical positions; the image
  scale matches the window scale), so hover, click, drag, scroll and keyboard
  focus reach the active scene's UI exactly as when it owned the window. The
  real mouse pointer keeps driving the window chrome. One physical click is
  thus both a chrome press (focus) and a scene press: with the focus no-op
  above, picking inside the focused app sees a stable entity from press to
  release and fires `PointerClick` normally.
- **Why not stacked cameras on one target**: Bevy 0.20 shares a main texture
  among cameras with the same `(target, usage, format, msaa)` and each
  camera's clear wipes the shared texture, while HDR cameras (donut, nca, em)
  get a separate format stack whose blits collide with LDR chrome cameras —
  the image-target design keeps one screen camera and gives every scene its
  own target, which also makes frozen frames free.

### Flags

App-level (read by `main.rs` / `shot.rs`):

- `--scene <name>` — start scene (default `classic`), i.e. which window the
  desktop starts with.
- `--screenshot <path>` — settle, save the primary window to `<path>`, exit.
  One shared system (`shot.rs`); each scene names its settle frame count
  (donut 150, nca 120, standard 90, graph 30, em/em3 `--frames` or 120/40).
- `--quit-after <frames>` — exit after n frames.
- `--auto-switch <frame>:<name>` — switch scenes at a frame (switch tests with
  no keyboard).
- `--headless` — no window: the app runs on `ScheduleRunnerPlugin` (60 Hz,
  `WinitPlugin` off), the screen (chrome) camera renders into an offscreen
  `1292×820` `Rgba8UnormSrgb` target (`headless.rs`), and `--screenshot` /
  BRP `Snap` capture that image with `Screenshot::image`. The BRP loop then
  needs no window, no focus, and never yields black frames.
- `--edge-probe` (with `--headless`) — after settling, synthesises mouse
  `PointerInput` messages through the real picking pipeline to drag the
  classic window's title bar and every resize handle (E, S, SE, W, N, SW),
  checks `Windows` after each drag against `resized_rect`/`moved_rect`, prints
  `edge-probe … OK/FAIL` lines and `EDGE_OK` / `EDGE_FAIL`, and exits with the
  verdict.
- `--portal-probe` (with `--headless`) — clicks the desktop menu bar's
  `Hyperspace` portal through the real picking path, checks its window opened
  and is active, then clicks the `MUSIC BENCH` portal card *inside* the
  Hyperspace sub-viewport and checks the Music window opened; prints
  `portal-probe … OK/FAIL` lines and `PORTAL_OK` / `PORTAL_FAIL`, and exits
  with the verdict. This covers the mirrored scene pointer, the `Portal`
  observer and the chrome-focus/picking interaction in one run.

Scene-level (read by that scene's plugin): `--atlas`, `--evolve`, `--nca`,
`--gauge` (donut); `--preset <name>`, `--seed`, `--palette`, `--bare`,
`--channel`, `--under-the-hood` (nca); `--frames` (em/em3 shot frame);
`--seed` (standard); `--music-step N`, `--music-paused`, `--music-silent`,
`--music-rule 90`, `--music-bpm N`, `--music-profile` (music). A `--screenshot`
run of the music scene is silent, paused and settles on the requested column
(default the first CA column).

### Live bridge

`bevy::remote` is on natively, so the bevy-mcp bridge drives the app at
`127.0.0.1:15702` — entities, components and resources, no restarts. (No web
transport; the browser build has no BRP.) A `maph_shell::shot::Snap { path }`
entity spawned over BRP captures the frame to `path` without exiting (in any
scene) — see `shot::bridge`.

Run the loop headless (`maph-shell --scene classic --headless`) so no window
is created and no focus is stolen; `Snap` then captures the offscreen target
at 1292×820. In a windowed run a Snap only works while the window is
frontmost — an occluded window captures pure black.

The classic UI is driven through a reflected **action queue**: spawn or
replace `maph_shell::classic::ClassicActs` over BRP with
`{"queue": [{"Select": "Nca"}]}`, `{"queue": ["ToggleSource"]}`,
`{"queue": ["Login"]}` or `{"queue": ["Quit"]}` and the same code path a
click/keypress takes applies it. `Row { selected }`, `SelectedTab` (on the
tab strip), `Choice` and `Text` are reflect-visible too.

The window manager has the matching queue: `maph_shell::wm::WmActs` with
`{"queue": [{"Open": "Nca"}]}`, `{"Focus": "Classic"}`, `{"Close": "Nca"}`,
`{"ToggleCollapse": "Nca"}`, `{"ToggleZoom": "Classic"}`, `{"Move":
["Classic", 80.0, 60.0]}`, `{"Resize": ["Nca", 420.0, 300.0]}` (tuple variants
are JSON arrays). `maph_shell::wm::Windows` reads back the open windows, the
active scene and the rendered (`warm`) scenes.

The apps expose their own reflected state too: `maph_shell::wm::Portal`
queries every real portal (the menu-bar chip plus the four Hyperspace cards,
each with its `target` scene), `maph_shell::hyperspace::HyperspaceRoot` and
`PortalCard` mark the world's UI, and `maph_shell::music::RollCanvas` marks
the editable roll. Clicking any `Portal` — human or probe — pushes
`WmAct::Open(target)` into `WmActs`; nothing opens a window by any other
route.

### The music bench (`src/shell/music/`, scene `0 music`)

`cargo run -- --scene music`, or click the `MUSIC BENCH` portal card in
Hyperspace (or the `0 music` taskbar tab). A 12-step "Ode to Joy" phrase in the
warm half ends on a C-major seed chord; the seed is a 12-bit mask over `μ₁₂`,
rule 110 (the Bell machine's `lane_rule` in `maph::pipeline::donut`) grows 12
cool generations from it, and every column plays: written columns at octave 4,
CA columns as the notes that are born at octave 5 over the lowest active pitch
class as a bass.

The right side is drawn on a small RGB software canvas into three images: the
circle of fifths (fifth order, active notes joined as a polygon), the sheet →
CA roll, and the 12 DFT energy bars (sqrt-scaled, species-coloured). The left
side is the exact readout from `score::analyze`, the same
`maph::unitary::dft::<Root<12>, 12>` as the receipt: `X(1)`, interval vector,
`E(1)`, the twelve `a + b√3` energies, playback state and `fps · paint ms`.
The playhead and the backdrop are the only things that move at frame rate; the
canvases repaint once per column.

The bench is a normal app window in the desktop (default 1052×770 at
`(100, 26)`); the three canvases were resized (`WHEEL_H 220`, `ROLL_H 250`,
`SPEC_H 118`) so the whole bench fits inside the content area above the
taskbar. Clicking the roll is a `PointerClick` observer on the `RollCanvas`
image node that reads the picking backend's normalized `HitData.position`:
the same mirrored-pointer path every other in-window control uses, so it works
identically in the windowed desktop, on a standalone `--scene music` run, and
over the MCP.

Keys: `space` play/pause, `N` step, `R` rewind, `C` cycles rule 110/90, `M`
sheet only/sheet+CA, `[`/`]` tempo, `←`/`→` scrub; click a written cell to
toggle a note (the seed column is the last written column and the CA's initial
condition, so editing it rewrites the automaton). `rodio` is native-only
(`playback`, no decoders); the browser app runs silent and the status line
says so.

Measurements with `--music-profile`: per-column paints are 2.6–7.8 ms (wheel
0.6–3.2 ms as the chord fills up, roll 0.5–1.5 ms, spectrum 0.3–0.6 ms), and
steady state is 60–75 fps (the first ~2 s after the window appears can sit near
50 fps while the GPU pipelines warm; the profile logs the rolling rate).
A direct cold start spends a few seconds in Bevy's first-frame pipeline
warm-up before the first presented frame.

### Hyperspace and its portals (`src/shell/hyperspace/`, scene `H hyperspace`)

The synthwave grid world is a fullscreen `Material2d` quad
(`assets/hyperspace.wesl`): a striped sunset over a neon perspective grid that
scrolls toward the viewer, with stars and a faint scanline. The material is
static — time comes from Bevy's `globals.time`, so the world needs no
per-frame system. It is a scene like every other app: its camera renders into
its view image, its window (default 892×632 at `(200, 70)`) is movable,
resizable, collapsible and zoomable through the same chrome, and its frozen
frame stays behind other windows when another app is focused.

The world's interface is real Bevy UI, not baked into the shader: a
`HyperspaceRoot` node carries a title plate, a legend and a dock of four
`Portal` cards — `MUSIC BENCH`, `DONUT PC`, `NCA`, `CLASSIC` — each a
`PortalCard` with hover styling. Every card carries `Portal { target }` and
`.observe(click_portal)`, so clicking it pushes `WmAct::Open(target)` into the
window manager and opens or focuses that app's actual window (the Music card
opens the music bench above; the Classic card returns to the launcher). The
desktop menu bar carries the same component on a pink `Hyperspace` chip, so
the grid world is one click from every app. `--portal-probe` exercises both:
menu portal → Hyperspace window, in-world Music card → Music window.

![the classic desktop](../../docs/shell-classic.png)

![Hyperspace over the classic desktop](../../docs/shell-portals.png)

![the music bench as a windowed app](../../docs/shell-music.png)

### The classic interface (`src/shell/classic/`, scene `9 classic`), the kit and the skin

SVG is the source of truth for interface visuals, and the classic kit is a
toolkit — real Bevy UI components, not a picture:

- **The widget kit** (`classic/kit.rs`): the Figma community kit *Back to
  Classic Figma* as composable Bevy UI. Tokens are the kit's palette (ink
  `#1A1A1A`, face `#CCCCCC`, paper `#DDDDDD`, light `#EEEEEE`, shade `#808080`,
  desktop `#CCCCFF`, navy wordmark) and metrics (19 px title bar, 13 px
  control box, 11 px body). Helpers spawn live entities and return them:
  `window` (1 px ink frame, pinstriped title bar with the three boxes, body
  column), `title_bar`, `tabs` (a headless `TabList` of `Tab`s:
  click/arrow/Enter select, `Selected` paints the active tab white),
  `panel`, `button` (skin `button` silhouette, `ui_widgets::Button` for
  press heat, `Activate` on click/Enter/Space, Tab focus + ink focus
  `Outline`, pointer cursor), `field` (read-only readout, returns
  `(field, text)`), `text_input` (real `EditableText` + `TextInput`: caret,
  selection, clipboard, IME, Esc to blur, Enter propagates), `row` (skin
  `row` silhouette; `Row { selected }` flips it to the inverted bar via
  `paint_rows`; a `ui_widgets::Button` too, `TabIndex(-1)` so it is
  click-focusable but not a Tab stop), `text`, `title_text`. All widgets
  derive `Reflect`; the scene root carries a `TabGroup`. `Kit` is the resource
  holding the body and title faces.
- **The scene** (`classic/mod.rs`) is the workbench's launcher built with the
  kit: the Figma sidebar (tabs + menu list) over the Layers window listing all
  eleven apps (`# 1 donut` … `# 9 classic`, `# 10 music`, `# 11 hyperspace`;
  the menu bar lives on the windowing system's desktop above the window), the
  white canvas with the login card (editable `Name:` `TextInput` — typing a
  scene name selects it — a `Scene:` readout, QUIT/LOGIN buttons), and the
  inspector with live Selection/Workbench lines. **Everything goes through an
  action layer**: observers (`Activate`, `PointerClick` double click), the
  keyboard (Enter, `V`), the text field and BRP all push into the reflected
  `ClassicActs { queue: Vec<Act> }` resource; `apply_acts` is the only system
  that mutates `Choice` / `NextState` / `SourceView` / exits. Acts:
  `Select(Scene)`, `Open(Scene)`, `Login`, `Quit`, `ToggleSource`. Click a row
  to select it; double-click, LOGIN or Enter opens that scene's window (a
  `WmAct::Open` on the window manager — the classic window stays open behind
  as a frozen frame); QUIT leaves. The classic UI fills its window: a flexible
  three-column layout (Figma sidebar + Layers window, canvas + login card,
  Inspector) sized for the window's content rect; the Figma export shows
  through `V` at the same size.
- **The Figma export** (`classic/svg.rs`, `assets/classic/main_window.svg`) is
  kept as the design source: pressing `V` flips between the kit-built UI and
  the export itself, which the scene's `VelloView` camera draws through
  `UiVelloSvg`. `svg.rs` walks the `usvg` tree itself because `vello_svg`'s
  walker wraps every `<g>` in a bounding-box clip layer — the Figma export
  has 2414 layers and Vello's renderer gives up past ~462 on this machine
  (blank canvas), so a layer is pushed only for a clip path, group opacity
  or blend mode (1049 with that rule). Raster images (Figma `<pattern>` fills
  are embedded PNGs) are decoded with `png` into `peniko::ImageData` brushes
  (`VelloImages` left the PNGs transparent); masks/filter effects (drop
  shadows) are skipped, never red-boxed.
- **SDF atlas + `UiMaterial`** (`skin/{sdf,material}.rs`, `assets/skin/skin.wgsl`).
  At startup `usvg` parses `assets/skin/shell.svg`; every `<path id="…">` is
  flattened (`usvg` segments: lines, subdivided quads and cubics, arcs already
  converted), moved into sheet space by the node's absolute transform, and
  rasterised as the **exact signed distance** per texel — unsigned distance to
  the nearest segment, sign from the fill rule's winding / even-odd crossings.
  Entries become cells in an `R8Unorm` atlas (`0.5 + 0.5·d/SPREAD`, clamped to
  ±1; `SPREAD = 10` texels, so cell borders all decode to +1 and bilinear
  filtering cannot bleed between cells). Any `Node` carrying [`skin::SkinNode`]
  gets a `SkinMaterial` in its layout rect (`MaterialNode`): the fragment
  shader samples the distance, derives anti-aliasing from `fwidth(sd)`, and
  composes fill (with a sheen), a rim band (`rim_width`, `rim_inset`) carrying
  a slow running wave, and an outside halo (`glow_radius`). Heat: `Hovered`
  (picking) → 1.0, `Pressed` (`Button` from `bevy::ui_widgets`) → 1.7,
  animated into the uniform by `material::animate`. The sheet's shapes are the
  kit's controls in classic Mac geometry and colours (paper `#DDDDDD`, ink
  `#1A1A1A`, the lavender `#CCCCFF` accent):

  ```rust
  // the persistent scene bar's tab (scene.rs): 52×18 visible
  let (_, _, width, height) = skin::node_rect((44.0, 18.0), (0.0, 0.0, 52.0, 18.0));
  commands.spawn((
      Node { width: px(width), height: px(height), ..default() },
      SkinNode::new("tab").fill(PAPER).rim(INK),
  ));
  ```

  Shape ids (all 100×100 squares so the atlas margin is the same fraction on
  both axes; the node stretches them): `tab` (scene bar, kit tabs), `row`
  (kit list rows and Back to Classic selection bar), `button` (kit buttons,
  login card QUIT/LOGIN). `skin::node_rect` computes the layout rect a node
  needs so the silhouette is drawn at the intended size: the atlas scales a
  shape's long side to 128 texels and pads the cell by `SPREAD` on every
  side, so the node is inset by that margin.

### Layout of `src/shell/`

```
headless.rs --headless: ScheduleRunner loop, offscreen 1292×820 screen target (chrome camera only)
main.rs     the one App::new: window, assets, theme, BRP, Vello, scene plugins, dev flags
scene.rs    Scene state, ActiveScene, Persistent furniture, taskbar tabs, clear_scene
wm.rs       the windowing system: Windows/WmActs, desktop chrome, per-scene view images,
            scene sub-viewport camera, custom scene picking pointer
shot.rs     --screenshot, flag(), and the BRP `Snap` live-shot bridge
palette.rs  shared card palette, heat ramp, sheet/label/card/img builders
orbit.rs    the shared orbit camera used by glyphs and play
donut/      mod.rs (the app), machine (GPU readback machine), gauge (WGSL surface),
            party (theme), feathers (chrome), atlas (every torus on one screen)
graph/      the editor: mod.rs, editor.rs, editor/{doc,inspector,interact,view}.rs
skin/       mod.rs (atlas resource, attach/animate wiring, node_rect), sdf.rs (usvg → SDF
            atlas, tests), material.rs (SkinMaterial UiMaterial, SkinNode, heat test)
classic/    mod.rs (the Back to Classic scene: the workbench built from the kit),
            kit.rs (the widget kit: tokens, window/title bar/tabs/panel/button/
            field/row/text, Kit resource, paint_rows), svg.rs (Figma SVG →
            VelloSvg source view: usvg walk, images/pattern fills, V toggle)
music/      mod.rs (the windowed music bench: score → roll, readouts, playhead),
            score.rs (sheet, rule 110/90, exact Z[ζ₁₂] analysis), draw.rs (the
            software canvas for the wheel/roll/spectrum), audio.rs (rodio synth,
            silent fallback on wasm)
hyperspace/ mod.rs (the synthwave grid world and its real portal cards)
em_pump.rs  the one compute pump, included twice via #[path] (em.rs, em3.rs)
nca.rs, glyphs.rs, play.rs, standard.rs
```

Assets: `assets/classic/main_window.svg` (the Figma export / design source),
`assets/skin/shell.svg` (the SDF skin sheet for tab/row/button), `assets/music.wesl`
(the bench's backdrop) and `assets/hyperspace.wesl` (the grid world).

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
the only trunk config. The taskbar works in the browser (digit keys); the page
starts on the default scene (`classic`) because the web has no `--scene`, and
the music bench runs silent there (`rodio` is native-only).

```
trunk serve                                     # dev
trunk build --release --cargo-profile web       # dist/ (profile.web)
cargo run -p maph-view --bin pack-web -- dist out/shell.html   # one file
```

## Examples

`examples/` are standalone PNG renderers (each `fn main` writes an image into
`out/`), one per idea: `cargo run -p maph-view --example de_bruijn`.
