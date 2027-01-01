# maph-view

The rendering side of maph. The core stays dependency-free; this crate carries
three things:

| what | where | command |
| --- | --- | --- |
| the **shell**: one Bevy desktop, a suite of windowed apps | `src/shell/` | `cargo run` (from the repo root) |
| the PNG example gallery (67 example programs, one per idea) | `examples/` | `cargo run -p maph-view --example anf` |
| helper binaries | `src/bin/` | `nca-verify`, `maph-play`, `pack-web` |

## The shell (`maph-shell`)

`cargo run` at the workspace root is the shell: `crates/maph-view` is the one
`default-members` entry and its `default-run` is `maph-shell`. The default
features are exactly what the shell needs — `default = ["registry", "bevy3d"]`
(`registry` keeps the graph editor's `#[maph]` row registered; `bevy3d` is
`dep:bevy`, `bevy/3d_bevy_render`, and `usvg`/`tiny-skia-path` for the skin's
SDF atlas). Nothing needs a `--features` flag.

- `cargo donut` (`.cargo/config.toml` alias) adds the `fast` feature: Bevy as a
  dynamic library so rebuilds relink instead of relinking the engine.
- `cargo check -p maph-view --no-default-features` builds the crate without Bevy.

The window is a classic-Mac **System 9 desktop**: a menu bar, a taskbar, and
movable, resizable, focusable app windows (`desktop/`). The programs are a
small, coherent collection of **apps** (`apps/`) — the registry in
`apps/mod.rs` is the single list, and the taskbar, keyboard shortcuts, `--app`
lookup, Apps menu and Hyperspace portal cards are all generated from it.

### The app suite

| key | app (`--app`) | title | what it is |
| --- | --- | --- | --- |
| 1 | `donut` | Donut PC | the certified class machine on the torus: lap, evolve, NCA texture, gauge, slice, atlas modes (`E`, `N`, `G`, ...) |
| 2 | `nca` | Neural Patterns | the f32 MultiNCA on the GPU: presets, seeds, palettes, bare grid filter, raw readback |
| 3 | `standard` | Standard Model | one generation's exact ledger beside three live gauge link fields (U(1)_Y 256², SU(2)_L 32², SU(3)_c 32²) |
| 4 | `music` | Music Bench | a written melody ending in a 12-bit seed; rule 110 grows the cool half, the circle of fifths and the exact `Z[ζ₁₂]` DFT readout track every column, and the roll plays itself |
| 5 | `fields` | Fields | the electromagnetic family as one app: TMz 128² in 2D and the Yee cube 32³ in 3D (`V` switches views) |
| 6 | `graph` | Node Graph | the node graph editor: document (`#[maph]` statements), inspector, wire editing |
| 7 | `pieces` | Pieces | the render host as one app: `abc.flow` as 3D arrows and `gyroid.volume` as a raymarched shader (`V` switches views) |
| 8 | `hyperspace` | Hyperspace | the synthwave grid world: a live sunset/neon-grid `Material2d` with four real portal cards — the default app |

Hyperspace is the default and opens at boot: the desktop lands in the grid
world, and its four portal cards open **Music Bench**, **Donut PC**, **Neural
Patterns** and **Standard Model** as real windows. Every app is also on the
taskbar (`1`–`8`, or `Tab` to cycle) and in the **Apps** menu. Each app has one
window whose size comes from the registry (big enough for its layout, with the
bottom clear of the floating taskbar); `E`/`S`/`W`/`N`/corners resize, the
title bar drags, and the three boxes close, collapse and zoom.

`--app <name>` (or the older `--scene <name>`) picks the starting app. The
split names from before the suite was curated still resolve: `em`/`em3` →
`fields`, `glyphs`/`play` → `pieces`, with the old name (or `--fields 3d` /
`--piece volume`) selecting the view. The old demo-only scenes (`classic`,
`skin`) are gone: the Figma export was the toolkit's design source, not an app,
and the toolkit and skin are now infrastructure the real desktop and apps use.

