# 🗺️ what Blender has, what we have, and the map between them

Measured in the live session (Blender **5.3.0**, CPython 3.13.13), not read off a wiki:

```
596 node types      Geometry 285 · Shader 107 · Compositor 91 · Function 57 · Texture 37 · other 19
 18 socket types    Float Int Bool Vector Color Rotation Matrix String Menu Geometry Object Collection Image Material Font Sound Bundle Closure
  6 structure types AUTO DYNAMIC FIELD GRID LIST SINGLE
  9 F-curve modifiers NULL GENERATOR FNGENERATOR ENVELOPE CYCLES NOISE LIMITS STEPPED SMOOTH
  5 driver variables SINGLE_PROP TRANSFORMS ROTATION_DIFF LOC_DIFF CONTEXT_PROP   (DriverTarget: 12 properties)
 45 app handlers    frame_change_pre/post · depsgraph_update_* · load_post · render_* · undo_* · version_update …
 83 modifier types, 3 spline kinds (POLY BEZIER NURBS), 4189 RNA structs
```

## 🧭 the map

| Blender surface | what it accepts | our shape that already fits | gap |
|---|---|---|---|
| **node tree** (`nodes.new(kind)`, `links.new`) | `bl_idname` + sockets + links by index | `nodegraph::Graph` — `kind`, `inputs`, `Source::Back{node,port}` | port **types** (`SocketSpec`) are not in the graph yet |
| **node group interface** (`interface.new_socket`) | 18 socket types, 6 structure types | `Connector` (`Float`, `Geometry`, …), `SocketSpec` | our 6 connectors vs their 18 |
| **Geometry Nodes** (285 types) | fields, grids, lists, closures | `SocketSpec.structure_type` for verbs; `Dimension`/`Unit` markers | no `Field`/`Grid`/`List` shape in our vocabulary yet |
| **Shader nodes** (107) | colour, vector, float | `preview::Channel`, `SocketSpec` (`NodeSocketVector` + subtype) | our subtype table stops at `ACCELERATION` by design |
| **Compositor** (91) | image, colour, vector | — | nothing maps; refused on purpose today |
| **F-curves** (`FModifier`: 9 kinds) | generator, noise, cycles, limits, stepped, smooth | `rate`, `converge`, `wavelet` — the *claims* about curves | we have the mathematics of a modifier, not a binding to one |
| **Drivers** (`DriverVariable`: 5 kinds, 12 target props) | Python expression or simple expression | `expr::Formula`, `ParsevalForBits`, `demo`'s slider claims | a driver is a **formula with a target** — closest thing in the crate to a claim that lives on a widget |
| **app handlers** (45) | `frame_change_pre`, `depsgraph_update_post`, `load_post`, `save_pre` … | `camera`, `preview`, `blender/build_sheet.py` | no handler wiring: we build once, not per frame |
| **modifiers** (83) | geometry modifier wraps a node group | `Graph` | none: our graph is a node group, modifiers are somebody else's |

## 🎯 the three rows that matter now

1. **Node tree** — one field away. `Node.inputs` has a name and a source and no type; adding `SocketSpec` makes the
   MIR complete and the Python side a walker with no knowledge.
2. **Driver API** — the shape is `expression + variables`. We already have `Formula` (a tree) and `Formula::lean()`
   (a renderer). A driver's Python expression is the *same kind of node* as a Lean statement: one tree, two dialects.
   That is a visitor, and we have the pattern.
3. **F-curves** — `FModifier` is nine named operations over a curve, and our `rate`/`converge` modules are claims
   *about* those operations. A `ToCurve` visitor could emit an F-curve whose modifier set is the claim's hypothesis,
   which would make "this curve cannot overshoot" checkable in Blender's own evaluation.

## 🚫 the rows to leave alone

- **Compositor** — 91 node types and nothing in the crate is about image compositing.
- **Modifiers** — 83 types that wrap somebody else's node group; our graph already *is* a node group.

## 🧱 blender-alikes, and why the visitor makes them cheap

