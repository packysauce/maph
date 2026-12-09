# Seeing ζ

The pages below and one Blender scene, all computing ζ in place. Pictures, not proofs — they can point
at where to look and show you a counterexample, and that is all.

That limit is the point, not an apology. Opacity has a cost that is easy to miss: it decides who gets to think about
the problem. The beano is a joke about "binary peano" that turned out to name a bracketing rule; the wobble is `S(T)`
given a name a reader can hold; the rotor is a sandwich of quaternions. Each of them started as a picture and is now
a file with a proof in it. So the comparisons in these pages are load-bearing, and the test is not taste: **a
metaphor has to cash out in an equation.** "The ruffles are where a particle falls" is `ds/dt = -zeta/zeta'`, and the
trajectory really does hold `arg zeta` fixed. "Falls off like lamplight" is `1/r^2`. A comparison that cannot be
cashed out is not a picture — it is a confident sentence with nothing under it, which is worse than the notation it
replaced, because it is persuasive.

- `web/domain-coloring.html` — the plane, hue = argument, `|ζ|` halving rings, the
  critical line marked. Drag to pan, wheel to zoom.
- `web/zeta-landscape.html` — `Re(s)` across, `Im(s)` away, height = `log(1+|ζ|)`.
- `web/zeta-curtain.html` — `Im(s)` upward as the height, depth = `log(1+|ζ|)`, so
  the zeros are the folds and the critical seam is the pale column.
- `web/zeta-horizon.html` — an endless plane: drag to look, WASD to walk, wheel to
  rise. Relief comes from screen-space derivatives, so the surface never leaves
  the plane it is drawn on.
- `web/zeta-emission.html` — the critical line as light. The critical line is an emitter whose
  half-width is the certified margin `δ` and whose brightness is the certified fraction
  `c`; `c` runs `0.416` (the August 2026 rank-inequality result) → `0.672` → `1.0` (the
  2026 development), and `δ` goes to zero. In the **surface** model a ray sees the line
  only where its ground hit lands within `δ`; in the **beam** model it sees only the chord
  it travels inside a tube of radius `δ`. Hover a zero to count its order as spokes.
  Cross-eye stereo is a toggle, and the Jacobian flow texture is the local rotation and
  dilation the hue alone throws away.
- `web/zeta-flow.html` — ζ baked once onto a 256² grid, then particles advected along the field the grid
  holds. The expensive evaluation happens per *cell*, not per particle per frame.
- `web/zeta-volume.html` — the domain colouring raymarched as a volume: region, threshold, step count,
  wave and exposure, with the density and the colour both read off the same generated ζ.
- `web/zeta-sphere.html` — the plane rolled up. Three readings on one camera: the argument alone, ζ on the
  Riemann sphere (∞ is the north pole, so the far field crams into a cap), and ζ on the budget disc laid on
  a hemisphere by Lambert azimuthal equal-area, with a skirt hanging off the rim. The dashed line is where
  the shader stops being ζ, and it is asked for, not typed — see *the budget is the smaller of two*.
  The skirt has its own refusal, and it is arithmetic rather than a sentence:
  [`sphere::the_skirt_is_short_by_the_levels_of_the_levels`](../crates/maph/src/geometry/sphere.rs) computes the
  room a `log t` chart gives against the room `t log t` zeros need, and the gap between them is `levels_of(levels)`
  — the bit length of the bit length, which grows, so a bigger skirt never closes it.
- `web/zeta-hologram.html` — holographic coordinates: the surface is `(θ, λ) = (arg ζ, log|ζ|)`. Height is
  the amplitude, hue is the phase, and the disc under it is the argument. Every zero is a funnel, the pole
  is one spike, and the winding of the colour round a loop is the argument principle, counted.