Every app is a `Plugin` in `src/shell/apps/`: its systems gate on
`in_state(AppId::…)` and build entities in `OnEnter(AppId::…)`. An app with
several views uses a Bevy `SubStates` enum (`fields::FieldsView`,
`pieces::PieceView`): `V` flips it, `OnExit(view)` clears the stage, the old
pump pauses, and `OnEnter(view)` builds the new view. `apps::clear_stage`
despawns every root entity that is not app furniture; `Chrome` (the desktop)
and `Persistent` (things that existed before the first app) are spared, so an
app switch or view switch always starts from an empty stage. Adding an app is
one `AppInfo` entry in `APPS`, an `AppId` variant, a module exporting a
plugin, and one `add_plugins` line in `apps::AppsPlugin`.

### The desktop (`src/shell/desktop/`)

- **Menu bar (`menu.rs`)**: the System 9 strip — the `maph` wordmark, an
  **Apps** menu listing the whole registry (title + key), a **Windows** menu
  listing the open windows (the front one marked `front`) and **Close Front
  Window**, and the pink **Hyperspace** portal chip. The dropdowns are real
  widget-kit rows (`bevy::ui_widgets::Button`: pointer cursor, press/hover
  heat, focus ring, `Activate` on click or Enter/Space); a full-desktop
  backdrop sits above the windows so a click elsewhere closes the menu,
  `Escape` closes it, and any queued window-manager action dismisses it.
  `--open-menu apps|windows` opens a menu at boot for screenshots/debugging.
- **Taskbar (`taskbar.rs`)**: one classic-Mac tab per app, bottom right, in
  registry order, wearing the skin sheet's `tab`; the active app's tab is
  white. Clicking a tab or pressing `1..8` opens or focuses that app's window;
  `Tab` cycles the suite.
- **Desktop**: a 1292×820 lavender surface. One *screen* camera renders the
  chrome UI (menu bar, window frames with pinstriped title bars and the three
  boxes, the taskbar) cleared to `kit::DESKTOP`; its target is the OS window
  (or the headless offscreen image).
- **Windowing (`wm.rs`)**: `Windows` (Reflect) holds open windows
  (`Win { app, x, y, width, height, collapsed, zoomed, saved, z }`), the
  focused app (`active`), and the apps that have rendered already (`warm`).
  `WmActs { queue: Vec<WmAct> }` (Reflect) is the action layer: title-bar drag
  (`PointerDragStart/Drag/End`), the close / collapse / zoom boxes
  (`PointerClick`), the taskbar tabs, the digit keys, the Apps/Windows menus,
  the Hyperspace portals and BRP all push
  `WmAct::Open(AppId) | Focus(AppId) | Close(AppId) | ToggleCollapse(AppId) |
  ToggleZoom(AppId) | Move(AppId, x, y) | Resize(AppId, w, h)`. `wm_apply` is
  the only place window state moves; focusing a window forwards its app to
  `NextState<AppId>` only when it is not already active
  (`set_if_different`), so the press-to-focus path that runs on every click in
  a window body never re-enters a focused app and despawns its UI mid-click
  (the regression test `focusing_the_active_window_does_not_reenter_the_app`
  covers this).
- **Sub-viewport**: each app owns a `DESKTOP × DESKTOP` view image
  (`ViewImages`, scale = window scale factor, 1 in headless). The active app's
  camera targets its view image with `Camera.viewport` = the active window's
  content rect, so the app's world and its UI render only inside the window;
  app root UI nodes carry `UiTargetCamera(app camera)`, chrome roots target
  the screen camera. Bevy UI sizes a camera's UI root to its viewport, so the
  app's layout is window-local. Each window body is a clipped box showing the
  cropped view image: inactive windows just show their last frame (frozen), an
  app never focused yet shows a title placeholder.
- **Resize handles**: each window carries six invisible pickable `Edge`
  handles over its frame — N (top 2 px, above the title bar so the boxes stay
  clickable), S (bottom 5 px), E/W (5 px sides), and 10×10 SW/SE corners —
  each with a resize `EntityCursor`. Dragging one records `EdgeDrag` from the
  window rect at `PointerDragStart`; `drag_edge` computes the new rect with
  `resized_rect` (min 220×(TITLE_H+32), clamped to the desktop) and pushes
  `WmAct::Move` (for W/N, which shift the origin) + `WmAct::Resize` into
  `WmActs`. The taskbar floats above windows (`GlobalZIndex 100`); the default
  window rects end at y ≤ 794, above the taskbar's top (≈795.2), so their
  S/SE handles stay reachable. The scene picking mirror skips the outer 5 px
  of the content area (the resize-handle thickness) so an edge press is not
  also an app-UI press.
