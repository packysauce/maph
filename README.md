# proofcarry

Proofs written in Lean, re-checked by the Rust compiler.

A claim is a statement wanting a proof. A **receipt** is a Rust value that proves
one: the claim becomes a type, the proof becomes a value of that type, and the
claim is true exactly when the type is **fillable** — when some value can be built
that has it. `False` is the claim with no makers, so no receipt for it can exist,
so the compiler refuses the build.

Two routes, because rustc already contains more than one checker:

| route | what it hands the claim to |
| --- | --- |
| `typing` | the typechecker, as a value of a type |
| `numbers` | the compiler's own arithmetic, at compile time |
| `bounded N` | every value below `N`, swept while compiling |

The third exists because of what the first two cannot say. *For every number* is not
expressible: arithmetic over const parameters is unstable, so `SameNumber<{ x + y },
{ y + x }>` is refused before it can run. What is expressible is the honest subset,
and the artifact says which one it is:

```rust
/// The range this is checked over. Not a proof for every number.
pub const BOUND: usize = 16;

/// Every combination below the bound, checked while compiling.
const _: () = {
    let mut x = 0;
    while x < BOUND {
        let mut y = 0;
        while y < BOUND {
            assert!(transposes(x, y));
            y += 1;
        }
        x += 1;
    }
};
```

A wrong body fails the build: `E0080: evaluation panicked: assertion failed:
transposes(x, y)`.

**Numbers are Rust's numbers** in generated receipts. Nothing in `claims`
re-derives arithmetic: `usize` is the ground, just as Lean stands on its own
arithmetic. Claims that must hold for *every* number need something smaller than
a value, so `proofcarry::binary` adds a separate binary tower of numbers as
types. It stays out of the one-sitting core.

A claim is a **type**, never instantiated, and it is split the way any
compile-time object is: what is *declared* and what is *derived*.

```rust
/// The claim, as a type: declared once, never instantiated.
pub struct TwoPlusTwo;

impl Sheet for TwoPlusTwo {
    /// The left side, as a node.
    const LEFT: Node = Node::Sum(&Node::Number(2), &Node::Number(2));

    /// The right side, as a node.
    const RIGHT: Node = Node::Number(4);
}

/// Both sides come to the same number.
pub const RECEIPT: SameNumber<{ TwoPlusTwo::LEFT_VALUE }, { TwoPlusTwo::RIGHT_VALUE }> =
    SameNumber::refl();
```

`LEFT` and `RIGHT` are declared — a tree of sums you can print, match on, and
inspect. `LEFT_VALUE` and `RIGHT_VALUE` are derived by `Sheet`, worked out in a const
context, so nothing restates a number. The receipt reads the derived values.

Each receipt also carries a **fingerprint**: FNV-1a over the claim's canonical text,
so a claim is identified by what it says rather than by what it is called. Rename it
and the fingerprint holds; change the statement and it moves. That is the same idea
the record store uses to tell a stale derivation from a current one.

```
$ cargo run -p two_plus_two
two_plus_two — 2 + 2 = 4
  Sum(Number(2), Number(2)) = Number(4)
```

Nesting is preserved rather than flattened, which the printed statement often is
not: `1 + 2 + 3 = 6` yields `Sum(Sum(Number(1), Number(2)), Number(3))`.

The claim is provable exactly when the two nodes come to one number. A wrong claim
says so plainly: `expected 6, found 3`. Overflow is not a special case — const
evaluation treats it as an error, so a sum that would wrap fails to compile.

Structural claims are `const fn` receipts instead, since there is no node:

```rust
pub const fn and_symm<P, Q>(h: And<Q, P>) -> And<P, Q>
where
    P: Claim,
    Q: Claim,
```

`and_or_distrib` is a nested type and a value built from the same steps.
The type walk needs no value; the value walk reads the actual step fields.
`ProofView` derives both walks, which can feed different `Renderer` implementations.
Both walks run at runtime; the value walk shows the whole proof, not an execution
trace. Rust checks the input and output types of the steps through `Evaluate`,
which also evaluates them at runtime.
Run `cargo run -p and_or_distrib` to see both views and the Lean term.
The displayed `P`, `Q`, and `R` are stand-in Rust types for the generic positions;
the generic proof function itself is checked for claim types.
The names stored in the value are labels, not evidence. The separate
`proofcarry::proof` module still offers a const-checked symbolic language.

