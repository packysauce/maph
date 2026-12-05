# 🪜 the successor tower has a literature

The trick: **a number as a type by nesting the thing that makes the next one.** `Zero`, `Succ<Zero>`,
`Succ<Succ<Zero>>`, and arithmetic as trait impls that peel one layer per recursion. `answer.rs` walks a rung with
`Dim<N>` / `Dim<N + 1>`; the pattern underneath is a century and a half old and has been written in Rust many times.

Nobody should read this file as a claim of invention. It is here because the courteous thing to do with an idea you
cannot remember having is to write down where it came from.

## 🧮 where the idea actually starts

| source | what it is |
|---|---|
| **Peano**, *Arithmetices principia, nova methodo exposita* (1889) | the successor function as the primitive; `n + 1` is not a shortcut, it is the definition |
| **Dedekind**, *Was sind und was sollen die Zahlen?* (1888) | the same construction from sets, a year earlier |
| **Kiselyov, Lämmel, Schrijvers**, *Strongly typed heterogeneous collections* (Haskell Workshop, 2004) | `Zero \| Succ n` as a *type-level* natural, used to index heterogeneous lists |
| **`typenum`** (paholg, 2016 – ) | the Rust workhorse: type-level naturals, but **binary**, not Peano -- `UInt<UInt<UTerm, B1>, B0>` -- which is why it is fast and why it reads less like arithmetic |
| **`peano`** (crate) | the Peano version in Rust, `Succ<Zero>` and all, with `Plus`, `Pred`, `NonNeg`/`NonPos` |
| *Peano numbers as types and universal quantification*, Rust forum thread (2022) | `struct Succ<N>(N)` with `Plus` in a dozen lines, plus the observation that Rust has no way to say "only `Zero` and `Succ<N>` implement this" |

## 🫘 what is ours

- The **name** `beano` -- "binary peano" -- and its use for the `log2` bracket rather than for arithmetic
  (see [`beano-lineage.md`](beano-lineage.md)).
- The use of a rung as a **claim**: `TheLiftDoublesAndThenStops` is not "here is a type-level three", it is
  "the tower doubles and then stops", with `witness()` refusing if the constants move.
- The refusal to keep climbing: the tower caps at eight, and `TheDerivativeLadderDoesNotClose` says the next rung
  is not a number tower at all -- a map's derivative is a matrix, so the ladder leaves the naturals behind at the
  first step.

## ⚠️ what is unrecorded

The specific blog or Reddit post that prompted this -- the one about `succ(1)` in Rust's type system -- is not
recovered. It is probably one of the many "type-level Peano numbers in Rust" posts from 2019-2022. Not citing it is
worse than citing it wrongly only if the citation is invented; a named gap is honest and findable later.
