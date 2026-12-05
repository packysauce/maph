#import "../template.typ": facts, carried, todo, listing

// §2 — The mechanism
//
// Job: teach the reader the whole trick in one page, with real code.
// Reader question: what actually does the checking?
// Keep: the coins theorem is the only example needed here.

= The mechanism

A *claim* is a statement that wants a proof. A *receipt* is a Rust value that
proves one. The claim becomes a type, the proof becomes a value of that type, and
the claim holds exactly when the type is *fillable* — when some value can be
built that has it.


#figure(
  kind: "figure",
  supplement: [Figure],
  grid(
    columns: (1fr, auto, 1fr, auto, 1fr),
    align: (center + horizon, center, center + horizon, center, center + horizon),
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[a sentence],
    text(size: 15pt)[$arrow.r$],
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[a Rust type],
    text(size: 15pt)[$arrow.r$],
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[a value of that type],
  ),
  caption: [The shape of a claim. The build fails when the middle box cannot be filled, which is what makes the right-hand box evidence.],
) <fig:mechanism>

`False` is the claim with no makers, so no receipt for it can exist.

#listing(
  "claims_false",
  caption: [The claim with no makers. A program that needs a value of this type does not warn; it stops.],
) <lst-false>

That is the whole mechanism. Everything else in the crate exists to keep it
honest. The receipt is not a flag or a certificate that a checker inspects after
the fact: it is a value, and the compiler's obligation to produce it is the
check. A claim whose type has a maker is proved by holding one. A claim whose
type has no maker is refuted by the build.

== One theorem, two kernels

The smallest complete example is Frobenius for two and three.

#carried(
  statement: [
    Every whole number $n >= 2$ is $2a + 3b$ for some whole $a$ and $b$; the
    number $1$ is not.
  ],
  by: [@lst-change and @lst-payable],
  route: [numbers],
  status: "checked",
)

The arithmetic is an induction rather than a search: two is payable, three is
payable, and every amount above three is two more than an amount already payable.
The recursion *is* the proof.

#listing(
  "coins_change",
  caption: [The induction, as a `const fn`. The `None` arm is the Frobenius number, and it is reachable only at one.],
) <lst-change>

The claim is a type parameterised by the amount, and its witness calls the
function that computes the change.

#listing(
  "payable_impl",
  caption: [The receipt. `witness` either hands over the value or panics, and const evaluation turns the panic into a build error wherever the claim is used in a const context.],
) <lst-payable>

The integer `1` is the interesting case. `Payable<1>` has no receipt, and the
refusal is a doctest that must keep failing:

```rust
// compile_fail
const GAP: Payable<1> = Payable::<1>::witness();
```

A reader who wants to know whether this is a real gate can delete the induction
and watch the crate stop building. That is the test the rest of this report is
about.

== What has to be trusted

The logic of claims — `False`, `True`, conjunction, disjunction, implication,
refutation, equality — is #facts.core.lines.claims lines. The tower of whole
numbers that the arithmetic stands on adds #facts.core.lines.binary lines, and
the bridge to `core::cmp::Ordering` another #facts.core.lines.order. The three
files compile with `--no-default-features`: no standard library, no allocator,
and one build-time macro.

Everything that renders, transcribes, or touches a file lives behind the `std`
feature, because none of it decides whether a claim holds. That separation is the
trust boundary, and it is a build boundary rather than a convention.

#todo[
  Define *fillable* precisely enough for a sceptical reader, and say how it
  differs from *provable*. The current text uses the words as if they were the
  same; the crate's own documentation is careful to distinguish a type that has a
  maker from a proposition that is true in a model.
]