- `web/zeta-meridian.html` — the strip's own sheet, rolled into a sphere. Length along the ribbon is `Im s`, and
  it winds: the chart is a **spiral**, not a loxodrome — the winding is linear in `Im s` rather than in `artanh` of
  the height, so the bearing drifts from 84.5° at the equator to 4° at the pole instead of holding constant. That is
  the trade: a loxodrome holds its bearing by turning infinitely fast at the poles, exactly where the sphere is
  smallest and the bake is coarsest. What the spiral does keep is what the picture needs — both the height and the
  winding are strictly monotone in `Im s`, so it crosses every meridian it reaches and never revisits a point, and
  there is no wrap-around seam. Across it is `Re s`; the rise off the ball is `log(1+|ζ|)`, so every zero touches
  the sheet; and the paint is `Re(e^{iθ(t)} ζ)`, which on the centre line is the **Riemann–Siegel `Z(t)`** — a real
  function, so a zero is a sign change rather than a dark patch. The cyan band is `Im(e^{iθ} ζ) = 0`, which on the
  centre line is the *whole* line, so the band says where to look and the colour flip says where the zero is. The
  poles are the shader's budget, `30.0`, which is why the fourth zero at `30.42` is past the cut.
- `web/zeta-bonnet.html` — ζ as a potential rather than a graph. The volume is a shell at `h = log|ζ|`, banded by the
  level sets of `arg ζ`, so every band is a frill and the frills converge on a zero; the lights are `|ζ′/ζ|²`, which
  makes a zero a `1/r²` charge rather than a hole. Every function it runs is a lowered node — `phase`, `log_potential`,
  `log_derivative`, `energy_density`, `newton_flow` — and the last one is why a frill is a behaviour: along
  `ds/dt = -ζ/ζ′` the argument is constant and `log|ζ|` decays at unit speed, so the isophase curves *are* the
  trajectories.

### how to read the bonnet

Every page here has to answer one small question first: what *is* a complex number, and what is it doing at a point?

For these pictures the useful answer is **two numbers**: how big it is, and which way it points. ζ supplies one at
every point of the plane, so it can be drawn as a brightness (the size) and as a compass rose (the direction).
Neither is the whole value; the bonnet is the picture that keeps the two attached, with the brightness as the height
and the direction as the frills.

Three things follow, and none of them needs a formula.

- **A zero is one full turn.** Take a small walk around a zero of ζ: the brightness dips to nothing and the compass
  turns exactly once. Pick one direction and watch it: the turn crosses it once. So each zero throws one frill into
  the picture, and a finer spacing throws `2 pi / spacing` of them. That count is the argument principle, read by eye.
- **The pole is a hole, not a highlight.** At `s = 1` the value has no size at all: it runs away. The page paints
  that absence, which is why the pole shows as a gap rather than as the brightest point on screen.
- **A frill is a path, not a decoration.** Step in the direction that shrinks the brightness fastest while leaving
  the direction alone, and you travel *along* a frill. That motion is `-zeta/zeta'`, so "the ruffles are where a
  particle that falls would go" is a statement about the same curves rather than a metaphor about them.

The glow is a third reading of the same object: `|zeta'/zeta|^2` is the squared length of that field, and near a zero
it falls off like `1/r^2` — the same law as a lamp. The zeros are drawn as lights because that is what the arithmetic
is, not because a light looks better.

### the budget is the smaller of two

The term ramp and the float gamma give out at different distances, and the page that draws a rim asks the
crate for both rather than picking one:

| budget | where it comes from | value |
| --- | --- | --- |
| terms | `(SERIES_TERM_LIMIT - SERIES_TERMS) / SERIES_SLOPE`: past this the count stops growing with `\|t\|` | `50.67` |
| the gamma | `REFLECTION_REACH`: `chi` divides by `cgamma(s/2)`, which underflows in `float`, so the quotient is `0/0` | `30.0` |

