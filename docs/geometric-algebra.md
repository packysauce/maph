# Geometric algebra on the GPU path

One algebra is the interface. A camera, a plane, a triangle, a box, a ray are **elements** of it, not new node kinds.
The operations are a handful of **rows** in the operator table. A Rust call is a **proxy**: it appends a node to a
`BodyGraph` and hands back a handle. That handle is the closure — one graph you can typecheck, evaluate in exact
rationals, or lower to a shader (and, for the ray query, to Metal's intersector).

This page is the design note for that path: the algebra, the primitives, the ops, worked examples, and the delta from
what is in the tree today (marked **now** / **done** / **add**). The first slice is in: `structure::pga` holds the
sixteen blades and the exact meets, joins and side tests, and the graded rows are in `OPS`.

## The algebra: 3D projective GA — `Cl(3,0,1)`

Four basis vectors: `e1, e2, e3` with `e1² = e2² = e3² = +1`, and `e0` with `e0² = 0` (the projective direction).
Sixteen blades in five grades; a value is the list of its blade coefficients in a fixed order.

| grade | name | coeffs | reads as |
| --- | --- | --- | --- |
| 0 | scalar | 1 | a number |
| 1 | vector | 4 | **plane**: `n·x + d = 0`, the fourth coeff is `d` |
| 2 | bivector | 6 | **line** (Plücker): the join of two points; a ray is a line plus a start and a window |
| 3 | trivector | 4 | **point**, homogeneous: `(x, y, z)` at `w = 1`; `w = 0` is a direction |
| 4 | pseudoscalar | 1 | volume unit; `plane ∧ point` lands here and its sign is **which side** |

The **even** elements (scalar + 6 bivectors + pseudoscalar = 8 coefficients) are the **motors**: rotations,
translations, half-turns, screw motions. A rigid motion is `M x ~M` (the sandwich, `act`).

A homogeneous element is only defined up to a nonzero scalar: `2·P` and `P` are the same point. So a hit is stored as
its coefficients, not normalised — normalising is a metric choice and costs a square root.

**Sign convention is pinned once, in one test.** `e0² = 0`, `e1e2e3 =` the pseudoscalar, and the orientation of each
grade's coefficient order — written down next to the product table in `structure/pga.rs`, with a test that multiplies
every basis pair and checks the canonical result. Every other sign in the crate is derived from that one.

## Primitives are elements

These are **add** rows; the ops they feed are in the next section.

| primitive | element | construction |
| --- | --- | --- |
| point | trivector | `point(x, y, z)` → homogeneous with `w = 1`; `direction(x, y, z)` → `w = 0` |
| plane | vector | `plane(n, d)`; or `join(join(p0, p1), p2)` through three points |
| line / ray | bivector | `join(p, q)`; a ray = line + eye + `window` |
| triangle | 3 planes (edges) + the plane | edges `join(p0,p1)`, …; the face `join(p0,p1,p2)` |
| box | 6 planes (3 pairs) | the two faces per axis |
| motor / rotor | even element | `compose` of a rotation and a translation |
| sphere | **not a blade in PGA** | a quadric — kept as the one quadratic primitive (see the exactness ladder); CGA3 (`Cl(4,1)`, 32 blades) if a sphere-as-element is ever wanted |

Two facts to keep straight:

- **A box is not one blade.** It is six planes; a triangle is three planes. The "primitive set" is a *list* of
  elements plus ids, which is the query layer's parameter (`Scene`), not an algebra value.
- **A point is a trivector, not a vector.** That is what makes `plane ∧ point` a pseudoscalar (the side test) and
  `line ∧ plane` a trivector (the hit).

## Operations are rows

Every row is `OpSpec { algebra, name, inputs, output }` in `operators.rs` plus a target spelling in
`operation_targets`. Types are **graded names**: `PGA3:s`, `PGA3:v`, `PGA3:b`, `PGA3:t`, `PGA3:ss`, `PGA3:even`.

| op | signature | in PGA | status |
| --- | --- | --- | --- |
| `wedge` | graded ∘ graded → graded | **meet** (`v∧v→b`, `b∧v→t`, `b∧b→ss`); **side** (`v∧t→ss`) | **done** for `v∧v`, `b∧v`, `v∧t`; `b∧b→ss` to add (the `Complex2` row is still unspelled in every target) |
| `dual` | grade k → grade 4−k | complement with the pseudoscalar | **done** for `t→v` and `v→t` |
| `join` | elems → elem | `dual(dual a ∧ dual b)` — a **named graph**, not a new op | built from `dual`/`wedge` |
| `inner` | elem, elem → graded | angle, distance, metric pairing | **done** for `v·v→s` (the normals' dot); general contraction to add |
| `act` | motor, elem → elem | sandwich: reflection, rotation, translation | **now** for other algebras; **add** the PGA row |
| `reverse` | elem → elem | order reversal (needed by the sandwich) | **done** for `b→b` |
| `compose` | motor, motor → motor | composition of motions | **add** the PGA row |
| `norm` / `normalize` | elem → scalar / elem | metric — **the only rows that need a root** | **now** for other algebras; **add** the PGA rows |
| `intersect(mode)` | line × window × scene → hit | the **quantifier**: closest / any / next over a set | **add** — the one tactic row |
| `miss` | line × primitive → certificate | a side/axis that excludes it (the prune) | **add** — a scalar comparison |

`point_at`, `fire`, `reflect` are **abbreviations in the builder**, not rows: `point_at(eye, target)` is `join`,
`fire(ray, plane)` is `wedge`, `reflect` is `act`. Only `intersect` quantifies, and only it has a backend
realisation (scan / tree / `intersector`).

## A call is a proxy; a node is the closure

`BodyGraph` is `{ op: &'static OpSpec, inputs: &[Source] }` per node, with `Source::Node(id)`, `Source::Fixed(i64)` or
`Source::Parameter(u8)`. A proxy method does `graph.add_node(op, inputs)` and returns a handle carrying the node id and
its graded type. Nothing in the call computes.

```rust
// target spelling — the builder and the PGA rows this page specifies
use maph::pga::{Builder, Mode};

let mut b = Builder::new();
let eye    = b.parameter("eye", "PGA3:t");      // free input: a typed boundary
let target = b.parameter("target", "PGA3:t");
let ray    = b.join(eye, target);               // dual(dual eye ∧ dual target) -> PGA3:b
let plane  = b.plane([0, 0, 1], 5);             // z = 5 -> PGA3:v
let hit    = b.wedge(ray, plane);               // line ∧ plane -> PGA3:t
let t      = b.weight_ratio(ray, hit);          // Frac: the direction's weight over the eye's

let graph = b.build();                          // the closure: one BodyGraph
assert!(graph.ill_typed().is_none());           // typecheck and stop
let _ = Wgsl.emit(&graph);                      // or lower
```

What the node buys, all already in the tree: `ill_typed()` checks every edge's `output` against the next socket's
`inputs`; `Dag::try_from` proves acyclicity; `lower::Emit` writes a function per dialect; `Step` is the same shape
with a run-time `evaluate` (`pipeline/step.rs`, expression vocabulary only today); `Dialect::Blender` lowers it into
the canvas's port `Graph`. Same op → same `&'static OpSpec` row
→ same node everywhere. Two edits make it true for grades: a row's identity has to be its **signature**
(`operation_targets` is keyed by `(algebra, name)` today, which collides the moment `wedge` has several grade
signatures), and `ill_typed` must compare `Parameter.algebra` against the socket it feeds — it skips parameters today.

## Examples

### 1. Camera, point at, fire at a plane

```text
eye, target : PGA3:t      two points
D           : PGA3:t      direction point, w = 0:  D = target.w·eye − eye.w·target   (here just target − eye)
ray         : PGA3:b      join(eye, target) = dual(dual eye ∧ dual target)
plane Π     : PGA3:v      n·x + d = 0
hit H       : PGA3:t      ray ∧ Π                                  one wedge
t           : Frac        H = a·eye + b·D  =>  t = b / a            two coordinates, one ratio
facing      : sign        the pseudoscalar Π ∧ D                   one wedge, one sign
```

Nothing is normalised, so nothing has a root: **t is rational**, to the last bit, for any integer eye, target and
plane. (This is why the PGA path drops `Camera<N>`'s Pythagorean condition — that rule exists for *cell distances*,
where the distance is a square root; a plane meet is linear.)

```rust
let eye = b.point([0, 0, 0]);
let target = b.point([0, 0, 5]);
let ray = b.join(eye, target);                  // 3 nodes
let wall = b.plane([0, 0, 1], 5);
let hit = b.wedge(ray, wall);                   // 1 node
```

### 2. Triangle: barycentrics and facing

```text
p0, p1, p2 : PGA3:t     the vertices
Π          : PGA3:v     join(p0, p1, p2) = join(join(p0,p1), p2)      the face plane
H          : PGA3:t     ray ∧ Π                                       the meet
weights    : 3 × Frac   coordinates of H in the homogeneous basis (p0, p1, p2, D_plane)
inside     : bool       the three weights share the triangle's orientation sign
front      : bool       sign of Π ∧ D
```

The weights are signed-area ratios — four-by-four determinants of homogeneous coordinates, so exact integers and one
division each; `u = w1/Σw`, `v = w2/Σw` are the barycentric pair. They are the crate's two-representation claim in
miniature: interpolate an attribute with the weights and the result lies on the hit; compute the hit by the meet and
it lands on the interpolated point. Degeneracy counter: a ray in the plane, a hit on an edge, a vertex on the ray —
return `degenerate: usize` beside the bool, do not drop them.

### 3. Box: the slab test and its miss certificate

A box is three pairs of parallel planes. For one pair, the two meets along the ray give two `Frac`s; the pair's
interval is `[min, max]` of those (which one is near depends on the direction's side). The box's interval is the
intersection of the three, cut by the window `[t_min, t_max]`.

A miss is a **certificate**, not a bool: `(axis, t_lo, t_hi)` where either `t_lo > t_hi` or the interval is disjoint
from the window. A third party re-checks it with two cross-multiplications. That is the prune the search layer's
`Census` counts, and the reason a subtree over `number::address` (a dyadic cell is a contiguous address interval) can
be skipped without looking inside.

Parallel direction (`n·D = 0`) is the degeneracy: the ray is either inside that slab for its whole length or misses
it — decide it with the eye's side, and count it.

### 4. Bounce: reflect and advance the window

At a hit on plane `Π`, the reflected direction is the sandwich `Π D ~Π` (up to orientation conventions — see the
sign test). The next ray is `join(H, H + D')`, and the window advances to `[t_hit, t_max]`. `reflect` is `act`;
`advance` is the one builder move that is not an algebra op, because it owns the window.

```rust
let d2 = b.act(bm, d);                          // reflected / rotated direction
let next = b.join(hit, b.point_from(hit, d2));  // H + D'
let w2 = b.advance(window, t);                  // shrink [t_min, t_max] past the hit
```

### 5. Closest hit over a scene: the one quantifier

```text
intersect(mode) : line × window × scene -> hit
mode            : Closest | Any | Next
hit             : t : Frac, u : Frac, v : Frac, id : usize, front : sign   (PGA3:t + weights, or a bundle)
```

- **exact CPU**: fold over the primitives by `t`, pruning with the slab certificate from example 3;
- **GLSL / WGSL**: a counted loop over the helper rows;
- **Metal RT**: `intersector.intersect(ray, …)` with the mode and `max_distance` as arguments — the traversal is the
  hardware's, the hit comes back as `(primitive id, barycentrics, t)` and is rebuilt as a `PGA3:t` point, so
  everything downstream is again GA rows.

`intersect` is a row, not a body: putting the traversal loop inside a `#[glsl]`/`#[wgsl]` body would hide the one
thing the IR needs to see (the window and the mode), and Metal does not need the loop at all.

## The exactness ladder

| what | needs | result |
| --- | --- | --- |
| meets, joins, side, barycentrics, `t` | nothing | `Frac` — always exact, no Pythagorean condition |
| `norm`, `normalize`, lengths, angles | one square root | exact if the radicand is a square, else a `Bracket` (`analysis::interval`) |
| sphere hit | quadratic discriminant | `Frac` when the discriminant is a square, else a `Bracket` — the second runtime mode: refine the bracket until the order of two hits is decided |

So the first runtime mode (exact rational incidence) needs only `Frac`. The bracket mode arrives with spheres and
metric reflections; that is where the crate's `Bracket` vocabulary already lives.

## One graph, many readings

| reading | how |
| --- | --- |
| const claim | a `#[maph] const fn` body calling the same helper arithmetic (`Frac`), `E0080` on a wrong slogan |
| runtime search | `Evaluator` over `BodyGraph` with `apply` per row (generalise the `Step::evaluate` five-name match) |
| `f32` evaluator | `Field` (`&[f32] -> [f32;4]`) from the `#[glsl]`/`#[wgsl]` body |
| GLSL / WGSL / WESL | `Emit` + `Dialect`, type table from `AlgebraSpec` |
| Blender | `ToNodeKind` / node ids |
| Metal RT | a `metal` column in `OperationTargets`, an MSL visitor alongside `glsl.rs`, and the `intersect` template |

The two numeric readings are held together the way `ShaderNode.domain`/`error` already specify: the exact body is the
definition, the `f32` body carries a stated error, and `maph-tactic`'s mirror/witness finds the case where they
disagree (two hits an ulp apart is the classic one).

## The delta from today's tree

| piece | where | state |
| --- | --- | --- |
| `PGA3` in `ALGEBRAS` (dim 4, reps `i64`, `Frac`, `f32`) | `operators.rs` | **done** (rep `Pga`) |
| graded types `PGA3:s/v/b/t/ss` and graded `wedge`, `dual`, `reverse`, `inner` rows | `operators.rs`, `structure/pga.rs` | **done**; `PGA3:even`, `act`, `compose`, `norm` still to add |
| target lookup keyed by the row signature, not `(algebra, name)` | `operators.rs`, `ir.rs::Operation` | **done**: `targets_of(&OpSpec)` reads `(algebra, name, output)`; `operation_targets(algebra, name)` remains for ungraded algebras |
| `ill_typed` checks `Source::Parameter` against `Parameter.algebra` | `rewrite.rs` | **done** (and `VAR` now declares its `Real` input socket) |
| blade literal constructor (`point`, `plane`, `direction`) — `Source::Fixed(i64)` is one scalar | `operators.rs`, `rewrite.rs` | Rust constructors are in `structure/pga.rs`; the table row is still **add** |
| `apply: fn(&[Value]) -> Value` per row (or per algebra) | `operators.rs` / `structure/pga.rs` | the exact operations exist as const fns; `pipeline::body::evaluate` is the `BodyGraph` evaluator hook (PGA3) |
| GLSL/WGSL spellings for the plane/point subset (`pga_coords`, `pga_side`, `pga_inner`, `pga_dual_to_point`, `pga_dual_to_plane`) | `gl/projective.rs` | **done** — a plane is `(a,b,c,d)`, a point is homogeneous `(x,y,z,w)`, both `vec4`; line-valued rows (`PGA3:b`) are still refused as `Unsupported` |
| emitter type table as data, not a `match` | `pipeline/lower.rs::type_name` | change |
| builder handle (`Value<A>` over `NodeId`) | `geometry/query.rs` (or `pipeline/`) | **done** in `pipeline/body.rs` |
| `intersect(mode)`, `window`, `advance` (query ops) | `geometry/query.rs` | add |
| `Ray`, `parameter`, `at`, `barycentric`, `inside` (meet a plane, read `t` as `Frac`, weights by Cramer) | `geometry/ray.rs` | **done** |
| `Block`, `slab` → `[enter, exit]`, `Miss` certificate (`Parallel`, `Disjoint`) re-checked by `holds` | `geometry/ray.rs` | **done**; `intersect(mode)`, `window`, `advance` still **add** |
| `Triangle`, `TriangleHit`, `Triangle::hit` (strictly in front and inside; `front` = sign of `Π ∧ D`) | `geometry/ray.rs` | **done** (this slice); degenerate rays — in the plane, on an edge, on a vertex — are refused, the counter comes with the query |
| `Metal` dialect, MSL visitor, `intersector` template | `pipeline/lower.rs`, `maph-macros` | add |
| `wedge` spelling | `operation_targets` — the one *algebra* op with no target spelling in any dialect (`Graph`'s `var`/`zero`/`one` are the expression vocabulary, not algebra ops) | the PGA3 plane∧point→side spelling is in (`pga_side`); the line-valued `wedge` rows still have none |

Traps this path will pay for once: do not normalise before an incidence test (it takes `Frac` to a root for nothing);
a box is six planes and a hit is four scalars, so the record/bundle has to exist before `accept`/`advance` compose;
`e0² = 0` means `join` uses `dual`, never raw `wedge`; and a hit on a face, an edge or a vertex needs the degeneracy
counter, not a tie-break.
