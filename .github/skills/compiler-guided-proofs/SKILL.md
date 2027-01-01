---
name: compiler-guided-proofs
description: Use when adding a claim, an arithmetic operation, or any vocabulary to maph. Write the proof as a user first, let the compiler list what is missing, implement only that, then audit value and shape.
---

# maph

**Proofs you can read, in every format the crate knows.**

The crate is a pile of public math primitives. A primitive is declared once, as a `#[maph]` function that says the
**shape** of the transformation; its lemmas are `#[maph]` items the compiler evaluates while it builds.

If it compiles, it is done. The same item is a compile-time check, a registry row, a graph edge, a Lean theorem, a
toolbox node, a rendered report, or a shader.

## Three steps

**1. Declare the shape.**

```rust
use core::marker::PhantomData;

#[maph(
    tex = r"\sin",
    definition = r"\sin(\theta) = \Im(e^{i\theta})",
    rule("sin^2(t) + cos^2(t) = 1", "the point is on the unit circle", "the_quarter_turns_are_exact"),
    rule("sin is zero exactly at whole turns", "the circle meets the real axis only there", "the_sine_vanishes_at_whole_turns"),
)]
pub const fn sine<const N: usize, const D: usize>(turn: Ratio<N, D>) -> SineAt<N, D>
where
    ExponentialAt<N, D>: Defined,
{
    let _ = turn;
    SineAt(PhantomData)
}
```

The body returns the node's marker. The `PhantomData` says the node carries its parameters without carrying data.
The rules are the mathematics, each naming the claim that checks it.

**2. Prove the lemma.**

```rust
use maph::turn::QUARTER_TURNS;

#[maph]
fn the_sine_vanishes_at_whole_turns() {
    let mut index = 0usize;
    while index < QUARTER_TURNS.len() {
        let sine = QUARTER_TURNS[index].1;
        if index % 2 == 0 {
            assert!(sine == 0, "the sine did not vanish at a whole number of half turns");
        } else {
            assert!(sine != 0, "the sine vanished at a half-integer number of half turns");
        }
        index += 1;
    }
}
```

A zero-argument `#[maph] fn` is the proof. The macro evaluates the body during the build and writes the `#[test]`
beside it — but **the const is the check, and the test is the weaker copy**: the const cannot be skipped, filtered by
a test name, marked `#[ignore]`, or quietly not collected, because none of those are things the compiler offers. The
test is there so the same body also runs under the harness.

**3. Compile it, then spend it.**

```sh
cargo run                                       # the shell: the classic-Mac desktop (apps 1..8, default Hyperspace)
cargo build -p maph                             # a build that succeeds has run the proofs
cargo run -p maph --bin maph -- function sine   # the signature, the rules, the claims
cargo run -p maph --bin maph -- verify          # all twelve gates, with a table at the end
cargo run --release -p maph --bin maph -- search four-cycles --n 10 --target 17  # a decision, its coverage, its census
```

An unspecified cargo verb is the shell: the workspace's `default-members` is `crates/maph-view`, whose default run is
`maph-shell` (see [`crates/maph-view/README.md`](crates/maph-view/README.md)). Everything else names its package:
`-p maph`, `--workspace`, `-p maph-view --bin …`.

That is the loop. Nothing here needs a test run to have happened: the proofs are `const` items, so compiling is
running them.

```mermaid
graph LR
  shape["#[maph] fn f(x) -> Node"] --> node["function node"]
  lemma["#[maph] fn lemma()"] --> test["const + #[test]"]
  node --> function["maph function"]
  node --> deps["maph deps"]
  node --> lean["maph lean"]
  node --> report["report.html"]
```

## What you get for free

| you write | you also get | ask with |
| --- | --- | --- |
| `#[maph] fn f(x) -> At` | a function node: signature, `rests on`, rules with claims | `maph function f` |
| `#[maph] fn name()` | a build-time `const`, a `#[test]`, a registry row, a citation slot, a Lean mirror, and a node with `returns ()` in the function graph | `maph claims`, `maph lean`, `maph function name` |
| `#[maph(fault(…))] fn f(x) -> bool` | a **verdict**: a registry row with `is_claim: false`, its damaged siblings, and a fuzz target | `maph claims`, `maph shapes --skeleton verdict` |
| `#[maph(plain = true)] fn f(x) -> bool` | a helper: in the function graph, not in the registry | `maph function f` |
| `#[maph(model = true)]` | vocabulary: a row the registry keeps out of the claim count | `maph claims` |
| `#[maph] struct` / `enum` | a claim as a type, the `Claim` impls | `maph nodes` |
| `#[maph] impl Multiply` | a product edge | `maph units` |
| `#[maph(marker = true)] impl Unit` | a marker registration | `maph units` |
| `#[maph(probe)] struct` | a probe and one link-time row | `maph forage <name>` |
| `#[maph(tool(...))]` | a toolbox row and its load graph | `maph toolbox`, `maph flow <goal>` |
| any graph, as JSON | the same demand push over someone else's nodes | `maph flow --graph <file>` |
| `#[glsl] fn` | a GLSL definition, call-ordered | `maph glsl` |
| a `compile_fail` doctest | the refusal, kept as a claim | `cargo test --doc` |

