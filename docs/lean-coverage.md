# What it would take to render every node to Lean

Measured, not estimated. Every claim below was checked against the toolchain in `lean/lean-toolchain`
(`leanprover/lean4:v4.36.0`) with `lake env lean`.

## 🧭 where we are

```
232 claims registered         `maph claims`
  4 claims reach Lean          the sheet's own top-level claims
 12 checked + 1 cited          the argument sheet (the cited row is the reciprocal primes' divergence)
 32 theorem declarations       `maph prove --list`, in lean/sources/Generated.lean
  0                     —      Lean impls for the claim algebra (True, False, And, Or, ForAll, Exists, Witnessed)
```

⚠️ This table used to say **216**, and that number was not a measurement of the crate: it was a measurement of
`src/` for `impl Claim` written on one line. Sixty-three generic claims -- `impl<const N: usize> ... Claim for`
spelled across two lines -- were never registered at all, so they were never counted, never rendered, and never
given a sentence. They are in now. Every figure above comes from a verb, so the way to check this page is to run it.
(216 was the non-vocabulary population at the time — 226 registered minus 10 vocabulary — not the registered total. The current split is 232 registered: 97 callable, 114 generic, 16 verdict mirrors, 5 vocabulary. The census is feature-independent: `cargo run -p maph --bin maph -- claims` prints that split with or without `--features fuzz`; only the fuzz targets themselves need the feature.

⚠️ And **232 is not the number of claims in the crate**. A claim written as a `#[maph] fn` is a **function node** and not a registry entry, so `maph claims` does not count it — `the_sine_vanishes_at_whole_turns` and `the_symbolic_negation_is_an_involution` are both callable, both checked on every build, and both absent from the 232. The `fn` form is the one the format recommends, which makes this the direction the discrepancy grows, and the number moves *down* as the crate gets more modern: converting `LogsAdd` and `LogsInvert` from `struct` claims to `fn` claims, so that a rule could call them, took this figure from 234 to 232 without deleting a single statement. `maph function --json` is the door that sees both: **254 nodes, 222 of them claims** by return type, 32 functions, 29 of those carrying an equation.)

- The `lean` gate **does** run `lake build Generated`, so a type-incorrect term fails the build. That part is real.
- But what reaches the gate is a hand-written export plus two receipts. The claim *algebra* — the eight forms in
  `claims.rs` — has no Lean rendering at all, and `sheet::Proof` has no tactic arm: `Refl`, `Lemma`, `Hole`,
  `Var`, `Maker`, `Take`, and nothing else.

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
