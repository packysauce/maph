# Not yet

Things the transcriber cannot carry, with the reason and what has been tried. A
refusal is always named — a quiet wrong answer is the only real failure here, so
nothing is ever guessed.

## Refused today

### Claims about every number

    add_comm : ∀ (a b : Nat), a + b = b + a

(Not a starter claim — `sources/Starter.lean` keeps one honest hole instead,
`four_plus_four`. This is the boundary it stands for.)

A receipt would have to be generic over a value, and there is no way to write that
as a Rust type. The attempt is still generated and still expected to fail, so the
day it starts building will be noticed rather than assumed.

**Carried, as a bounded sweep.** `transposes` is checked for every pair below a
declared bound, and the artifact says so:

    pub const BOUND: usize = 16;

    const _: () = { /* every pair below BOUND, while compiling */ };

That is a real check of a real subset, not a proof of the whole.

**Still refused: the unbounded form.** The attempt is written as const parameters,
which is as close as Rust can get:

    pub const fn add_comm<const A: usize, const B: usize>() -> SameNumber<{ A + B }, { B + A }>

and it fails with "generic parameters may not be used in const operations" — the
arithmetic over symbolic numbers (`generic_const_exprs`) is not stable.

Tried: `Succ`-built numerals with a `CanAdd` trait so trait search could add them.
That worked and was abandoned: it was re-deriving arithmetic rather than using the
arithmetic Rust already has.

Next ideas: unroll a small range and record the range in the claim; carry the step
case as its own receipt and assemble the whole claim from it.

### Proofs with holes

    four_plus_four : 4 + 4 = 8 := by sorry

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

## Boundaries that are Rust's, not ours

Operators cannot appear in a `const fn` body: an operator is a trait method call,
and const trait methods are not stable. This is why numbers are Rust's primitives
with the arithmetic in the type, rather than a numeric tower with operator surface
syntax. `num_traits` shows the same shape — it is excellent vocabulary for generic
numeric code, and it has no `const fn` anywhere.

## Not attempted yet

- Numbers other than `Nat`.
- Claims about types themselves, rather than about values.
- Iff (`↔`): planned as two implication contracts rather than a third shape.
- The borrow-checking route: "each thing used exactly once" has no surface here yet.
- Reading the computable part of Lean for the `count` route from real definitions,
  instead of from literals written in the claim.