Measured on the generated block by sweeping the circle `|s - 1/2| = R` in 720 directions: clean at `R = 30.0`,
8.9% `NaN` at `30.5`, 28% at `34`. So the term budget was never the binding one, and the useful rim is the
gamma's. Both constants live in [`crates/maph/src/gl/zeta.rs`](../crates/maph/src/gl/zeta.rs), so a page that
wants the edge reads it out of the generated GLSL with a regex instead of typing a number that can drift.

### the shader is generated, not typed

The ζ in `zeta-emission.html` is not a string. It is
[`crates/maph/src/gl/zeta.rs`](../crates/maph/src/gl/zeta.rs), where each function is ordinary
Rust annotated `#[glsl]`. The attribute walks the body and emits a GLSL definition, and
`GlslFn::with_dependencies` puts the definitions in call order. `maph glsl` prints the prelude;
`maph glsl --write web/zeta-emission.html` replaces the block between the markers;
`maph glsl --write <file> --check` is the currency gate. The states are the crate's own:
`gl::zeta::state(n, d)` asks `ZetaAt::series_converges`, so the shader's
`if (s.x >= SERIES_BOUNDARY)` and the type's `RN > RD` cannot drift.

The two emission laws the page makes visible:

| model | what the eye gets | the law |
| --- | --- | --- |
| surface (isotropic) | only rays whose ground hit is within `δ` | brightness ∝ `1/d` for a line, and the colour is the local hue, because `∫ dt/(t−t₀)²` diverges at your feet |
| beam (axial) | only the chord inside a tube of radius `δ` | the whole line contributes, and the hue staircase (half a turn per zero, plus the `0.02 t` drift) averages to grey |

The first is why "ray-trace to get the colour" returns the hue at your feet; the second is why
"the colour of the whole line" is featureless. A zero-width emitter is visible only from a ray that
lies in it, which is the same refusal `camera::Sight::look` makes. That is what the picture shows:
the ray the line is visible from, not a proof.

For flying rather than orbiting, there is a Blender scene with no mesh in it:

```
blender -b --factory-startup -P blender/build_sheet.py
```

