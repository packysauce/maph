# Art notes

Things to build in Blender when the extension is ready. Not specifications — images, written down before
they evaporate.

---

## Euler's identity, holding the floor

> *packy, on the function work:* "I like to imagine Euler's identity like the lemniscate sign masquerading as
> infinity down there at the bottom holding everything together... keeping Gödel's incompleteness at bay."

The composition, as described:

- **Down there at the bottom**, the object is an `∞` — but it is not an infinity sign. It is a **lemniscate**,
  and it is *masquerading*: the shape everyone reads as "unbounded" is actually a closed curve with a
  double cover over it.
- **Everything is stacked above it**, and the lemniscate is what holds the stack up.
- **Gödel's incompleteness** is kept at bay by it — pressing down, or circling, and the curve is the thing
  that will not let it through.

### Why the crate agrees with the picture

This is not a pun; it is the thing the maths in this repository already says.

| the picture | the crate |
|---|---|
| the `∞` is a lemniscate, not an infinity | `lemniscate.rs`: `sl`, the lemniscate sine, with period lattice `(1+i)·ϖ` — a torus, not a line |
| it is a **double cover** | `cover::DoubleCover` — and the sphere case has exactly **two** branch points, the torus **four** |
| "masquerading" | `0 = 2·0 − 0` unramified vs `2 = 2·2 − 2` ramified: the same curve, counted twice at the branch points |
| holding everything together | `e^{iπ} + 1 = 0` is the one place the crate's three spellings of minus one meet (`character::SameValue`) |
| keeping Gödel at bay | `EulerIdentity` — and the skill's own note: no system certifies its own consistency, Lean included |

The lemniscate is the shape where `∞` stops being a limit and becomes a **winding number**. That is the joke:
what looks like the edge of the world is a closed loop with a sign on it.

### Notes for the build

- The `∞` glyph should be recognisably *handwritten*, not typographic — a lemniscate drawn by someone who
  meant it as a signature.
- It should read as **load-bearing**: something with a roof on it, not a decoration at the base.
- `e^{iπ} + 1 = 0` belongs on the underside of the curve — the part nobody looks at, which is where the
  crate says the pole is.
- Gödel's incompleteness should be *outside*, pushing, and never quite getting in.

Size, material and camera are open. The one thing that is not: the curve is a lemniscate, and the point of
the image is that you can tell.
