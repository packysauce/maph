# maph

Somebody's hobby: translating existing mathematics into Rust, for fun.

The mathematics is not ours and is not new. Dirichlet settled primes in arithmetic
progressions in 1837; Euler had the case `q = 4` earlier; Madhava had `pi/4` around 1400.
The point is to take those results apart by hand — to write down what each step *is* in a
form a Rust compiler can check, and to find out where a type system runs out and has to
say "someone else proved this".

## What a proof looks like now

One attribute, `#[maph]`, and the shape of the item says what you are writing. A statement is a function whose body
is the mathematics:

```rust
#[maph]
fn the_odd_squares_are_one_mod_eight() {
    assert!(squared_mod_eight(3) == 1);
}
```

The macro writes the `const _: () = name();` that makes the compiler evaluate the body, the `#[test]`, the registry
entry and the Lean mirror. No struct to name the sentence, no `witness()` to call, no doctest repeating the call.
[`crates/maph/examples/the_proof_format.rs`](crates/maph/examples/the_proof_format.rs) is a runnable template with a
finished theorem in it: `cargo run --example the_proof_format`.

That boundary is the interesting part, and it turns out an SRE already has good words for
all of it:

| this repository | the day job |
|---|---|
| a claim is a type, satisfied when some value can be built | a schema |
| a gate that refuses to compile when the arithmetic is wrong | validation at write time |
| `carry all` breaking every claim on purpose | canaries — a check that cannot fail is not a check |
| the ledger: every receipt and what it stands on | an audit log |
| `#print axioms` in the generated Lean | a dependency audit |
| `carry verify` — six steps, one table | a health check |

Which is the honest pitch: the same instincts, pointed at arithmetic. Fail loudly, refuse
rather than guess, never let a check pass because it could not run.

## 📏 the standard it is held to

The working conventions live in [docs/style.md](docs/style.md), and `carry all` checks the parts of them
that a machine can see.

**One person's grokkability, not the world's.** Not "is this a contribution to mathematics",
and not "would a referee accept it" -- *can the person who wrote it read the whole thing and
believe it*. That is a lower bar than publication and a higher one than passing tests, and
it decides arguments the other two bars do not:

- a dependency is out if it makes the audit longer than one person can follow, however good
  the dependency is ([why no Mathlib](docs/why-no-mathlib.md));
- a claim is worthless if it cannot fail, because an unfalsifiable check reads as reassurance
  rather than evidence;
- a mistake gets written down rather than quietly fixed, because the ledger is the only part
  of this that cannot be re-derived from the code.

The phrase is packy's, and it is the best one-line description of the project anyone has
offered: **one redneck's grokkability.**

## 🙏 and whose mathematics it is

None of this arithmetic is ours. [docs/thanks.md](docs/thanks.md) names everyone the repository
cites, with what each one contributed to *this* code, and the list is drawn from the citations
rather than from memory. Euler, Dirichlet and Madhava are the load-bearing walls; the 2026
development and the people who checked it are why the last month's notes exist at all.

What is ours is small and it is stated plainly there: the shapes, the refusals, and the mistakes
written down.

- a statement not yet proved is a **type marked unproved**, never an axiom dressed as a
  theorem;
- a claim the compiler cannot fail is a **verification**, and says so, rather than
  borrowing the authority of a gate;
- every step names its supplier — a module and a gate, or a theorem and its author.

## 🎯 one theorem, two kernels

The clearest thing here is small and complete:

```text
every amount from two up is a sum of twos and threes
```

Two base cases (`2`, `3`), a universal step (adding one two keeps an amount payable), and
two kernels agreeing. The proof lives in the Rust type system — `coins::EveryAmountAbove`
and `coins::AddATwo` — and Lean gets the same statement with a parity split. Both are
inductions rather than sweeps, so it is the same statement being checked twice.

Its Frobenius number is `1`, which the type system also knows: `coins::Payable<1>` does not
build.

## 🎯 three stages, like a compiler back end

The Lean is a *product of lowering*, not a thing written down:

| stage | what it is | what it knows |
|---|---|---|
| **HIR** | the claims as Rust *types* — `Payable<N>`, `ValuesAreSigns<A>`, `Twice<N>`, and the derived `DirichletArgument` | generic, checked by the compiler, has no syntax |
| **MIR** | the recorded algebra — `expr::Term` and `expr::Formula`, built with the ordinary operators; leaves and nodes walked by a visitor | explicit, value-level, every operation a node |
| **back end** | `lean::Emitter` | the only place in the crate that knows the words `theorem`, `axiom` and `:=` |

Each stage drops something the one above had. HIR has generics and types; MIR has trees and
operators; the back end has syntax. That is the same trade rustc makes, and it buys the same
thing here: the claim cannot drift from what is emitted, because nothing is written twice.

## 🎯 the mechanism, in one paragraph