- **Picking**: Bevy UI's picking backend only serves pointers whose render
  target equals the camera's target — and an app camera targets an image.
  `wm_pointer_stage` / `wm_pointer_emit` mirror the mouse's `PointerInput`
  messages onto a fixed custom `PointerId::Custom(Uuid)` whose `Location`
  target is the active app's view image (same logical positions; the image
  scale matches the window scale), so hover, click, drag, scroll and keyboard
  focus reach the active app's UI exactly as when it owned the window. The
  real mouse pointer keeps driving the window chrome. One physical click is
  thus both a chrome press (focus) and an app press: with the focus no-op
  above, picking inside the focused app sees a stable entity from press to
  release and fires `PointerClick` normally.
- **Why not stacked cameras on one target**: Bevy 0.20 shares a main texture
  among cameras with the same `(target, usage, format, msaa)` and each
  camera's clear wipes the shared texture, while HDR cameras (donut, nca,
  pieces, fields) get a separate format stack whose blits collide with LDR
  chrome cameras — the image-target design keeps one screen camera and gives
  every app its own target, which also makes frozen frames free.
- **Headless probes (`--edge-probe`, `--portal-probe`, `--menu-probe`)** drive
  the real synthetic-`PointerInput` → picking → observers → `WmActs` path, so
  the desktop chrome, the mirrored app pointer, portals and the kit's menu
  buttons are all verified without a window.

### The apps (`src/shell/apps/`)

#### Hyperspace and its portals (`hyperspace/`, `8 hyperspace` — the default)

The synthwave grid world is a fullscreen `Material2d` quad
(`assets/hyperspace.wesl`): a striped sunset over a neon perspective grid that
scrolls toward the viewer, with stars and a faint scanline. The material is
static — time comes from Bevy's `globals.time`, so the world needs no
per-frame system. It is an app like every other: its camera renders into its
view image, its window (972×700 at `(160, 48)`) is movable, resizable,
collapsible and zoomable through the same chrome, and its frozen frame stays
behind other windows when another app is focused.

The world's interface is real Bevy UI: a `HyperspaceRoot` node carries a title
plate, a legend and a dock of four portal cards generated from the app
registry — `MUSIC BENCH`, `DONUT PC`, `NEURAL PATTERNS`, `STANDARD MODEL` —
each a `PortalCard` with hover styling. Every card carries
`Portal { target: AppId }` and `.observe(click_portal)`, so clicking it pushes
`WmAct::Open(target)` into the window manager and opens or focuses that app's
actual window. The desktop menu bar carries the same component on the pink
`Hyperspace` chip, so the grid world is one click from every app. The other
apps are on the taskbar and in the Apps menu. `--portal-probe` exercises the
menu chip → Hyperspace window and the in-world Music card → Music window.

![the hyperspace desktop](../../docs/shell-hyperspace.png)

![the real Apps menu over the desktop](../../docs/shell-apps.png)

#### Donut PC (`donut/`, `1 donut`)

The certified `(2,4,2,4)` class machine live on the 3D torus, exact end to
end: the CPU machine walks the 34 certified masks with integer XORs, the GPU
applies the same delta to the 16×16 state, and every frame the readback is
compared with the CPU machine bit for bit (`VERIFY mask 256/256 OK`). Modes:
census **lap** (`space`/`←`/`→`/`R`), **evolve** (`E`), **NCA** texture (`N`),
**gauge** (`G`), **slice**, **atlas** (`A`), party theme (`T`); flags
`--evolve`, `--nca [preset]`, `--gauge`, `--slice`, `--atlas`.
Its default window is the full 1204×744 so the readout card, the key strip and
the workstation panel all fit.

![Donut PC in its window](../../docs/shell-donut.png)

#### Neural Patterns (`nca.rs`, `2 nca`)