There is no surface mesh. Two things carry the picture. A quad holds the domain
colouring with its height in the texture's alpha, and a bump turns that slope
into a normal, so the plane stays flat and its shading does the work. Above it,
a slab of emissive fog whose density is `exp(-k |z - h(x,y)|)` -- the field's
level set rendered as light, which is a signed distance field that was never
given a sign. Open `blender/riemann.blend`, `Shift+`` for Fly Navigation, WASD
through the zeros.

The fog attenuates through a `Falloff` node group with three knobs -- `Radius`,
`Camera Rate`, `Mix`. Radius and the `Falloff` Empty place a sphere of
attention; `Camera Rate` decays with view distance; `Mix` crossfades the two.
A third factor is the distance from the critical line, `exp(-|sigma - 1/2| / 2.5)`,
so the region of interest is the one that glows.

The ribbon reads solid because of three ratios, each learned by measuring:
density stays modest (~0.9) so it does not attenuate its own emission; the
halo is emission-only, because a scattering halo fills the box with lit fog and
flattens everything; and a backlight with volumetric shadows lets the ribbon
occlude the glow it sits in. The box hugs the data -- 36 x 26 x 15 around a 32 x
21.6 field -- because a 520-unit box integrates to soup. Emission in a Blender volume is
independent of density: density only scatters and absorbs, which is why
dropping it to zero makes a frame *brighter*.

EEVEE dithers its volumes; 128 samples gets it settled, and Cycles resolves it
properly if a still matters more than a frame rate.

`zeta_ref.py` holds the float64 ζ and the palette. Every bake is checked against
the alternating series `eta(s)/(1 - 2^(1-s))` before a texel is written: ζ's own
partial sums converge only for `Re(s) > 1`, and everything interesting lives
where they don't. The check earned its keep — it caught a Lanczos gamma that took
`log(t.x)` and `exp(-t.x)` of a complex `t`, 168× wrong by `|t| = 6`, which had
been wrong in every page above for as long as the left half-plane had been drawn.

Blender traps paid for along the way, all recorded in the scripts: the `LOGARITHM`
math node takes a base and defaults it to `0.5`, so `log(n)` is quietly
`-log2(n)`; `CompositorNodeComposite` does not exist in 5.3, so a compositor tree
ends at a Group Output; Glare's type and quality are input sockets taking display
names (`'Bloom'`, `'High'`); and an image created with `alpha=False` discards the
alpha you write into it, which is how a height field can vanish between the bake
and the shader.

`.vscode/mcp.json` points a Blender MCP server at the addon's socket on
`localhost:9876` (`uvx blender-mcp`), so an agent can drive a live Blender
session instead of rebuilding the file each time.

## 🔥 the traps that cost a session

- 🧨 **A `Mix` node inside a volume crashes Cycles 5.3.** The segfault is in
  `ccl::MixNode::is_linear_operation` called from
  `ShaderGraph::optimize_volume_output`, during `BlenderSync::sync_materials`. It
  killed a live Blender and reproduced headless. The same blend of two colours
  written with `VectorMath` `SCALE` + `ADD` is fine, so the workaround is to keep
  colour arithmetic in vector nodes when the output is a volume.
- 🎛 **`scene.cycles.device = "GPU"` is not enough.** With `--factory-startup`
  the Metal device exists but the scene still renders on CPU until the device
  list is enabled:

  ```python
  prefs = bpy.context.preferences.addons["cycles"].preferences
  prefs.compute_device_type = "METAL"
  prefs.get_devices()
  for device in prefs.devices:
      device.use = True
  ```

  Measured on the same frame: 86 s before, 17 s after. The script prints the
  device list each build so the setting cannot silently regress.
- 🖼 **A masked disc on a square plane still has corners.** Emission strength 0
  is an opaque black surface, not a hole; the sun has to mix to `Transparent`
  outside its radius or it paints a black quad across the haze.
- 🌫 **Two volumes make a rectangle.** A world volume plus a box floor at the
  same density read as a paler box; haze belongs to one of them.
- 📐 **A textured plane seen edge-on bands.** Over a 200-unit plateau the domain
  colouring becomes stripes, so the sheet is hidden for the long shot and the
  volume carries the ground.

- 🔭 **Object coordinates stretch; world coordinates open a window.** A shader
  reading `Texture Coordinate → Object` sees the box's local space, so scaling
  the object scales the field with it — the "universe" gets bigger, which is
  never what you want from a window. `Geometry → Position` is the world-space
  point (`Texture Coordinate` has no `World` output in shaders), so the field
  stays fixed and the box reveals more of it when you stretch it. Only the
  Falloff group still reads object space, because it is meant to follow its
  empty.

- 🎨 **The colour is a function of (sigma, t) only.** The bake is two-dimensional,
  so nothing about the hue depends on height; it *appears* at a height because
  the shell gates emission to `|z - h(x, y)|` small. The hue itself is
  `arg(zeta)/2pi + 0.5 + 0.02 t + 0.32`, wrapped — one full turn per 2pi of
  argument, plus a drift that completes a turn every 50 units of t.
- 📏 **A window bigger than the bake shows clamped colour.** With `EXTEND`, any
  part of the box past the baked `T_RANGE` repeats the last row, which reads as
  a flat band at the far end. The box's y is now exactly `T_RANGE * T_SCALE`, so
  the window can never show more than the data knows, and the distance haze
  lives in the world volume instead of in the box's floor — so the box can end
  without a visible wall.

## 🧊 OpenVDB: proven, not adopted

Today the volume is a **mesh with a volume shader** — a 2D field extruded into a
density shell, `exp(-k |z - h(x,y)|)`. That is an approximation of a volume, not a
volume dataset.

It doesn't have to be. `openvdb` **is importable inside Blender's Python**, so the
field can be baked to a real grid and rendered as a `Volume` object. Verified end
to end in one sitting:

```python
import openvdb as vdb

