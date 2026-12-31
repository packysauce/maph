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
`dep:bevy` plus `bevy/3d_bevy_render`). Nothing needs a `--features` flag.

- `cargo donut` (`.cargo/config.toml` alias) adds the `fast` feature: Bevy as a
  dynamic library so rebuilds relink instead of relinking the engine.
- `cargo check -p maph-view --no-default-features` builds the crate without Bevy.

### Scenes

Scenes are a Bevy state (`shell::scene::Scene`). Digit keys `1..8` or `Tab`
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

Every scene is a `Plugin` in `src/shell/<scene>.rs`: its systems gate on
`in_state(Scene::…)` and it builds entities in `OnEnter(Scene::…)`.
`shell::scene::clear_scene` despawns everything that is not app furniture on
`OnExit`, so a scene always enters an empty stage and there is no teardown to
write. App furniture (`Persistent`) is stamped once in the startup
`StateTransition` schedule, before the first `OnEnter`.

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
`--seed` (standard).

### Live bridge

`bevy::remote` is on natively, so the bevy-mcp bridge drives the window at
`127.0.0.1:15702` — entities, components and resources, no restarts. (No web
transport; the browser build has no BRP.)

### Layout of `src/shell/`

```
main.rs     the one App::new: window, assets, theme, BRP, scene plugins, dev flags
scene.rs    Scene state, ActiveScene, Persistent furniture, scene bar, clear_scene
shot.rs     --screenshot and the flag() helper
palette.rs  shared card palette, heat ramp, sheet/label/card/img builders
orbit.rs    the shared orbit camera used by glyphs and play
donut/      mod.rs (the app), machine (GPU readback machine), gauge (WGSL surface),
            party (theme), feathers (chrome), atlas (every torus on one screen)
graph/      the editor: mod.rs, editor.rs, editor/{doc,inspector,interact,view}.rs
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
