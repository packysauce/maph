#import "../template.typ": facts, carried, todo, listing, muted

// §2 — The mechanism
//
// Job: teach the reader the whole trick in one page, with real code.
// Reader question: what actually does the checking?
// Keep: the coins theorem is the only example needed here.

= The mechanism

A *claim* is a statement that wants a proof. There are two ways to write one
here, and the difference between them is what a reader can do with the proof
afterwards.

The common one is a *sentence*: a function with no arguments and no return value,
whose body is the proof. The `#[math]` attribute writes both halves of it — a
`const` item the compiler evaluates while building, so a false statement fails the
build, and a `#[test]` with the sentence's own name, so `cargo test the_eighth_turn`
finds it. The author writes the test they wish they could write, and the compiler
answers with the nodes that are missing.

The other is a *claim type*: the statement becomes a type, the proof becomes a
value of that type, and the claim holds exactly when the type is *fillable* —
when some value can be built that has it. That is the propositions-as-types
correspondence @wadler2015propositions, with a type system that was not designed
for it. The core of the crate is written this
way, and so is any claim a proof has to compose with or hand to another checker.
A sentence cannot be nested inside another proof; a value can.


#figure(
  kind: "figure",
  supplement: [Figure],
  grid(
    columns: (auto, 1fr, auto, 1fr),
    column-gutter: 7pt,
    align: (right + horizon, center + horizon, center, center + horizon),
    text(size: 8pt, fill: muted)[sentence],
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[a block of assertions],
    text(size: 13pt)[$arrow.r$],
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[the build, or a named test],
    text(size: 8pt, fill: muted)[type],
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[a statement as a type],
    text(size: 13pt)[$arrow.r$],
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[a value of that type],
  ),
  caption: [Two ways to write a claim. Both stop the build when the statement is false; only the lower lane makes a value another proof can use.],
) <fig:mechanism>

`False` is the claim with no makers, so no receipt for it can exist.

#listing(
  "claims_false",
  caption: [The claim with no makers. A program that needs a value of this type does not warn; it stops.],
) <lst-false>

That is the type form, and it is the one this report means when it says
*receipt*. The receipt is not a flag or a certificate a checker inspects after
the fact: it is a value, and the compiler's obligation to produce it is the
check. A claim whose type has a maker is proved by holding one; a claim whose
type has no maker is refuted by the build.

The sentence form is the same principle with less furniture. There is no value to
hold and nothing to nest, so it is what most arithmetic here looks like; §3 shows
one, and the assertion inside it is the whole proof.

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

Keeping the checker small enough to trust is an old problem with a name.
Appel's foundational proof-carrying code asked what it takes to trust the checker
itself rather than the producer @appel2001foundational, and the answer was a logic
small enough to be written down.
This report's answer is smaller than a logic: a set of types, and a compiler
somebody else maintains.

#todo[
  Define *fillable* precisely enough for a sceptical reader, and say how it
  differs from *provable*. The current text uses the words as if they were the
  same; the crate's own documentation is careful to distinguish a type that has a
  maker from a proposition that is true in a model.
]