The list is the same table `maph shapes` prints, with the skeletons: `maph shapes --skeleton node` is the item to
copy, and `maph new --shape claim <name>` writes it into the right module with its metadata. Prefer the verb over
this page — a table here can drift, and the verb cannot.

## What working here teaches

- **The claim is the specification.** Write it first; the compile errors are the work list.
- **The item's shape is the meaning.** `fn(x) -> At` node, `fn()` statement (also a `()` node), `fn(x) -> bool` verdict, `struct` claim, `impl` edge, `tool` marker.
- **A blank is a type.** The rate is the worked case: `r <= 1/2` and `1 - r <= 1/2` are `2N <= D <= 2N`.
- **The CLI is the first probe.** `toolbox` and `flow` for the argument; `deps`/`rules` for the string edges.
- **A graph from elsewhere is still a graph.** `--graph` takes the shape the toolbox has, so a timing
  graph, a build plan or an agent's dependency list gets the same push, the same table and the same
  `--json`. `soc map plan --fit` in the FPGA checkout writes one; `maph flow --graph` reads it.
- **Generate, never transcribe.** The report, the Lean mirror, the toolbox table, the shader.
- **A check that cannot fail is decoration.** A claim that cannot fail is not a claim.
- **A window is a window.** Name the claim for the set the test checks, not the theorem you wish it were.
- **The boundary is "someone else proved this".** Cite the leaf; do not dress an assumption as a theorem.

## The format, short

`#[maph]` is the only attribute; the **item's shape** decides what it means. Primitives are `pub`: a primitive a caller
cannot reach is not one.

```
234 claims · 74 modules · 44 tools · 12 gates
```

![the critical line as light](docs/zeta-emission.jpg)

- 📖 the pitch: [docs/about.md](docs/about.md)
- 🎨 the rendered page: [docs/report.html](docs/report.html)
- 🧱 the refusals: [docs/why-no-mathlib.md](docs/why-no-mathlib.md), [docs/what-we-refuse.md](docs/what-we-refuse.md)
- 🕰️ the reasoning, in order: [docs/insights.md](docs/insights.md)
- 📐 geometric algebra on the GPU path: [docs/geometric-algebra.md](docs/geometric-algebra.md)
- 🧊 facet enumeration of the Bell local polytope, up to symmetry: [docs/facet-enumeration.md](docs/facet-enumeration.md)

Dedicated to the giants whose footsteps we follow: `maph cites` names every source, and the absences say the rest.

---

## 🧭 the method: compiler-guided proofs

The claim is the specification. Write it as a user would — imports, trait, assertions,
doctests — before the API exists. The compile errors are the work list, in dependency
order. Implement what they name, recompile, repeat.

This is faster than designing the vocabulary first, and it catches things a design never
would: the first run of `examples/odd_square_mod_eight` asked for exactly one missing
trait, and once that existed it exposed a latent bug in `Times`.

## The loop

0. 📄 **Copy the template.** [`crates/maph/examples/the_proof_format.rs`](crates/maph/examples/the_proof_format.rs) is
   the format with a finished theorem in it — vocabulary, premise, law, generic sentence, the instance list as a
   `#[maph]` statement, the oracle, and the `#[should_panic]` that proves the check can fail. Copy it to a new name,
   write your theorem, and `cargo run -p maph --example <name>`: a bin that builds has run its proofs, because every
   `#[maph]` body is a `const`. When it is right, move the pieces into `src/` — the vocabulary and the law by hand,
   the call sites with `rust-analyzer ssr` — and delete the copy.
1. ✍️ Write the claim as the user would write it. Do not stub the vocabulary —
   expect it **not** to compile.
2. 🧨 Compile. Read the errors as an ordered work list; they are the spec's
   shopping list.
3. 🧱 Implement only what the errors name.
4. 🔁 Recompile until the claim passes unchanged.
5. 🔬 Audit **value and shape** for every operation the claim used.
6. 🔒 Freeze each refusal as a `compile_fail` doctest.
7. 📝 Name claims by property, methods by action, attribution in docstrings.