A **claim** is a statement wanting a proof. A **receipt** is a Rust value that proves one:
the claim becomes a type, the proof becomes a value of that type, and the claim holds
exactly when that type is **fillable** — when some value can be built that has it.
`False` is the claim with no makers, so no receipt for it can exist, and the compiler
refuses the build.

That is the whole mechanism. Everything else here exists to keep it honest.

A **claim** is a statement wanting a proof. A **receipt** is a Rust value that
proves one: the claim becomes a type, the proof becomes a value of that type, and
the claim holds exactly when that type is **fillable** — when some value can be
built that has it. `False` is the claim with no makers, so no receipt for it can
exist, and the compiler refuses the build.

That is the whole mechanism. Everything else here exists to keep it honest.

## 🎯 what it's for

Proofs are hard to read, and the difficulty is not only mathematical. So two
rules run through the code:

- 🗣 **Plain names, credited sources.** `SharesOnlyOne`, not `gcd == 1`; the
  algorithm is named in the docstring, not the identifier.
- 🕳 **Blanks are types.** What cannot be checked is a type with a status and a
  note saying what has to exist — never a silent assumption.

The aim is not to replace a proof assistant, and not to compete with one. It is a small
pseudo-DSL for writing proofs a person can follow: a claim as a type, a checker as the
compiler, and what a receipt stands on said out loud. When the tower runs out — and for
analysis it always does — the output is a named principle or a credited theorem, printed
where a reader can disagree with it. [What you can say today](docs/the-language.md)
is the honest grammar — including the sentences it cannot form yet.

The trust boundary is a build boundary:

```sh
cargo check -p maph --no-default-features   # the meat: claims, numbers, ordering
```

No `std`, no allocator, one build-time macro for spelling numbers. Renderers,
transcribers and the CLI live behind the `std` feature, because none of them
decide whether a claim holds.

## 👀 start here

- 🧾 **Read a proof** — `cargo run -p two_plus_two`. Twelve lines of claim, one
  of receipt, and a `False` that will not build.
- ⚖️ **The rule**, below — why a green build is not yet evidence.
- 🧠 **[How this got thought of](docs/insights.md)** — the moves behind the
  project, quoted rather than paraphrased.
- 🪜 **[The argument](docs/argument.md)** — how a claim you cannot prove becomes
  a graph of checked, cited, and blank leaves.

## 🧭 the routes

| route | what it hands the claim to |
| --- | --- |
| `typing` | the typechecker, as a value of a type |
| `numbers` | the compiler's own arithmetic, at compile time |
| `bounded N` | every value below `N`, swept while compiling |

The third exists because of what the first two cannot say. *For every number* is
not expressible, so the honest subset is, and the artifact says which one it is.

## 🗺 the map

| where | what it is |
| --- | --- |
| `crates/maph/` | the checker: claims, whole numbers as types, fractions, the written form, the transcriber |
| `examples/` | one proof per crate — several checkers side by side. Start with `two_plus_two`, or `bertrand_bounded` for the universal |
| `crates/maph-tactic/` | fuzzing a claim's callable twin, and the damaged siblings that should die |
| `sources/` | `claims.txt` — which claims get a receipt, and by which route |
| `lean/` | toolchain pin and lakefile only; `carry lean` writes the Lean, nothing Lean is committed |
| `lean/` | the verification corner: real Lean declarations, and the sheet they emit. Never needed to build or check |
| `docs/` | [argument](docs/argument.md), [surfaces](docs/surfaces.md), [running it](docs/running.md), [insights](docs/insights.md), [not yet](docs/not-yet.md) |
| `web/`, `blender/` | a side quest — see below |

## ▶️ run it

```sh
cargo run -p maph -- check    # transcribe, build the examples, break them
cargo run -p maph -- breakit  # just the broken variants
cargo run -p maph -- fuzz     # every mirror, compared with fuzz/report.json
cargo run -p maph -- ledger   # what each receipt stands on
cargo test                          # the harness's own tests

cargo run -p two_plus_two           # look at a proof
cargo run -p generalized_riemann_hypothesis   # a cited root, wired steps, named blanks
```

## ⚖️ the rule that makes it worth anything

A receipt that builds proves nothing on its own — the translation could be wrong
and still compile. So every receipt arrives with **broken variants**, and the
build must *fail* on each one. A claim whose broken variants also build is
reported **toothless**: a failure, not a pass.

Every receipt also arrives with a **control** — itself — which must build. If the
control fails, the run is worthless rather than green.

## 🎨 side quest

An art break, kept because it was fun: ζ drawn four ways in the browser and once
in Blender, to look at the picture in everyone's head. It is not part of the
checker and proves nothing.

![a vaporwave landscape of the zeta function](blender/preview.png)

[How it was made](docs/seeing-zeta.md) · [the flyable scene](blender/build_sheet.py)