The full-precision f32 MultiNCA on the GPU via a Bevy compute pass: presets
(worms, fabric, ...), seeds (`--seed blanket|gauge`), palettes (gray, ember,
ice, orchid, spectrum; `P` cycles), bare grid (`B`, `F1`–`F4` channels),
under-the-hood pipeline panel (`--under-the-hood`), raw readback (`H`), and
`--channel N` for the bare filter. Keys: `space`, `R`, `S`, `H`, `B`, `P`,
`←`/`→`, `F1`–`F4`.

#### Standard Model (`standard.rs`, `3 standard`)

One generation's exact ledger — the five Weyl fields and the Higgs, the four
anomaly columns (totals computed, not written) and the gauge sector — beside
three link fields stepped live: U(1)_Y on the 256² blanket torus, SU(2)_L in
the 24 Hurwitz units on a 32² torus, SU(3)_c in the 27 monomials on the
triangular 32² torus. Keys: `space` run/pause, `S` one sweep, `R` re-seed.

#### Music Bench (`music/`, `4 music`)

`cargo run -- --app music`, or click the `MUSIC BENCH` portal card in
Hyperspace (or the `4 music` taskbar tab). A 12-step "Ode to Joy" phrase in the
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

The bench is a normal app window (1052×768 at `(100, 26)`); the three canvases
were resized (`WHEEL_H 220`, `ROLL_H 250`, `SPEC_H 118`) so the whole bench
fits inside the content area above the taskbar. Clicking the roll is a
`PointerClick` observer on the `RollCanvas` image node that reads the picking
backend's normalized `HitData.position`: the same mirrored-pointer path every
other in-window control uses, so it works identically in the windowed desktop,
on a standalone `--app music` run, and over the MCP.

Keys: `space` play/pause, `N` step, `R` rewind, `C` cycles rule 110/90, `M`
sheet only/sheet+CA, `[`/`]` tempo, `←`/`→` scrub; click a written cell to
toggle a note (the seed column is the last written column and the CA's initial
condition, so editing it rewrites the automaton). `rodio` is native-only
(`playback`, no decoders); the browser app runs silent and the status line says
so. Flags: `--music-step N`, `--music-paused`, `--music-silent`,
`--music-rule 90`, `--music-bpm N`, `--music-profile`; a `--screenshot` run is
silent and paused and settles on the requested column.

Measurements with `--music-profile`: per-column paints are 2.6–7.8 ms (wheel
0.6–3.2 ms as the chord fills up, roll 0.5–1.5 ms, spectrum 0.3–0.6 ms), and
steady state is 60–75 fps (the first ~2 s after the window appears can sit near
50 fps while the GPU pipelines warm; the profile logs the rolling rate).

![Music Bench as an app window](../../docs/shell-music.png)

#### Fields (`fields/`, `5 fields`)

The electromagnetic family collapsed into one app with two views, driven by
one compute pump per view (`pump.rs`, included once per view so their GPU
resources are distinct):

- **2D** — TMz on 128² cells, Rgba16Float plot, a 640 px sprite; two dispatches
  a step (H from the old E, then E from the new H); flags `--app fields`
  (`--scene em`).
- **3D** — the Yee cube on 32³ cells, the seed taken byte-for-byte from the CPU
  `Field` oracle, six components and the raymarch in a third dispatch; a 600 px
  sprite; flags `--app fields --fields 3d` (`--scene em3`).

`V` switches views; `space` pauses; `R` restarts. Switching is a `SubStates`
transition: the old view is cleared and its pump paused, the new view's
`OnEnter` builds its camera, sprite, panel and readout. The panel names the
dimension (`maph / fields · 2d compute` / `· 3d compute`) and shows the
Courant number and the key map.

![Fields: the Yee cube view](../../docs/shell-fields.png)

#### Node Graph (`graph/`, `6 graph`)

The node graph editor over `maph::nodegraph::Graph`: the document (`#[maph]`
statements), canvas with node cards, ports and Bézier wires, inspector, pan
and zoom (`scroll`), drag a card, drag from an output to a later node's input,
`F` frame, `E` export, `Esc` deselect. The graph model refuses cycles; a
refused wire is explained on the status line.

#### Pieces (`pieces/`, `7 pieces`)

The render host collapsed into one app with two views, sharing the keyboard
orbit (`W/A/S/D`, `Q`/`E`, `Shift`, `R`):