## The audit

A value check is half a check. `Times` once computed `1 × 1` correctly and returned a
type with a hidden leading zero; every `count` assertion passed. The `bits` assertion is
what caught it.

```rust
pub const fn audit<A, B>()
where
    A: Shape + Gcd<B>,
    B: Shape,
    <A as Gcd<B>>::Output: Shape,
{
    let got = <<A as Gcd<B>>::Output as Shape>::COUNT;
    assert!(got == gcd::<A, B>(), "wrong value");
    assert!(
        <<A as Gcd<B>>::Output as Shape>::BITS == bit_length(got),
        "not canonical"
    );
}
```

- 📏 `BITS` counts constructors, so a leading zero always inflates it. That makes
  canonical form machine-checkable.
- 🧪 Spikes sweep wide by generating one `const _: () = audit::<…>();` per pair
  (528, 1024, and 997 pairs in the subtraction, gcd, and divmod sweeps).
- 🎯 Core keeps a targeted battery through the nasty cases: zero, `1 × 1`, borrow
  chains (`8 − 1`, `256 − 255`), and width boundaries.

## Blanks are types

When the vocabulary cannot reach the claim yet, do not delete the claim and do not
fake it. Represent the missing step as a named node with a status and a note saying
exactly what has to exist:

```rust
#[derive(ProofView)]
pub struct SquareRootErrorTerm {
    #[step] pub region: WiderZeroFreeRegion,
    #[detail] pub status: &'static str, // "blank"
    #[detail] pub note: &'static str,   // what has to exist next
}
```

- 🧷 The compiler still checks the *wiring*: every step consumes the previous type.
- 🕳️ The blank is a typed TODO with a position in the argument, not an absence.
- 🍃 Every leaf is one of three: **checked** (the tower proves it), **cited**
  (someone else did, with the source named), or **blank** (named, not yet known).
- ⚠️ Wiring is not entailment. `Node<Premise>` records that a premise was handed
  over; it does not check the conclusion follows. Say so in the docs.
- 🎯 Fill one and the compiler tells you what it unlocked.
- 🎨 `examples/generalized_riemann_hypothesis` is the worked example: a cited root,
  two wired steps, two blanks.

## When a premise feeds several steps

A typed chain cannot share a node: each nesting is a new type. When the argument
is a DAG, add a ledger — a mutable context with `node(kind, label)` and
`depends_on(node, premise)` — and build it in a `const fn` so capacity overruns
fail to compile.

- 🕸️ Ids let one premise feed several steps and one step take several premises.
- ⚠️ The ledger is untyped: it records that a premise was handed over, not that
  the conclusion follows. Keep the typed chain for the wiring guarantee and the
  ledger for sharing and rendering.
- 🎨 `ledger()` for a terminal, `mermaid()` for a viewer.
- 📏 Capacities are const generics; an argument that outgrows its ledger is a
  compile error, not a dropped edge.

## Sharp edges

These each cost real time; they are not hypothetical.

- **Symmetric impls overlap.** `(Twice<A>, B)` plus `(A, Twice<B>)` is
  `E0119` at `(Twice<_>, Twice<_>)`. Key every rule on the **first** operand's shape.
- **A textbook rule can loop.** `gcd(|a − b| / 2, b)` type-checks and then asks for
  itself when `b` is the larger number. Keep the **smaller** operand and put the
  half-difference in the larger one's place.
- **Overflow is not a diagnosis — in either direction.** `E0275` can mean the rule
  does not terminate *or* that a genuine search is deeper than the limit. Check
  termination first (a looping gcd rule overflowed 1024 pairs even at 4096), then
  measure depth (the primality search needs about √n and 65521 needs 4096). Raising
  the limit hides a loop; refusing to raise it blocks a search.
- **`where N < 16` is not Rust.** `where` takes trait bounds. Const parameters take no
  predicates. A range bound is a witness type with one impl per value, or a structural
  `Below` on the tower (eleven impls for any power-of-two ceiling).
- **Values can be generic; type positions cannot.** `const COUNT = 2 * N::COUNT`
  compiles in a const initializer and a const fn body. `[u8; N::COUNT]`, a const generic
  argument, and an inline `const {}` capturing a generic do not.
- **`for` loops are not const.** Use `while` and array writes; `Vec` is unavailable.
- **Refusal is silent by absence.** A missing impl is a refusal, but the diagnostic is
  `E0277` naming the trait — write a `compile_fail` doctest so the refusal is a claim
  rather than an accident.

## Faith

