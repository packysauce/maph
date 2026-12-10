# What it would take to render every node to Lean

Measured, not estimated. Every claim below was checked against the toolchain in `lean/lean-toolchain`
(`leanprover/lean4:v4.36.0`) with `lake env lean`.

## 🧭 where we are

```
423 claims                     `maph deps` — 233 type-shaped (`maph claims` counts only those), the rest `#[maph] fn` statements
  0 claims carry `lean(...)`   the attribute's own statement slot, measured: `maph prove --list`
  4 claims are written by hand `pipeline/export.rs` — the sheet's four, which are not registry entries
 12 checked + 1 cited          the argument tree (the cited row is the reciprocals' divergence)
 33 theorem declarations       `maph prove --list`, in lean/sources/Generated.lean
  1 carries a claim's name     `FiniteClassIsBounded` — and its statement is `count <= 2 * count`
 28 fragments                  true arithmetic about a subject the theorem never mentions
```

⚠️ **A name is not a statement, and a theorem is not a receipt.** `CharactersOrthogonal` is a declaration in the
file and no claim in the crate; its body is `(1 + 1) = 2`. `FiniteClassIsBounded` *is* a claim's name and its body is
`count <= 2 * count`, which is arithmetic a finite class does not appear in. So neither matching the registry nor
checking the proof tells a reader what was established. Only the statement does, and 28 of the 32 do not have the
claim's.

⚠️ `maph claims` counts **one shape**, `ClaimSpec` (233). The population the graph is built from is both shapes, and
`maph deps` prints it: **423**. The 233 figure moves *down* as claims migrate to the `#[maph] fn` form — the form the
format recommends — so it is not a denominator anything should be divided by. Converting `LogsAdd` and `LogsInvert`
from `struct` claims to `fn` claims took it from 234 to 232 without deleting a statement.

- The `lean` gate **does** run `lake build Generated`, so a type-incorrect term fails the build. That part is real.
- But what reaches the gate is a hand-written export plus two receipts. The claim *algebra* — the eight forms in
  `claims.rs` — has no Lean rendering at all, and `sheet::Proof` has no tactic arm: `Refl`, `Lemma`, `Hole`,
  `Var`, `Maker`, `Take`, and nothing else.

## 🕳 what the fragments actually say

One of the twelve argument leaves, beside the step it is named for:

| the step (`progression::ARGUMENT`) | the theorem in the file |
|---|---|
| "every partial sum of that series stays above a half" | `PartialSumsClearOfZero : ∀ terms, terms + 1 <= 2 * (terms + 1)` |

It is true, it closes by `omega`, and it does not mention its subject. It is the "weaker shadow" the rule below
rejects, written one section before the rule.

Two of the three that used to be here are gone, and they are the pattern for the last one:

```lean
-- was: ∀ a : Nat, a % 4 < 4
theorem CharacterValues : ∀ a : Fin 4, (chi4 a = 0 ∨ (chi4 a * chi4 a) = 1) := by decide

-- was: (1 + 1) = 2
theorem CharactersOrthogonal :
    (chi4 0 + chi4 1 + chi4 2 + chi4 3) = 0
  ∧ (chi4 0 * chi4 0 + chi4 1 * chi4 1 + chi4 2 * chi4 2 + chi4 3 * chi4 3) = 2 := by decide

-- was: ∀ k, (2k+1)(2k+3) < (2k+5)(2k+3)
theorem PairsShrink : ∀ k : Nat, ((0 < 2*k+1 ∧ 0 < 2*k+3) ∧ 2*k+1 < 2*k+3) := fun k => by omega

-- was: ∀ terms, terms + 1 <= 2 * (terms + 1)
theorem PartialSumsClearOfZero : ∀ n : Fin 48, partialSumsClear n = true := by decide
```

`Fin 4` is the domain the claim actually has, `chi4` is the table the emitted file defines from
`QuadraticCharacter::VALUES`, `v = 0 ∨ v * v = 1` is "a sign" without needing a negative literal, and the two
equations are orthogonality at `q = 4`: zero against the principal character, norm `phi(4)` against itself. The
kernel checks both and `#print axioms` still names only `ReciprocalPrimesDiverge` among the non-standard axioms.

The last one is a **computation** rather than a formula: `partial_sums_clear` is a `-> bool` node, and the Lean
side gets its body as a `def` — the same `(numerator, denominator)` recurrence in `Nat`, unreduced so the kernel can
evaluate it. That is the one case where both kernels run the same code rather than the same statement, and it is
why it closes: no `Rat`, no lemma, `decide`.

Two implementations of one recurrence is a drift waiting to happen, so `tests/cross_kernel.rs` compares them at every
index the claim covers: Rust's reduced `partial_sum` against Lean's unreduced `partialSums`, cross-multiplied, with
the comparison done in Lean because only Lean has the bignums. It caught the first version: the Lean `def` counted
*nonzero terms* while `partial_sum` counted the series' index, so `partialSums 5` was `789/945` and `partial_sum(5)`
was `13/15` — the same numbers at different places, and the old check (`2 * p > q`) agreed at both by luck.

`1/(2k+1) - 1/(2k+3) > 0` over `Rat` is the same fact and does not close — `decide` cannot reduce `Rat`'s `/` and
`<`, and `positivity` does not reach a difference of two quotients. The cross-multiplied form is not a convenience;
it is the form a second kernel can check.

## 🔗 the shape match: binders, premises, subjects

Rust spells `∀` three ways and Lean one, and the three Rust spellings are what the claim graph is built from:

| | Rust | Lean |
|---|---|---|
| finite ∀ | `ForAll<N, F, P>` — a tuple of proofs, one per index | `∀ (i : Nat), i < N → P i` |
| unbounded ∀ | not sayable — "the sweep or the citation" (`the-language.md`) | `∀ x : T, P x` |
| premise | `where ExponentialAt<N, D>: Defined` | a hypothesis `(h : …)` |

A declaration is therefore **already** `∀ params, premises → conclusion`, and Lean is the only dialect that can finish
it, because the unbounded quantifier is the word Rust's grammar does not have.

Nothing records it. `ClaimSpec` carries the name, the sentence, the edges and the citation — not the generics, not the
`where`. The macro has `syn::Generics` in hand for every `#[maph]` item, and `maph bounds` already asks the compiler
for the predicate and writes it into the source. So the material for an accurate statement is in the tree and is
dropped at registration.

That is what the twelve argument leaves got wrong, and the fault is mechanical rather than mathematical. A statement
built outside the declaration's binders may quantify over any variable at all, which is how `CharacterValues` became
`∀ a : Nat, a % 4 < 4` and `CharactersOrthogonal` became `(1 + 1) = 2`. Bind the statement to the declaration's own
variables and both are typos, refusable without a proof of anything.

The three matches, cheapest first:

| match | shape | what it refuses | state |
|---|---|---|---|
| domains | `Domain` on the binder; `Bounded` generates `n < q`, `Finite` gives `Fin q` | a `Nat` silently standing in for a `usize`, which is a stronger statement | **landed** |
| subjects | `Kind::Named` → a call to a `def` in the emitted file; an undefined name fails `lake`, with Lean's own message | a statement about a function the kernel does not have (`chi4`) | **landed** |
| premises | a `where` predicate → a hypothesis, with a policy for `Sized`/`Copy` noise | a conclusion stated without the guard that makes it true | open |

The domain half is in the IR now: `Domain::{Unbounded, Bounded, Finite, Directed, Typed}`, on the binder rather than
on the type, because `Bounded` and `Finite` are different **statements** and not two spellings of one. `Directed` is
what made `Ty::Int` necessary: `ReversalFlipsTheSign` says "the opposite integer" and the IR had no integer to say
it with.

One decision before any of it: `const N: usize` is bounded and `Nat` is not, so `∀ N : Nat` is **stronger** than the
Rust schema. Take the stronger statement and write `N < 2^64` as a premise where a claim needs it. `Fin (2^64)` would
put the bound in every binder and make every statement noisier than the mathematics.

## 🎯 the thing that decides everything

A claim here is **not a theorem over ℕ**. It is a Rust type whose `witness()` asserts a **finite** list of facts —
four dimensions, a table of primes below a bound, a family of sequences at thresholds one to twelve. The *scope* of
the claim is exactly what the witness checks.

> **A correction, because the first version of this section was wrong.** It argued that the Lean side is cheap
> because every claim is a finite check, and offered `by decide` over the window as the route to coverage. That is a
> **beano trick**: re-running the same 64 enumerations in a second kernel proves nothing a reader cares about, and it
> is the crate's own "a rut looks like a footstep" failure — the brute scan wearing Bresenham's clothes.
>
> The rule is not "is the witness finite" but "**is the claim itself finite**". Two cases, and they are not the same:
>
> - `D_VALUES` is twelve discriminants and the claim is *about those twelve*. Enumerating them **is** the
>   statement, and `decide` is authentic there.
> - `∀ v : Nat, v ≠ 0 → v % v = 0` is a statement about every natural. The window is a **weaker shadow** of it. Emitting
>   the shadow and proving the shadow is not coverage; it is a proof of something nobody asked about.
>
> So for a general claim, Lean's job is the statement **behind** the silhouette — which is exactly the part Rust
> could not reach. The whole value of the second kernel is the infinite domain. Proving the finite part twice is
> waste; proving the infinite part is the point.

What follows is still worth having, but read it as *the shape of the proof term*, not as a coverage strategy:

```lean
-- a finite conjunction of closed facts, which is what most witnesses assert
theorem finite_conjunction :
    (1 : Nat) = 1 ∧ (2 : Nat) = 2 ∧ (4 : Nat) = 4 ∧ (8 : Nat) = 8 ∧
    (2 : Nat) = 2 * 1 ∧ (4 : Nat) = 2 * 2 ∧ (8 : Nat) = 2 * 4 := by
  decide
```

`decide` closes it. Both kernels run the same check, so this is authentic rather than a fudge — the Lean proof is the
same finite verification the Rust `const fn` performed, executed by a different kernel.

A swept window works the same way **if the domain is spelled as a finite type**:

```lean
theorem window_as_finite_type : ∀ v : Fin 64, (v : Nat) % (v : Nat).max 1 = 0 := by
  decide
```

Both of those compile today.

## 🧨 the boundary, before and after Mathlib

The first version of this document said the window could not be proved, because the tactics that split a `Nat`
window are not in core Lean. That was a fact about the *toolchain we had*, not about the mathematics. Mathlib is now
a lake dependency (`[[require]] mathlib v4.36.0`, pinned to the same toolchain), and the claim that failed compiles:

```lean
import Mathlib

theorem reflexive_on_nat : ∀ v : Nat, v < 64 → v % v.max 1 = 0 := by
  intro v hv
  interval_cases v <;> decide
```

And with a library rather than a limit, the general statement does not need the window at all:

```lean
theorem reflexive_everywhere : ∀ v : Nat, v ≠ 0 → v % v = 0 := by
  intro v hv
  exact Nat.mod_self v
```

That is the difference the library makes, and it changes the route: a window is what a Rust `witness()` can check,
but it is **not** what the claim means. So the staged route below should prefer the general statement where a lemma
exists, and fall back to the window only where it does not.

`lake update` fetched 9,117 prebuilt oleans from the community cache, so this costs disk and a one-time download, not
a multi-hour build. `lean/.lake/` is 7.3 GB and gitignored; only `lakefile.toml` and `lake-manifest.json` are tracked.

## 🪜 the staged route

Each stage ends with `lake` accepting strictly more than the stage before.

1. **`Proof::Decide`, and a shape for it to be about.** Done. The variant renders to `by decide`; `Shape::Nodup`
   carries a list **as data**, so the statement is generated from the crate's own constant. The first attempt used
   `Shape::Same(Nat::Lit(12), Nat::Lit(12))`, emitted `theorem … : (12 = 12) := by decide`, and `lake` accepted it —
   a tautology, and this document's own beano trick in a new place. The fix was not to abandon `decide` but to give
   it a subject:

   ```lean
   theorem discriminants_are_distinct :
       ([-11, -8, -7, -4, -3, 5, 8, 12, 13, 17, 24, 28] : List Int).Nodup := by decide
   ```

   Accepted by `lake`, and the twelve numbers travel from `kronecker::D_VALUES` through `Shape::Nodup` into the
   statement, so a discriminant cannot be right in Rust and wrong in Lean. An empty list is **refused** by the
   renderer, because it is trivially distinct and would be a tautology wearing a proof.
2. **Emit one claim end to end.** Take `answer::TheLiftDoublesAndThenStops` — seven closed equations — render it
   through stage 1, and require `lake build` to accept it. That establishes the pattern with a real claim instead of
   a hand-written example.
3. **Emit the general statement, not the window.** For a claim of the form `∀ n, P n` the Lean statement is
   `∀ n, P n` and the proof is a lemma or an induction. `reflexive_everywhere` above is the worked example: three
   lines, `Nat.mod_self`, and it says something — where sixty-four `decide` cases said nothing.
4. **`native_decide` where the table is large and real.** The Markov sweep is three families × twelve thresholds; if
   that table is what the claim asserts, `native_decide` runs the compiled decider instead of producing a huge term.
   Justified only under the same test: is the table the statement, or a shadow of it.
5. **The rest, by hand, and that is the whole of the remaining work.** `∀ x y, x + y = y + x` needs `Nat.add_comm`
   named; a Grothendieck-style argument needs the construction. A codegen step can hand over a tactic; it cannot
   hand over the idea being impressed. This stage is not a failure of tooling — it is where the mathematics lives.

## ✅ what this means for "the whole tree to Lean"

- **Reachable automatically**: every claim whose witness asserts finitely many closed facts, and every window claim
  once its bound travels with it. On the evidence of the crate, that is the large majority — most witnesses here are
  table sweeps, not inductions.
- **Not reachable automatically**: claims that are universally quantified over an infinite domain. `transposes`
  already shows the shape of the answer — `Proof::Lemma("Nat.add_comm")` — and the lemma has to be named by a person,
  because choosing the lemma is the mathematics.
- **The honest limit is now mathematics, not tooling.** With Mathlib in, `interval_cases`, `omega`, `linarith` and
  `nlinarith` are all available, so a finite check and a bounded window are both dischargeable automatically. What is
  left is a genuine choice of lemma: `∀ x y, x + y = y + x` still needs `Nat.add_comm` *named*, because choosing the
  lemma is the mathematics. A codegen step can supply the tactics; it cannot supply the idea she is impressing.

## 📝 one correction to the audit

The audit said the crate's mirrors were "not established" as a fraction. They are now measurable: `maph claims`
reports claims, and `maph::registry::fuzzable()` reports claims with a mirror. The fuzz registry exists as of
`baf238b`, so the two numbers can be compared rather than guessed. As of that commit it is **1 of 217**, because the
function form of `#[maph]` is new and nothing has been migrated onto it yet — the gap there is authoring, not tooling.
