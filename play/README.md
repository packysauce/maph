# maph-play

The fast loop: one [`Work`](../crates/maph/src/pipeline/work.rs) per idea, rendered on the CPU to a PNG, and
the same idea emitted as a WGSL fragment for Bevy.

The proof crate stays upstairs. This crate never runs `maph verify`; it renders.

## Use

```sh
cargo run -- list                 # the pieces and their plots
cargo run -- check                # naga-validate every emitted fragment
cargo run -- render               # every piece into ./out
cargo run -- render zeta.domain --size 1600
cargo run -- render phase --out strips
```

Each render calls `Work::cpu`, which uses the same `Field` row as the shader. The PNG and the fragment cannot
disagree about the mathematics; only the float rounding differs.

## Bevy

The host is `src/bevy_main.rs`: one `Camera2d`, one fullscreen `Material2d`, and a clock. The shader is
`assets/play.wesl`, generated from the same `Work` the PNG came from.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked          # or the prebuilt release

cargo run -- bevy-shader zeta.domain  # writes assets/play.wesl
trunk serve --features bevy --port 8917
# open http://127.0.0.1:8917/

cargo run --features bevy --bin bevy-play   # the same thing natively
```

Release, with the profile the wasm skill recommends:

```sh
trunk build --release --features bevy
# debug: 245 MB wasm -> release: 38 MB -> wasm-opt: 15.7 MB (Trunk runs wasm-opt now)
trunk serve --release --features bevy --port 8918
```

`Work::bevy_fragment()` is the WESL emitter: it imports `VertexOutput`, uses
`@group(constants::MATERIAL_BIND_GROUP) @binding(0)`, takes `mesh.uv`, and reads the time from `params.x`.
`Work::fragment()` remains the standalone WGSL module with a `resolution`/`time` uniform.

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