- **`abc.flow`** — the ABC vector field sampled on a 6³ grid and drawn as 3D
  arrows (`maph::pipeline::glyph`); direction is `v`, length and colour are
  speed.
- **`gyroid.volume`** — a trigonometric gyroid raymarched at 160 steps in
  `assets/play.wesl`: the shell `exp(-12 G²)` faded by a Gaussian envelope,
  hue by azimuth, brightness by density.

`V` switches pieces; `--app pieces --piece volume` (or `--scene play`) starts
on the gyroid; `--scene glyphs` starts on the flow.

![Pieces: gyroid.volume](../../docs/shell-pieces.png)

### UI toolkit, palette and skin (`src/shell/ui/`)

The interface is real Bevy UI throughout. `ui/` holds the shared visual
infrastructure:

- **The widget kit (`kit.rs`)** — the *Back to Classic Figma* community kit
  rebuilt as general-purpose Bevy UI components on `bevy_ui_widgets`,
  `bevy_input_focus` and picking. Tokens: ink `#1A1A1A`, face `#CCCCCC`, paper
  `#DDDDDD`, light `#EEEEEE`, shade `#808080`, desktop `#CCCCFF`, navy
  wordmark, 19 px title bar, 13 px control box, 11 px body. Components:
  `window`, `title_bar`, `tabs` (a headless `TabList`), `panel`, `button`,
  `field`, `text_input`, `row`, `text`, `title_text`, plus the `Kit` resource
  (mono/bold faces) and the painting systems `paint_rows`, `paint_tabs`,
  `focus_ring`. Buttons and rows are real `bevy::ui_widgets::Button`s (press
  heat, pointer cursor, `Activate` on click/Enter/Space, Tab focus ring);
  `text_input` is `EditableText` + `TextInput` with caret, selection,
  clipboard and IME. Everything derives `Reflect`. The desktop's tokens and
  the Apps/Windows menu rows come from the kit; the rest of the widget set is
  kept for apps to draw from.
- **The palette (`palette.rs`)** — the workbench's dark card paint: indigo
  card (`CARD`/`EDGE`), hot-pink titles (`TITLE`), dim/ink text, the void →
  violet → magenta → gold → white heat ramp, RGBA image builders, `label`,
  `card_bg`, `img`, and the app accents (`GOLD`, `NEON`, `HOT`, `LILAC`,
  `TEAL`, `SKY`, `ORCHID`) that colour portal cards and the registry.
- **The SDF skin (`skin/`)** — SVG as the source of truth for the stretchy
  silhouettes. At startup `usvg` parses `assets/skin/shell.svg`; every
  `<path id="…">` is flattened, moved into sheet space, and rasterised as the
  exact signed distance per texel (unsigned distance to the nearest segment;
  sign from the winding/even-odd crossings) into an `R8Unorm` atlas
  (`0.5 + 0.5·d/SPREAD`). Any `Node` carrying `SkinNode` gets a `SkinMaterial`
  (`MaterialNode`): the fragment shader anti-aliases the distance, composes
  fill (with a sheen), a rim band with a slow wave, and an outside halo. Heat:
  picking `Hovered` → 1.0, widget `Pressed` → 1.7. The sheet's `tab`, `row`
  and `button` shapes dress the taskbar and the kit's rows/buttons;
  `skin::node_rect` computes the layout rect a node needs for a visible size.

The Figma export the kit was drawn from is **not** part of the shell: there is
no reference-view app, no `UiVelloSvg` scene, and `bevy_vello` is no longer a
dependency. The kit and the SDF sheet are the interface infrastructure; the
SVG export was only the design source while the kit was being built.

### Flags

App-level (read by `main.rs` / `shot.rs`):

- `--app <name>` (alias `--scene <name>`) — start app: `donut`, `nca`,
  `standard`, `music`, `fields`, `graph`, `pieces`, `hyperspace` (default), or
  the old names `em`, `em3`, `glyphs`, `play`.
- `--fields 2d|3d` — start Fields on the plane or the cube (the `em3` alias
  implies `3d`); `--piece glyphs|volume` — start Pieces on the flow or the
  gyroid (the `play` alias implies `volume`).
