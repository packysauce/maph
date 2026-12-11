# maph-play

The fast loop: one [`Work`](../crates/maph/src/pipeline/work.rs) or `Volume` per idea, rendered on the CPU to a
PNG, and the same idea emitted as a WGSL fragment for Bevy. A `Volume` raymarches a 3D field; a `Work` samples a
rectangle.

The proof crate stays upstairs. This crate never runs `maph verify`; it renders.

## Use

```sh
cargo run -- list                 # the pieces and their plots
cargo run -- check                # naga-validate every emitted fragment
cargo run -- render               # every piece into ./out
cargo run -- render zeta.domain --size 1600
cargo run -- render phase --out strips
cargo run -- render gyroid.volume --size 512   # volume; capped at 512 on the CPU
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
