#import "../template.typ": facts, todo, grid

// §5 — Where it stops
//
// Job: state the boundary before a reviewer states it for you.
// Reader question: where does the trick break?

= Where the language stops

The boundary is not an accident of effort. It is drawn by the type system, and
it can be described exactly.

== Three meanings of *for all*

The same English sentence covers three different quantifications, and a checker
that does not say which one it means is not saying anything.

#figure(
  grid(
    columns: (auto, 1fr, 1fr),
    head: ([quantification], [what it buys], [what it costs]),
    rows: (
      ([$forall n : "usize"$], [totality, checked by the compiler], [$2^64$ values, not $NN$]),
      ([$forall N, exists p > N$], [constructive and runnable], [the witness must be built]),
      ([$not exists "largest"$], [smallest to state], [produces nothing to run]),
    ),
  ),
  caption: [Three quantifications. A runnable proof uses the second; a checker can only check the first.],
) <tab:quantifiers>

This is where most of the paper's honesty has to live. A `const fn` that returns
`Option` and never returns `None` proves the first row over `usize`. Lean's
`forall n : Nat` is the third kind of thing: an inductive type, generated rather
than enumerated. The two sides can agree on the English sentence and disagree on
the mathematics underneath it.

== Types cannot loop, values can

A recursion whose type grows has no frame to reuse and no signature to satisfy,
so the compiler stops it before the stack is ever a question.

```text
Twice<T> for a generic T            ok, the tower grows one level at a time
Twice<{ 2 * N::COUNT + 1 }>         E0747, the type cannot be written
fn f<T>(t: T) -> impl Sized         E0720, the opaque type keeps expanding
    { f(Twice(t)) }
```

Every unbounded thing in the crate therefore lives in a `const fn` body as a
`usize`, never as a growing type. Computation runs down the tower to a value;
only a type parameter may go the other way. The valve is one-way, and it is
narrower than *type and value are interchangeable*: applying a type parameter is
free, putting a computed const into a type position is closed.

== What is refused today

- *Unbounded identities.* `add_comm : forall a b, a + b = b + a` is sayable and
  not provable generically. The binary tower checks it for every pair you name;
  the unbounded form needs `generic_const_exprs`, which is not stable.
- *Negation as a type.* #raw("Refutes<P>") is spelled as a trait, so there is nothing
  to render. A type-shaped negation would be a claim whose only maker takes a
  `P`.
- *Proofs with holes.* A `sorry` arrives as an assumption named `sorryAx`. The
  claim is refused and the assumption is recorded, so it cannot quietly become a
  receipt.
- *Anything without a maker rule.* The transcriber knows conjunction, disjunction,
  reflexivity and application. Every other maker is refused by name rather than
  approximated.

#todo[
  Say what would unlock each refusal, in order, and which one is worth building
  next. The `not-yet` notes have the reasoning; the paper needs the ordering and
  the price.
]