- `--screenshot <path>` — settle for the app's registry `settle` count
  (donut 150, nca 120, standard 90, music 20, fields 120, graph 30, pieces 30,
  hyperspace 60), save the offscreen frame to `<path>`, and exit. One shared
  system; apps do not install their own screenshot plumbing.
- `--frames <n>` — override the settle count (used by fields, and for quick
  shots of any app).
- `--quit-after <frames>` — exit after n frames.
- `--auto-switch <frame>:<app>` — open an app at a frame (switch tests with no
  keyboard).
- `--headless` — no window: the app runs on `ScheduleRunnerPlugin` (60 Hz,
  `WinitPlugin` off), the screen (chrome) camera renders into an offscreen
  `1292×820` `Rgba8UnormSrgb` target (`headless.rs`), and `--screenshot` /
  BRP `Snap` capture that image with `Screenshot::image`. The BRP loop then
  needs no window, no focus, and never yields black frames.
- `--open-menu apps|windows` — open a menu at boot (screenshots/debugging).
- `--edge-probe` (with `--headless`) — synthesises mouse `PointerInput`
  messages through the real picking pipeline to drag the default app window's
  title bar and every resize handle (E, S, SE, W, N, SW), checks `Windows`
  after each drag against `resized_rect`/`moved_rect`, prints
  `edge-probe … OK/FAIL` lines and `EDGE_OK` / `EDGE_FAIL`, and exits with the
  verdict.
- `--portal-probe` (with `--headless`) — clicks the menu bar's `Hyperspace`
  portal through the real picking path, checks its window opened and is
  active, then clicks the `MUSIC BENCH` portal card *inside* the Hyperspace
  sub-viewport and checks the Music window opened; prints `PORTAL_OK` /
  `PORTAL_FAIL` and exits with the verdict. Portal positions are read from
  the live `UiGlobalTransform`s, not hard-coded.
- `--menu-probe` (with `--headless`) — opens the Apps menu, activates the
  `Fields` row (a kit `Button`), checks its window opened, opens the Windows
  menu and activates `Close Front Window`, checks it closed; prints `MENU_OK`
  / `MENU_FAIL`.

