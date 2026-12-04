# Running it

```sh
cargo run -p proofcarry -- verify     # everything, with a table at the end
cargo run -p proofcarry -- all        # Lean writes the sheet, then build and break
cargo run -p proofcarry -- check      # transcribe, build the examples, break them
cargo run -p proofcarry -- breakit    # just the broken variants
cargo run -p proofcarry -- ledger     # what receipts stand on vs. what you accept
cargo run -p proofcarry -- lean       # the tree, written back out as Lean (needs lake)
cargo test                            # the harness's own tests

cargo run -p two_plus_two             # look at a proof
cargo run -p and_symm
cargo run -p number_patterns          # one universal claim, one instance check
cargo run -p odd_square_mod_eight     # every odd square leaves one modulo eight
cargo run -p generalized_riemann_hypothesis   # a cited root, wired steps, named blanks
cargo run -p dirichlet_mod_four               # an argument that is mostly checked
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

## The trust boundary is a build boundary

```sh
cargo check -p proofcarry --no-default-features
```

That compiles `claims`, `binary` and `order` — the meat — with `core` only: no
`std`, no allocator, and one build-time dependency (the proc macro that spells
numbers). Everything that renders, transcribes, or touches a file lives behind
the `std` feature, because none of it decides whether a claim holds.

The number types' `ProofView` impls live in `typed.rs` rather than `binary.rs`
for exactly this reason: drawing a number is a party mode, and it needs a
`String`.

## Where Lean lives

`lean/` is a corner, not a stage. It holds real Lean declarations
(`lean/sources/Starter.lean`), the reader that turns their elaborated terms into
the written form (`lean/ProofCarry/Emit.lean`), and the sheet that comes out
(`lean/proofsheet.json`).

```sh
cargo run -p proofcarry -- write   # needs lake; regenerates the sheet
cargo run -p proofcarry -- check   # needs nothing but Rust; reads the sheet
cargo run -p proofcarry -- lean    # needs lake; writes the tree back out as Lean
```

## The return trip

`write` reads Lean into Rust. `lean` writes it back, which the written form allows
because it is already Lean-shaped: `refl`, a lemma by name, a maker applied to its
parts, a field taken out of a value. `lean::ToLean` is the trait; `Nat`, `Shape`,
`Param`, `Proof` and `Claim` implement it.

The output goes to `lean/sources/Generated.lean`, and lake is asked to take it. Lean
accepting the file is the round trip closing — the same tree, checked in Rust, in a
syntax a kernel reads. A claim that cannot be rendered is **refused by name**:
a hole has no term, and `sorry` would compile without meaning it.

`check` is the pipeline. `write` is the verification step that keeps the fixture
honest, and the only thing in the repo that wants a Lean toolchain installed.

## The whole suite, in one command

```sh
cargo run -p proofcarry -- verify
```

Five steps, each one a claim about the repository, each able to fail alone:

| step | what it says |
|---|---|
| `format` | the formatting is the project's, not one machine's |
| `core only` | the core builds with `core` only, so nothing behind `std` leaked into the part that decides whether a claim holds |
| `suite` | every test passes |
| `pipeline` | Lean writes the sheet, the examples build, and every broken variant is killed |
| `lean` | the tree renders back to Lean, and lake accepts it |

A failing step does not stop the rest: knowing that formatting *and* the Lean round
trip both broke beats knowing about whichever finished first. When it was first run it
immediately found the working tree unformatted, which is the entire argument for having
it.

## What the reader carries, measured

The written form is small on purpose. How small, measured by running the emitter over
a ladder of ordinary theorems (all in the `Claim` namespace, one per build, olean
deleted between runs):

| theorem | verdict |
|---|---|
| `2 + 2 = 4 := rfl` | read, proof `refl` |
| `n + 0 = n := Nat.add_zero n` | read, proof `lemma Nat.add_zero` |
| `2 < 3`, `n ≤ n` | **refused**: no shape for an ordered relation |
| `P ∧ Q ↔ Q ∧ P` | **refused**: no shape for a biconditional |
| `∃ n, n = 2` | **refused**: no shape for an existential |
| `P → Q → P := fun h _ => h` | read, the arrows become parameters |
| `(P ∧ Q) ∧ R → P ∧ (Q ∧ R)` | read, proof `maker And.intro` |
| `P ∨ Q → Q ∨ P` | read, proof `lemma Or.elim` |

**5 of 9 read.** The four refusals are ordered relations, `↔`, and `∃` — the shapes
that are not in the six the reader knows.

Three things this measurement makes clear:

- **It never mis-reads.** Every refusal is `no shape for the goal of <name>` and the
  build stops. There is no case where a claim came out with the wrong statement.
- **Proofs degrade rather than refuse.** Anything outside the seven structural forms
  is recorded as the head constant: `Or.elim` keeps none of its case functions. That is
  honest as a receipt and lossy as a proof — and a bare head like `Or.elim` would not
  render back at the right arity.
- **One unreadable claim kills the whole sheet.** `#emit_sheet` throws on the first
  goal it cannot shape, so coverage is all-or-nothing per run, not per claim.

The fixture in `sources/Starter.lean` is fully inside the readable set: 5 theorems, 4
carried and 1 refused for its hole, and the 4 render back to Lean that lake accepts.

## Adding a shape is one walk

The written form's six shapes used to be spelled out three times — as Rust types, as
Lean source, and as the canonical string that fingerprints a claim. A table replaced
those three `match`es, and the table was still the wrong tool: it put a shape's meaning
away from the shape, and its Rust column had to be coaxed into deriving type names.

Now it is `serde`'s split, which is what it should have been.

- `Shape::render` owns the **traversal**. One walk, in one place, so a shape cannot be
  known to one dialect and unknown to another by accident.
- `spelling::ShapeRenderer` owns the **spelling**. A dialect is a struct implementing
  one trait: `Canonical` for the fingerprint, `LeanWriter` for source, `RustWriter` for
  the example crates.

Two number rules, not one, because they are different questions: `x = y` has numbers
where numbers belong, while `Shape::Nat(4)` is a value standing where a proposition
should be. A fingerprint can spell both; a type and a theorem cannot.

Rust type names are read out of the compiler: `claims::bare_name_of::<T>()` takes
`core::any::type_name`, drops the generic arguments and the path, and returns `And`.
Nothing is typed by hand, so there is nothing to drift — a rename changes the answer
rather than leaving a stale string behind. The cost is that `type_name` does not promise
a stable *format*, which is why the reading is pinned by tests for every type the writer
names, nested arguments included. The canonical column stays literal on
purpose — a fingerprint that drifts silently is worse than one written by hand — and
Lean cannot be derived from Rust without a Lean printer.

`tests/spelling.rs` pins the traversal with a tracing writer: it records the calls, so
nesting order and rule choice are both testable, and a shape added to the traversal
without a dialect rule fails to compile.