A checker proves a *statement*, not that the statement is the one you meant. No system
certifies its own consistency, Lean included. So the model is trusted on purpose.

What that trust owes in return:

- 🔬 Audits that compare against an independent oracle (a `const fn` over `usize`).
- 🔒 `compile_fail` doctests for every refusal.
- 📝 Prose that says "hand-written model of arithmetic" rather than implying verified
  arithmetic.

A green build is evidence, not proof of intent. Ask what the test would have caught.

### Deliberate non-compilation

Faith also means knowingly writing code that will not compile and reading the error
as guidance. There are two forms, and they must not be confused:

- 🔍 **The probe draft** — the claim written before its vocabulary exists. It is
  *expected* to fail, it is deleted or fixed once the work lands, and its value is
  entirely in the error list. `examples/odd_square_mod_eight` first failed on one
  missing trait and one wrong `Times` shape, in that order.
- 🔒 **The `compile_fail` doctest** — a refusal that is *supposed* to stay failing
  forever. It is a claim about what the system will not accept.

The rules that keep the two honest:

- ✅ A probe only counts if the final claim compiles **unchanged**. If the claim moved
  while the API was built, the probe proved less than it looked like it did.
- ✅ A `compile_fail` doctest only counts if the diagnostic names the intended
  symbol. A failure for a missing import or a typo is not a refusal.
- 🚫 Never leave a probe in the tree. A draft that fails on purpose is a tool; a draft
  that fails on accident is a broken build.

## Naming

- 🏷️ Claim by property: `SharesOnlyOne`, `DivisibleByEight`, `EightDividesOddSquareMinusOne`.
- ⚙️ Method by action: binary gcd, halving, peel-and-subtract.
- 📖 History in prose: "Stein's algorithm", "Euclid's remainder loop".
- 🚫 No eponyms in identifiers.

## When not to use

If no user code would ask for the feature, do not build it. Write the claim first; an
API with no claimant is a guess.

## Landing it

**A branch, a pull request, both checks, a squash merge.** `main` requires a pull request and the `gates` and `lean`
checks, with `enforce_admins` on, and `.githooks/pre-push` refuses a push whose remote ref is `refs/heads/main`.

`docs/report.html` and `pipeline/toolbox_generated.rs` are generated **and compared** by a gate, so two branches both
regenerate them and the second merge conflicts. Rebase and regenerate (`maph report`, `maph codegen`); never resolve
the generated page by hand.

## Traps this project has already paid for

Each line cost a session. Read them before adding a table, a macro, or a binding.

### 🧾 Tables

- **A table may hold a judgement, never a restatement.** `MARKERS`, `DECLARED`, `REFUSED`
  and `MODULE_SUBJECTS` were all transcriptions of things `impl`s and doc comments
  already said; each drifted. The test: *does the code already say this somewhere
  else?* `VERBS` was the last one, and it is gone: the clap tree is the list, and
  `maph schema` reads it.
- **Discover from the item, with `inventory`.** `#[maph]` on `impl Multiply` /
  `impl Unit` files the operand and the dimension, so the registry *is* the census and
  `holes()` compares the arithmetic against it. A macro cannot enumerate impls, but it
  sees each one as it is written.
- **A taxonomy may be hand-typed; its completeness must be gated.** Assigning
  `moment` to "Analysis" is a judgement; forgetting `log2` is not. Name the module in a
  test.
- **A const claim may only assert what a const can see.** A `const fn` over a link-time
  registry is a category error that only works while the data is hand-typed. Move the
  invariant into the suite.

### 🔤 Names

- **`stringify!` records spelling, not type.** `use Metres as Length` filed a unit
  called `Length` and `holes()` reported a hole that was not there. Record the last
  path segment; never alias a value that gets compared by name.
- **A box that cannot fail is decoration.** A number with no target beside it cannot go
  red. `assert!(MARKERS.len() >= 15)` on a `[_; 15]` is the `(12 = 12)` theorem.

### 🧩 Macros

- **Macro output is resolved in the caller.** `#[cfg(feature = "registry")]` in emitted
  code tests the *caller's* manifest — `unexpected cfg condition value` in every
  downstream build. Put the gate in a `macro_rules!` **defined in the defining crate**,
  where the body resolves at definition time.
- **A public macro needs a probe crate.** `pub(crate)` paths, feature cfgs and module
  names fail only downstream; `cargo test` inside the crate can never see it. Two
  defects hid behind that for weeks.
- **`pub` in a library erases `dead_code`** — the one move that trades a real check for
  nothing. `#[maph]` does *not* launder a leftover: the submission stringifies, it never
  constructs, so a private unused claim still warns.
