# What it would take to render every node to Lean

Measured, not estimated. Every claim below was checked against the toolchain in `lean/lean-toolchain`
(`leanprover/lean4:v4.36.0`) with `lake env lean`.

## 🧭 where we are

```
216 claims registered         the whole crate
  2 claims reach Lean         export::claims(), the "receipts"
 12 argument steps            the argument sheet
 30 theorem declarations      in lean/sources/Generated.lean
  0                     —     Lean impls for the claim algebra (True, False, And, Or, ForAll, Exists, Witnessed)
```

- The `lean` gate **does** run `lake build Generated`, so a type-incorrect term fails the build. That part is real.
- But what reaches the gate is a hand-written export plus two receipts. The claim *algebra* — the eight forms in
  `claims.rs` — has no Lean rendering at all, and `sheet::Proof` has no tactic arm: `Refl`, `Lemma`, `Hole`,
  `Var`, `Maker`, `Take`, and nothing else.

## 🎯 the thing that decides everything

A claim here is **not a theorem over ℕ**. It is a Rust type whose `witness()` asserts a **finite** list of facts —
four dimensions, a table of primes below a bound, a family of sequences at thresholds one to twelve. The *scope* of
the claim is exactly what the witness checks.

That matters because it makes the Lean side cheap. Verified:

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

1. **`Proof::Decide` in the sheet.** One new variant, one Lean arm emitting `by decide`, one round-trip case in
   `sheet`. This is the smallest thing that lets a claim reach Lean without a human writing a proof, and it is
   already verified above to compile.
2. **Emit one claim end to end.** Take `answer::TheLiftDoublesAndThenStops` — seven closed equations — render it
   through stage 1, and require `lake build` to accept it. That establishes the pattern with a real claim instead of
   a hand-written example.
3. **A finite-type spelling for windows.** A claim that sweeps `0..64` must be emitted as `∀ v : Fin 64`, not as
   `∀ v : Nat, v < 64 →`. Stage 0 above shows the first closes and the second does not. So the renderer needs the
   *bound* as well as the claim, which means the witness has to report the window it checks.
4. **`native_decide` for the large windows.** The Markov sweep is 3 families × 12 thresholds; `decide` will compile it
   but produce a large term. `native_decide` runs the compiled decider instead, and needs the same finite spelling.
5. **The remainder, by hand.** Whatever cannot be spelled finitely — `∀ x y, x + y = y + x` is the obvious one — has
   no decision procedure in either language. It needs `Nat.add_comm`, or induction, or `omega`. That is a human
   writing a proof, and no amount of codegen changes it.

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

The audit said the crate's mirrors were "not established" as a fraction. They are now measurable: `carry claims`
reports claims, and `proofcarry::registry::fuzzable()` reports claims with a mirror. The fuzz registry exists as of
`baf238b`, so the two numbers can be compared rather than guessed. As of that commit it is **1 of 217**, because the
function form of `#[math]` is new and nothing has been migrated onto it yet — the gap there is authoring, not tooling.