`number_patterns` holds four claims. "Every odd number's square is odd" needs
the number you name: one blanket impl, discharged per number. "n(n+1) is even"
is **total** — three impls, one per constructor, so every whole number satisfies
it with no check at all. Numbers are types in `proofcarry::binary`;
`number!(255)` spells one, and comparison (`Below`, `AtMost`) is pure depth, so
a ceiling like `N: Below<number!(16)>` costs a handful of impls rather than one
per value. `Shape` carries the number and its bit width as associated consts, so
the same tower reads in value language too — `count`, `bits`, `is_odd`, `gcd`,
`power`, `ones`, and `remainder` are const fns over any shape. `Halve` drops one
zero bit, `Power` squares its way through the exponent, `Popcount` counts ones,
and `DivisibleBy<D>` compares gcds, so it works for any divisor rather than only
powers of two. `Prime` searches divisors up to the square root, so its depth
grows with √n and a consumer crate raises `recursion_limit` to match: 128 covers
primes up to about a thousand, and 65521 needs a few thousand. A curve is a trait
too: `CurveAt` is `y = x² + 1` as a type-level function, and `OnSquarePlusOne` is
the locus as a predicate over points — `(3, 10)` checks, `(3, 9)` is refused.
Degree is cheap in depth: `HighDegreeAt` computes `x^32 + x^31` with five
squarings, because 32 is `100000` in binary. What grows is the value — `x = 4`
overflows `usize` — and the term count, which Horner's rule trades for
multiplications. The all-ones polynomial is cheaper still: `DensePolyAt` computes
`1 + x + … + x^32` as `(x^33 − 1)/(x − 1)` — one power, one subtraction, one
division — and checks the remainder is zero. Circles work the same way:
`OnCircle<R>` is `x² + y² = r²`, so the Pythagorean points (3,4,5), (5,12,13),
(8,15,17), and (7,24,25) all check. A cone is a predicate too: `InsideCone<K>` is
`y ≤ k·x`, the discrete shape of a growth bound, and `OutsideCone<K>` is the
strict complement — no negation needed, `Below` is just as positive. Coprimality is a receipt: `gcd` computes the
greatest shared divisor, and `SharedDivisor<{ … }>` is a type that only exists
when it is one — 8 and 10 are refused by name as `SharedDivisor<2>`. Subtraction
is a statement: `Minus` keeps results canonical (`2 − 2` is `Zero`, never
`Twice<Zero>`) and refuses to underflow, so "neighbours differ by one" is an
equality of types. So is the greatest shared divisor: `Gcd<A, B>` halves and
subtracts its way to the answer with Stein's algorithm, which makes
`Gcd<N, Next<N>> = One` an equality of types as well. Run `cargo run -p number_patterns` to see them.

`generalized_riemann_hypothesis` carries an argument for GRH from a cited root
down. The steps are wired into one type chain, the citation is named, and the two
steps the tower cannot reach yet are typed **blanks** — nodes with
`status = "blank"` and a note saying what has to exist next. The least-prime blank
already carries its bound as a type: log base two is the constructor count, so
`(log q)²` is `Times<BitLength<Q>, BitLength<Q>>`, and `bits(q)² ≤ q²` is checked
rather than asserted. The explicit formula's error term is typed the same way:
squaring the square-root inequality leaves `x · (log x)⁴`, computed with `Times`
and a fourth power of the bit length. A second tree runs the other way, from the
statement down: analytic continuation, the functional equation, a zero-free region
short of the line, then the source's sharpened square-root error term, and finally
the step this crate does not reproduce — pinning every zero to the line. The two
directions meet at the same `ExplicitFormula` type: one hinge, two premises.

Receipts cannot use operators in their bodies, and that is a Rust boundary rather
than a choice: calling a trait method from a `const fn` is `E0015`, "cannot call
non-const operator in constant functions". `num_traits` has the same shape — good
vocabulary for generic numeric code, and no `const fn` anywhere. So the arithmetic
lives in the type, where the compiler evaluates it.

## The shape of an argument

Start with the claim you cannot prove. Model the relationships as types that
consume each other, and let the compiler's errors order the work. Every branch
ends in one of three leaves:

- 🧱 **Checked** — the tower can prove it. `bits(q)² ≤ q²` is a real leaf of this
  kind: `AtMost` resolves or the build fails.
- 📚 **Cited** — someone else proved it. The leaf names the source and the branch
  stops: "Alpoge & Claude (2026)", "the functional equation is classical".
- 🕳️ **Blank** — neither yet. A type with a status and a note saying exactly what
  has to exist: `psi(x), the sum over primes, and the sum over zeros`.

The compiler checks the **wiring**, not the entailment. `Node<Premise>` records
that a premise was handed over; it does not check that the conclusion follows.
The status is the human claim, the audit is the evidence, and the difference
between them is the faith the project keeps.

