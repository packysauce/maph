# Not yet

Things the transcriber cannot carry, with the reason and what has been tried. A
refusal is always named — a quiet wrong answer is the only real failure here, so
nothing is ever guessed.

## Refused today

### Claims about every number

    add_comm : ∀ (a b : Nat), a + b = b + a

A receipt would have to be generic over a value, and there is no way to write that
as a Rust type. The attempt is still generated and still expected to fail, so the
day it starts building will be noticed rather than assumed.

Tried: `CanAdd<B>` bounds on type parameters — the two sides stay distinct
projections, so the compiler cannot unify them.

Next ideas: const generics with a bound on the index; unroll a small range and
record the range in the claim; carry the step case as its own receipt and assemble
the whole claim from it.

### Proofs with holes

A `sorry` appears as an assumption named `sorryAx`. The claim is refused and the
assumption is recorded, so it cannot quietly become a receipt.

### Negation

A proof of `¬P` needs to be a *type*, and the core currently spells it as a trait
(`Refutes<P>`), so there is nothing to render. The transcriber refuses it by name
rather than emitting a trait where a type belongs.

Next idea: make negation a type — `Refutes<P>` as a claim whose only maker takes
a `P` — which also matches how `Implies` will need to work for iff.

### Anything without a maker rule

The transcriber knows `And.intro`, `And.left`, `And.right`, `Or.inl`, `Or.inr`, and
reflexivity. Any other maker is refused by name rather than approximated.

## Known warts

Type aliases are transparent, so a diagnostic prints `Succ<Succ<Zero>>` where the
source said `Two`. The message itself is right — "cannot add `Count<4>` to
`Succ<Succ<Zero>>`" — but the numeral has been spelled out.

Making the numerals real types rather than aliases would fix the wording and cost
the step-by-step semantics, which is the thing worth keeping.

## Not attempted yet

- Numbers other than `Nat`.
- Claims about types themselves, rather than about values.
- Iff (`↔`): planned as two implication contracts rather than a third shape.
- The borrow-checking route: "each thing used exactly once" has no surface here yet.
- Reading the computable part of Lean for the `count` route from real definitions,
  instead of from literals written in the claim.
