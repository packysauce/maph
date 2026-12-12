# maph-play

The fast loop: one [`Work`](../crates/maph/src/pipeline/work.rs), `Volume`, or `VectorField` per idea, sampled
on the CPU and rendered by the host that fits it. A `Work` samples a rectangle; a `Volume` raymarches a scalar
field; a `VectorField` samples a `V3 -> V3` field into glyphs, and the glyph host draws those as 3D arrows.

The proof crate stays upstairs. This crate never runs `maph verify`; it renders.

## Use

**Run these from `play/`.** This crate declares its own `[workspace]`, so it is not a member of the repository's
workspace and `--features bevy` from the root is read against `maph` and its siblings, which have no such feature
(`none of the selected packages contains this feature: bevy`). From the root, pass the manifest:
`cargo run --manifest-path play/Cargo.toml --features bevy --bin bevy-graph`. Output paths (`out/`, `--screenshot`)
are relative to the directory you run in, so run from `play/` to keep them in its gitignored `out/`.

```sh
cargo run -- list                 # the pieces and their plots
cargo run -- check                # naga-validate every emitted fragment
cargo run -- render               # every piece into ./out
cargo run -- render zeta.domain --size 1600
cargo run -- render phase --out strips
cargo run -- render gyroid.volume --size 512   # volume; capped at 512 on the CPU
cargo run -- em --steps 512 --cells 512        # Maxwell's equations, one graph step per iteration
```

Each render calls `Work::cpu` or `Volume::cpu`, which use the same `Field` row as the shader. The PNG and the
fragment cannot disagree about the mathematics; only the float rounding differs.

## Bevy

The host is `src/bevy_main.rs`: one `Camera2d`, one fullscreen `Material2d`, a Feathers overlay, and a clock.
The shader is `assets/play.wesl`, generated from the same `Work` the PNG came from.

Controls: **W/S** pitch, **A/D** yaw, **Q/E** zoom out/in, **Shift** faster, **R** reset. The title card
explains the current piece; the controls card shows the live orbit values.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked          # or the prebuilt release

cargo run -- bevy-shader gyroid.volume # writes assets/play.wesl; any piece works
trunk serve --features bevy --port 8917
# open http://127.0.0.1:8917/

cargo run --features bevy --bin bevy-play   # the same thing natively
```

Release, with the profile the wasm skill recommends:

```sh
trunk build --release --features bevy
# debug: 245 MB wasm -> release: 23 MB with the Feathers overlay (Trunk runs wasm-opt)
trunk serve --release --features bevy --port 8918
```

`Work::bevy_fragment()` and `Volume::bevy_fragment()` are the WESL emitters: they import `VertexOutput`, use
`@group(constants::MATERIAL_BIND_GROUP) @binding(0)`, take `mesh.uv`, and read `params = (time, yaw, pitch, zoom)`.
`Work::fragment()` and `Volume::fragment()` remain the standalone WGSL modules with a `resolution`/`time` uniform;
the volume camera adds its own orbit and the keyboard offsets. The overlay uses Bevy's `ui` feature and
`bevy_feathers` (`FeathersPlugins`, the dark theme, and the pane/header tokens).

Two things this build found the hard way:

- **`AssetPlugin { meta_check: AssetMetaCheck::Never }`** is required on the web. Otherwise Bevy fetches
  `play.wesl.meta`, gets the server's HTML fallback, and refuses the asset.
- **`Tonemapping::Linear`** on the camera (or slower drift) keeps the palette close to the CPU preview. The
  default tone curve shifts it; `params.x` is seconds and the hue drifts `0.02` per second, so a still at
  `t = 0` is the frame that matches the PNG.


## Pieces

| name | field | plot | what it is |
|---|---|---|---|
| `zeta.domain` | `zeta` | complex | the domain colouring over `[-2, 4] × [-8, 8]` |
| `zeta.strip` | `zeta` | complex | the critical strip, `[-1, 3] × [-20, 20]` |
| `zeta.phase` | `phase` | cyclic | `arg ζ`, the branch cut as a seam |
| `zeta.energy` | `energy_density` | scalar | `|ζ′/ζ|²`, clamped |
| `gamma` | `gamma` | complex | the Lanczos gamma with reflection |
| `log_derivative` | `log_derivative` | complex | `ζ′/ζ` |
| `newton_flow` | `newton_flow` | complex | the direction a particle falls |
| `log_potential` | `log_potential` | complex | `log ζ`, the principal branch |
| `gyroid.volume` | `gyroid` | volume | a raymarched gyroid level set, shelled and faded |

## Glyphs

A vector field is the same registry row with a different output shape. `VectorField` samples it on a grid and
returns `Glyph { at, vector, magnitude }`; the Bevy glyph host draws those as mesh arrows. No shader is involved:
the renderer consumes data, not a fragment.

```sh
cargo run --features glyphs --bin bevy-glyphs
```

`glyphs` is `bevy` plus `bevy/3d_bevy_render`; the volume web build stays 2D. The demo is `abc.flow`:
`v = (sin z + cos y, sin x + cos z, sin y + cos x)`, sampled at 6³ cell centres. Length and colour are speed.

## The node graph editor

`src/bevy_graph_main.rs` and `src/graph/` edit a [`maph::nodegraph::Graph`] — the same type the Blender extension
deserialises — so the canvas and the node tree Blender builds read one model.

```sh
cargo run --features bevy --bin bevy-graph
cargo run --features bevy --bin bevy-graph -- --screenshot out/graph.png   # one frame, then exit
```

Drag a card to move it, drag from an output dot onto an input to wire it, scroll to zoom, **F** frame, **E** export,
**Esc** deselect. The inspector appends kinds, describes the selection, and carries the export button. The palette is generated from
`maph::nodegraph::kinds()` — the rows `#[maph(node(..))]` emits — so a kind the crate declares lands as a button with
no edit here, captioned by the same protocol name the card header prints.