| host | its shape | distance from `Describe` |
|---|---|---|
| **Houdini** (HDK / HOM) | nodes with typed parameters, VEX expressions | one visitor; the node/port vocabulary is the same |
| **Maya** (OpenMaya DG) | dependency graph nodes, attributes | same; attributes carry types like our sockets |
| **Nuke** (NDK) | image-processing nodes, knobs | same, with a narrower type set |
| **Cinema 4D** | object/modifier stack | a stack, not a DAG — the only one where `points_backwards` does not translate |
| **Unreal** (Blueprint/PCG) | pins and a graph | same |

`Describe` is the portable half; each visitor is the dialect. That is exactly why the visitor is the right bet: the
number of hosts is a number of *renderers*, not a number of IRs.

## 📌 what to do first

- `SocketSpec` on `Input` — it is the one gap that every host shares.
- Then a **driver** visitor, because `Formula` already exists and a driver is a formula with a target.

## 🧬 the shape pass: 380 node types, 279 shapes

Every instantiable node type, fingerprinted by `(input socket types) → (output socket types)` in the live session:

```
380 instantiable node types   →   279 distinct signatures

10  (GEOMETRY, BOOLEAN)         → GEOMETRY      curve handles, delete, merge, set-id
 9  ()                          → INT           input constants, IDs, fill indices
 7  ()                          → BOOLEAN       inputs, handle types, visibility
 7  (GEOMETRY, BOOLEAN, INT)    → GEOMETRY      edge paths, merge points, set id
 5  (INT, VALUE, INT)           → (INT, INT)    corners of edge / face / vertex
```

- **A third of the catalogue is the same shape wearing different names** — the `MARKERS` lesson again: names are many,
  shapes are few.
- `(VALUE, VALUE, INT, INT)` is **unique**: `GeometryNodeMeshGrid` has no twin in 380. Two reals for the extent, two
  ints for the density — which is `interval`'s bracket with a sampling count, and `demo`'s "a count times a moment".
- **`(INT, VALUE) → BOOLEAN` does not exist.** Nothing in Blender takes a count and a real and answers a verdict, so a
  per-vertex claim has no node to land on: Geometry Nodes supplies the field plumbing and *we* supply the verdict.
  That is the integration in one line — not mapping onto 380 shapes, but adding one Blender does not have.

This has to be **re-run, never written down**: the numbers came from instantiating every type in a live session, and a
hand table of 279 signatures would be stale the day Blender ships a node.

## 🎨 the natural mappings, measured

| Blender socket | what the default actually holds | our type | is it the same structure? |
|---|---|---|---|
| `NodeSocketColor` | **4 floats** — `(0, 0, 0, 1)`, RGBA | 4 floats is the *arity* of `Quaternion`, and that is where the resemblance stops | **no.** Colour is a vector with a transfer function; a quaternion is a division algebra. "Colour is SU(3)" is QCD's colour, not a pixel's |
| `NodeSocketRotation` | an **Euler (3)** at the socket — but `mathutils.Quaternion` exists and `object.rotation_quaternion` is 4 | `Quaternion` / `Rotor`, unit quaternions, `cover::DoubleCover`, and `sphere::TheDoubleCoverHidesTheSign` | **yes, exactly.** A rotation *is* an element of `SU(2)` up to sign, so Blender exhibits the claim the crate makes |
| `NodeSocketVector` | 3 floats | the imaginary part of our `Quaternion` | **yes** — `R³ ≅ Im ℍ` |
| `NodeSocketMatrix` | 4×4, and the interface socket has no `default_value` at all | `matrix::Matrix<const N>` | shape yes; ours is `N×N`, theirs is the homogeneous 4×4 |

### 🧨 three things that pass for mappings and are not

- **Colour.** RGBA is four floats and nothing else: the "colour" in SU(3) is a gauge charge with three values and no
  transfer function. Same word, different object — the pun is the trap.
- **The rotation socket shows the *weaker* type.** The interface hands you an Euler; the storage is a quaternion. So a
  visitor that writes an Euler and reads it back has already lost the sign the double cover is about.
- **The matrix socket has no default value.** It is a shape you can declare and not seed, which means a matrix port is
  a hole the graph cannot fill with a constant.

That is the same finding as `structure_type` being two writes and `ShaderNodeMath`'s hidden third input: **the type a
socket shows is not always the type it stores.** Read the storage before calling two things the same.