grid = vdb.FloatGrid(background=0.0)
grid.copyFromArray(volume)          # shape (NX, NY, NZ), indexed x, y, z
grid.name = "density"
vdb.write("/tmp/zeta.vdb", grids=[grid])

bpy.ops.object.volume_add(location=(0.5, 0.0, 6.0))
ob = bpy.context.active_object
ob.data.filepath = "/tmp/zeta.vdb"
ob.scale = (1.0 / NX, 21.6 / NY, 12.0 / NZ)   # voxel 1 → world units
```

Three things that cost time and are worth knowing:

- 📐 **Index order is `[x][y][z]`.** A numpy array built as `(z, x, y)` writes
  without complaint and renders as the wrong volume entirely.
- 🧾 **`ob.data.grids` stays empty** until the file is evaluated; do not read it
  as a load check. `ob.dimensions` picking up the grid's extent is the signal
  that the file was read.
- 🚫 `Volume` has no `.reload()` in 5.3; `ob.data.update_tag()` plus a
  `view_layer.update()` is the equivalent.

What a real VDB would buy, beyond honesty: proper filtering and mipmaps through
Cycles' volume stack, slicing, and a phase grid as a second named grid so the
colour stops being a texture sample and becomes data.

## ⚡ is zeta in the node graph fast enough? measured

The volume shader is the thing Cycles compiles onto the GPU, so zeta can live
there too: no bake, no texture, no shell. The only question was cost, and it has
been measured rather than guessed.

| what | nodes | render | time |
| --- | --- | --- | --- |
| 16 terms, no corrections | 202 | 256² at 16 spp | 0.21 s |
| 64 terms, no corrections | ~500 | 256² at 16 spp | 0.36 s |
| 64 terms, no corrections | ~500 | 512² at 32 spp | 1.98 s |
| 64 terms + five Euler-Maclaurin corrections | 875 | 384² at 16 spp | 0.82 s |

So the graph is **not** the bottleneck. 875 unrolled nodes over a half-million
shading points is under a second on an M4 Max.

Two honest notes rather than a victory lap:

- 🎯 The first version summed `n^-s` with **no corrections**, and the image shows
  a column of evenly spaced dots at sigma = 1/2. Those are the *Dirichlet
  polynomial's* zeros, spaced about `2 pi / log N`, not zeta's at 14.13, 21.02,
  ... The graph was visibly computing the series it was told to.
- ⚠️ With the corrections added the result bands rather than resolving zeros, so
  the port is **not verified**. The Python oracle in `zeta_ref.py` is the checker:
  the next step is to sample the same `(sigma, t)` from both and diff, before any
  of this replaces the bake.

- 🧊 **Solidity is a ratio, not a number.** Sharpening the density falloff (26 →
  42) turns fog into sheets, but a thinner shell also means each ray spends less
  time inside it, so emission has to go *up* by about the same factor (4 → 16)
  while density stays modest (1.2) — otherwise the surface occludes its own
  light and the frame goes black. The halo drops to 0.004 so the edges stay
  crisp, and `volume_step_rate` goes to 0.25 or the thin shell bands.

## 📉 the error bound, as a slope

`web/error-bound.html` is the fifth page and the only one that is not a picture of
zeta. It sieves the primes, sums `psi(x) = sum over prime powers of log p`, and
plots `|psi(x) - x|` on log-log axes against three ceilings:

| ceiling | margin | why |
| --- | --- | --- |
| `x` | 0 | the trivial bound — no margin at all |
| `x^0.9` | 1/10 | a horn: a region, not a line |
| `sqrt(x) (log x)^2` | 1/2 | the shape the hypothesis predicts |

The lesson is one sentence: **a margin is a slope.** On log-log axes an exponent is
a straight line, so a tighter zero-free region draws a flatter ceiling, and the
error lives underneath it. That is exactly what `RootBound` checks in the core —
margin in, exponent out — with no values computed anywhere.