A typed chain cannot share a node — each nesting is a new type — so an argument
with a shared premise is a DAG in a ledger instead: a mutable context with
`node(kind, label)` and `depends_on(node, premise)`, built in a `const fn`, where
ids let one premise feed several steps. The typed trees keep the wiring
guarantee; the ledger adds sharing and rendering (`ledger()` for a terminal,
`mermaid()` for a viewer).

## Seeing ζ

Four self-contained pages and a Blender scene, all computing ζ in place:

- `web/domain-coloring.html` — the plane, hue = argument, `|ζ|` halving rings, the
  critical line marked. Drag to pan, wheel to zoom.
- `web/zeta-landscape.html` — `Re(s)` across, `Im(s)` away, height = `log(1+|ζ|)`.
- `web/zeta-curtain.html` — `Im(s)` upward as the height, depth = `log(1+|ζ|)`, so
  the zeros are the folds and the critical seam is the pale column.
- `web/zeta-horizon.html` — an endless plane: drag to look, WASD to walk, wheel to
  rise. Relief comes from screen-space derivatives, so the surface never leaves
  the plane it is drawn on.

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

## The rule that makes it worth anything

A receipt that builds proves nothing on its own — the translation could be wrong
and still compile. So every receipt arrives with **broken variants** of itself,
and the build must *fail* on each one. A claim whose broken variants also build is
reported **toothless**, and that is a failure, not a pass.

Every receipt also arrives with a **control**: the receipt itself, which must
build. If the control fails, the whole run is declared worthless rather than
reported green.

## Surfaces

| name | what it is |
| --- | --- |
| claim | a statement wanting a proof |
| maker | one way to build a value of a claim |
| fillable / unfillable | whether any value can have that type |
| receipt | a value that proves a claim |
| proof sheet | the written form a proof is read into |
| assumption | something taken as true without proof |
| ledger | what each receipt stands on |
| toothless | a check that could not have failed |
| const fn | a receipt you can use while compiling |
| one-sitting core | the part you must trust, small enough to read in one go |

| where | job |
| --- | --- |
| `crates/proofcarry/src/claims.rs` | the one-sitting core: `False`, `True`, `And`, `Or`, `SameNumber`, `Implies`, `Refutes`, and the sealed `Claim` marker |
| `crates/proofcarry/src/binary.rs` | whole numbers as types: parity by shape, addition, subtraction, multiplication, division, gcd, powers, bit counts, primality |
| `crates/proofcarry/src/sheet.rs` | the written form, and named refusals for anything it cannot carry |
| `crates/proofcarry/src/transcribe.rs` | written form in, example crates out; also makes the broken variants |
| `crates/proofcarry/src/breakit.rs` | builds the broken variants and reports what was killed |
| `crates/proofcarry/src/main.rs` | the `carry` command |
| `examples/<claim>/` | one proof per crate, depending on `proofcarry` and nothing else |

Lean is the proposer, Rust is the checker. Lean fills in the proof and writes
`proofsheet.json`; everything downstream is Rust, including the thing under test.
For generated Rust receipts, `claims` is the trusted core, with no dependencies
and a crate-wide `#![forbid(unsafe_code)]`. The hand-written symbolic proof also
relies on the rule checker in `proof`. The typed proof relies on the semantics of
its `Evaluate` implementations, and its Lean rendering is separately checked by Lean.

## Running it

```sh
cargo run -p proofcarry -- all        # Lean writes the sheet, then build and break
cargo run -p proofcarry -- check      # transcribe, build the examples, break them
cargo run -p proofcarry -- breakit    # just the broken variants
cargo run -p proofcarry -- ledger     # what receipts stand on vs. what you accept
cargo test                            # the harness's own tests

cargo run -p two_plus_two             # look at a proof
cargo run -p and_symm
cargo run -p number_patterns          # one universal claim, one instance check
cargo run -p odd_square_mod_eight     # every odd square leaves one modulo eight
cargo run -p generalized_riemann_hypothesis   # a cited root, wired steps, named blanks
```

The probes that produced `proofcarry::binary` are folded into
`crates/proofcarry/tests/` as dense sweeps: subtraction, gcd, and divmod each
check value and shape for hundreds of pairs while compiling.

A proof is a crate in `examples/`. Each depends on `proofcarry` and nothing else,
and each route gets its own module inside it — so one proof, several checkers, side
by side. `carry` generates those crates and the workspace members list; add a claim
to `sources/claims.txt` and one appears.

`sources/claims.txt` says which claims get a receipt and by which route. A claim
with no line there is refused, not skipped.

Anything the transcriber cannot carry is refused **by name** and written to
[`docs/not-yet.md`](docs/not-yet.md) — a work list, not a wall.