The rule is the crate's, not the canvas's: `Graph::feed` refuses a link whose source is not **strictly before** its
target, so a cycle is unwritable rather than merely refused. A refused drop writes the reason into the status line
and leaves the graph untouched.

Two things the editor has to know that the graph does not carry:

- **positions** — layout is editor state, kept beside the graph because the graph's indices are evaluation order;
- **kinds** — a graph stores the kind's **protocol name** (`add`, `multiply`), not a Blender idname; the idnames live
  on marker types (`impl ToBlenderNode for Add`) and `Graph::spelled(maph::nodegraph::blender::idname)` applies them
  when the file is written for `maph-py`. `Add` and `Multiply` are both `ShaderNodeMath` in Blender, which is exactly
  why the idname cannot be the identity.
- **sockets** — the protocol's socket names are the definition's parameter names (`a`, `b`, `value`), so a kind is
  `#[maph(node)] pub fn add(a: f32, b: f32) -> f32 { a + b }` and nothing is repeated. Blender's own socket names are
  its business: `maph-py` wires inputs by position, which is the order both sides already share.

### The claim behind it

`src/graph/doc.rs` states the editor's rule with `#[maph]`:

- `const _: () = a_canvas_link_is_writable_only_backwards();` runs while the crate compiles, so a demo table with a
  forward link fails the **build** (`E0080` with the sentence's own message), and `cargo test --bin bevy-graph` runs
  the same body under the statement's name;
- the demo's edges are one `const DEMO_LINKS` read by the builder *and* the statement, so the claim cannot describe a
  graph nobody draws; the two refusals in the body are the check saying it can fail;
- `registry` is a feature **of this crate**: the macro writes its rows behind `#[cfg(feature = "registry")]`, and that
  cfg is read where the claim is written. With it on — the default — `the_editors_statement_registered_itself` finds
  the `SentenceSpec` and the function-graph node the attribute generated.

### Blender

**E** (or `export blender json`) writes `out/graph.json`. In Blender's console, with the `maph` extension installed:

```python
import maph, pathlib
maph.build(pathlib.Path("out/graph.json").read_text())
```

which builds a `GeometryNodeTree`: one node per row, `Source::Back` becomes `links.new`, and `Source::Fixed` is written
into the socket's `default_value`. The writer is `maph-py`, already shipped with the extension — the editor only
produces the document it reads.

## An electromagnetic field, one graph step at a time

`cargo run -- em --steps 512 --cells 512` runs Maxwell's equations in one dimension **through the node graph**:
every iteration evaluates `Graph` rows, and what it draws is a wave.

The graph is one *step*, never the loop. A `Graph` points backwards only, and
`TheNumberingExistsExactlyWhenThereIsNoCycle` is the claim that a picture exists exactly when there is no cycle, so
the repetition is the host's — the same split a shader has between its expression and its frame counter.

| pass | arithmetic |
| --- | --- |
| B | `B[i] + (E[i+1] - E[i])` |
| E | `E[i] + (B'[i] - B'[i-1])`, with the **new** `B` |

Both passes are the same three nodes — `multiply` by −1, `add`, `add` — and only the registers the host binds differ.
The `E` pass reading the new `B` is what makes it a leapfrog; the simultaneous version of the same two differences is
unconditionally unstable, which the first draft was, and `the_field_stays_bounded` is what caught it.

At Courant number 1 the scheme is exact: `a_pulse_moves_one_cell_per_step`. The picture is the space-time diagram —
cell across, step down — so the fronts are 45° lines and the periodic boundary closes them into a lattice. `out/`
gets `em_e.png`, `em_b.png`, and `em_step.json`: the same graph spelled for Blender, which the canvas opens.