App-level flags (read by the app's plugin): `--evolve`, `--nca [preset]`,
`--gauge`, `--slice`, `--atlas` (donut); `--preset <name>`,
`--seed <name>`, `--palette N`, `--bare`, `--channel N`, `--under-the-hood`
(nca); `--music-step N`, `--music-paused`, `--music-silent`, `--music-rule
90`, `--music-bpm N`, `--music-profile` (music).

### Live bridge

`bevy::remote` is on natively, so the bevy-mcp bridge drives the desktop at
`127.0.0.1:15702` — entities, components and resources, no restarts. (No web
transport; the browser build has no BRP.) A `maph_shell::shot::Snap { path }`
entity spawned over BRP captures the frame to `path` without exiting (in any
app) — see `shot::bridge`.

Run the loop headless (`maph-shell --headless`) so no window is created and no
focus is stolen; `Snap` then captures the offscreen target at 1292×820. In a
windowed run a Snap only works while the window is frontmost — an occluded
window captures pure black.

The window manager's reflected types live under `maph_shell::desktop::wm`:

- `world_insert_resources` with `resource=maph_shell::desktop::wm::WmActs`
  and `value={"queue": [...]}` drives windows: `{"Open":"Donut"}`,
  `{"Focus":"Hyperspace"}`, `{"Close":"Fields"}`, `{"ToggleCollapse":"Music"}`,
  `{"ToggleZoom":"Hyperspace"}`, `{"Move":["Hyperspace",420.0,180.0]}`,
  `{"Resize":["Donut",900.0,560.0]}` — tuple variants are JSON arrays.
- `world.get_resources` on `maph_shell::desktop::wm::Windows` reads
  `active`, `warm` and `open` (each `Win` carries `app`, `x`, `y`, `width`,
  `height`, `collapsed`, `zoomed`, `saved`, `z`).
- `world.query` with `maph_shell::desktop::wm::Portal` finds the five real
  portals — the menu-bar `Hyperspace` chip plus the four Hyperspace cards —
  each with its `target` app.
- The live app state is reflected: `State<maph_shell::apps::AppId>`, and the
  view states `State<maph_shell::apps::fields::FieldsView>` and
  `State<maph_shell::apps::pieces::PieceView>`, as
  `bevy_state::state::resources::State<…>`.
- App-owned reflected state: `maph_shell::apps::hyperspace::HyperspaceRoot`,
  `PortalCard`; `maph_shell::apps::music::RollCanvas`. (`maph_shell::shot::Snap`
  is unchanged.)
- Screenshots: `world.spawn_entity` with
  `{"maph_shell::shot::Snap":{"path":"/tmp/shot.png"}}`.

### Layout of `src/shell/`

```
main.rs           one App::new: assets, theme, BRP, dev flags; adds Ui + Apps + Desktop
apps/mod.rs       AppId, AppInfo/APPS registry, ActiveApp, Chrome/Persistent,
                  clear_stage, AppsPlugin, registry tests
apps/hyperspace/  mod.rs: the synthwave grid world and its registry-driven portal cards
apps/donut/       mod.rs (Donut PC app), machine.rs (class machine), gauge.rs, party.rs,
                  feathers.rs, atlas.rs (every torus on one screen)
apps/nca.rs       Neural Patterns: the f32 MultiNCA compute app
apps/standard.rs  Standard Model: exact ledger + live gauge link fields
apps/music/       mod.rs (Music Bench app), score.rs (sheet, rule 110/90, exact Z[ζ₁₂]
                  analysis), draw.rs (software canvas), audio.rs (rodio synth, silent fallback)
apps/fields/      mod.rs (Fields app + FieldsView), plane.rs (2D TMz), cube.rs (3D Yee),
                  pump.rs (the shared compute pump, included once per view)
apps/graph/       mod.rs (Node Graph app), editor.rs + editor/{doc,inspector,interact,view}.rs
apps/pieces/      mod.rs (Pieces app + PieceView), glyphs.rs (abc.flow), volume.rs
                  (gyroid.volume), orbit.rs (shared keyboard orbit)
desktop/mod.rs    DesktopPlugin: wm + menu + taskbar
desktop/wm.rs     Windows/WmActs, win chrome, sub-viewport compositor, pointer mirroring,
                  edge/portal probes, focus regression test
desktop/menu.rs   the menu bar: real Apps/Windows menus, hyperspace chip, menu probe
desktop/taskbar.rs the app tabs and 1..8/Tab keyboard switcher
ui/mod.rs         UiPlugin: kit + skin
ui/kit.rs         the Back to Classic widget kit: tokens + window/tabs/button/row/field/…
ui/palette.rs     the dark card palette, heat ramp, image builders, app accents
ui/skin/          mod.rs (atlas resource, attach/animate, node_rect), sdf.rs (usvg → SDF),
                  material.rs (SkinMaterial, SkinNode), assets/skin/skin.wgsl
headless.rs       --headless: ScheduleRunner loop, offscreen 1292×820 screen target
shot.rs           --screenshot, flag(), and the BRP `Snap` live-shot bridge
```

Assets: `assets/skin/shell.svg` (the SDF skin sheet), `assets/hyperspace.wesl`
(the grid world), `assets/music.wesl` (the bench backdrop), `assets/play.wesl`
(the gyroid shader).

## Helper binaries

- `nca-verify` — CPU verification of the NCA kernels against the GPU readback.
- `maph-play` — the CPU renderer and shader tool: `list`, `render`, `check`,
  `em3`, `shader`, `probe`, and `bevy-shader <piece>` which writes
  `assets/play.wesl` for the Pieces app.
- `pack-web` — packs a trunk `dist/` into one self-contained HTML file.

## The web lane

One page, the whole shell: `index.html` loads `maph-shell` and `Trunk.toml` is
the only trunk config. The taskbar and keys work in the browser; the page
starts on the default app (`hyperspace`) because the web has no `--app`, and
the music bench runs silent there (`rodio` is native-only).

```
trunk serve                                     # dev
trunk build --release --cargo-profile web       # dist/ (profile.web)
cargo run -p maph-view --bin pack-web -- dist out/shell.html   # one file
```

## Examples

`examples/` are standalone PNG renderers (each `fn main` writes an image into
`out/`), one per idea: `cargo run -p maph-view --example de_bruijn`.