- **A check whose absence is invisible is worse than no check.** A 54-line `const` probe
  block was cut by a later edit; two follow-up probes matched nothing and `cargo check`
  passing read as confirmation. Verify the check exists before trusting it.

### 📐 Shapes

- **A signature is a property of `(node, tree)`.** `ShaderNodeMath` has a hidden third
  input that only appears inside a `ShaderNodeTree`; fingerprint per container.
- **"Cannot be a const type" usually means "cannot be an `i64`".** The constraint is
  *exactness*, not *integrality*: rationals, `RootOfUnity`, and `#[symbol]` are three
  ways to be exact without a float. A general `SU(3)` element needs an **expression
  algebra over symbols** — a missing type, not a missing proof.
- **Splitting a claim into two integer statements is stronger than one complex
  statement.** `det M = det P · ω^Σe` is `matrix::determinant` plus a sum `mod 3`, both
  computable, and the complex number never appears.
- **The type a boundary shows is not always the type it stores.** A rotation socket
  displays an Euler and stores a quaternion; a dimension is two writes. Read the storage
  before calling two things the same.

### 📦 Shipping

- **Test the distribution artifact, not the build artifact.** Cargo's cdylib records an
  install name pointing into `target/`; copying it makes the host load a second set of
  statics and macOS kills the process with `Killed: 9` and no output. `otool -L` says it
  in one line. The wheel is the thing a user gets.
- **Validate with the tool that owns the schema.** `blender --command extension validate`
  caught a tagline over 64 characters *and* one ending in punctuation; `--command
  extension build` caught a wheel path relative to the wrong directory.

## A noun with a test is not a claim

A sentence in a `struct` name (`TheEighthTurnHasAnExactCosine`) is a **noun in the vocabulary**: it shows up in
`maph claims`, in the graph, and in the report beside real mathematics, and it means nothing. Split it:

- 🧮 **The trait and its impl are the mathematics.** `trait ExactTurn { const DOUBLED_COSINE_SQUARED: i64; }`,
  implemented for `Root<8>`, computed by a `const fn` inside the field.
- 🧪 **The long name is a `#[test]`.** `fn the_eighth_turn_has_an_exact_cosine()` asserts the computed constants.
  The sentence is the test; the check is the trait's evaluation.
- 🚫 **The refusal stays a `const fn` that panics** -- that is what lets the test fail at all.

Before writing a claim, ask what it would mean for it to be *false*. If the answer is "two numbers I typed could
disagree", delete one of the numbers instead: make it a const generic parameter, compute the other from it. That is
how `TheEighthRootHasOrderEight` and `TheRootsOfUnityCloseAt<F>` both died -- `Root<Q>` states the order once and
`cyclotomic(Q)` computes the polynomial, so there is nothing left to check and nothing to name.

### The sentence is a generic function, not a test about one type

`struct TheX;` + `impl TheX { witness() }` is a noun with a verb bolted on. The shape that replaces it has four
parts, and only the last is a test:

```rust
/// The law.
pub trait ExactTurn {
    const DOUBLED_COSINE_SQUARED: i64;
    const DOUBLED_SINE_SQUARED: i64;
}

impl ExactTurn for Root<8> { const ... = whole_square(twice_cosine()); ... }

/// The sentence, proved for every `T` with the law.
pub fn the_eighth_turn_has_an_exact_cosine<T: ExactTurn>(_: PhantomData<T>) {
    assert!(T::DOUBLED_COSINE_SQUARED + T::DOUBLED_SINE_SQUARED == 0, "...");
}

#[test] fn the_eighth_turn_has_an_exact_cosine() { ...::<Root<8>>(PhantomData); ... }
```

- 🧬 **A bound is the dependency.** `where T: SomeOtherLaw` is an edge the compiler refuses to skip; `needs = "X"` is
  a string nobody checks. A proof whose premise is missing does not compile, which is stronger than a graph that
  reports a dangling name.
- 🔁 **One body, every instance.** The function is written once and monomorphised per `T`; the `const`s it reads are
  evaluated during the build, so the check happens once per instantiation and never at test time.
- 🚫 **Refusal is `E0277`.** `the_eighth_turn_has_an_exact_cosine::<NotATurn>(PhantomData)` fails with
  "the trait bound `NotATurn: ExactTurn` is not satisfied" -- the same idiom as `Defined`, and the reason a
  `sentence!` const + test is *not* enough on its own: it cannot be generic.
- 🏷️ **The sentence names the function, the trait names the property.** A trait called `TheBlahDoesABlah` would put
  the noun back.
