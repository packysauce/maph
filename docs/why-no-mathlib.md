# 🚫 why there is no Mathlib here

Not an oversight. The dependency list in `lean/lake-manifest.json` has **zero packages**, and that is
a design decision with a price tag — written down here so the price is visible rather than implied.

## 📦 what is actually trusted

```text
  lean/sources/Generated.lean   generated, never committed's cousin: written by `carry lean`
  import Std                    Std and nothing else
  #print axioms                 propext, Quot.sound, Classical.choice
```

So the base is Lean core plus Std, and the audit in `#print axioms` means something precise: the
theorems rest on those three and no others. With Mathlib in the tree the same line would read *"and
whatever Mathlib assumes"* — a million lines of trusted code whose own audit nobody in this repository
would read.

## 💰 what the choice costs

Two things, both real.

1. **The Gauss identity cannot be stated in Lean here.** `tau * conj(tau) = q` lives in `Z[zeta_q]`,
   and Std has no cyclotomic integers. That is why [`export::gauss_lean`](../crates/proofcarry/src/export.rs)
   emits the character tables and their laws — checkable in `Nat` and `Int` — and then says in the
   generated file, in a comment, where the identity *is* proved instead. With Mathlib's `ZMod` and
   `Cyclotomic`, that line could be a theorem.
2. **Nothing about zeta itself can be stated**, so the Lean side can never carry the analytic claims;
   it can only re-check arithmetic that the Rust side already computed.

## 🧾 what Mathlib would buy

| with Mathlib | today |
|---|---|
| `Cyclotomic`, `ZMod` → the Gauss sum identity as a Lean theorem | a comment pointing at the Rust proof |
| `Complex`, `Zeta`, `LSeries` → statements about the actual objects of the subject | nothing above `Nat` and `Int` |
| `norm_num`, `omega`, `ring` beyond `decide` | `decide` and hand-written walks |
| Mathlib's `Nat.Prime`, `Nat.gcd` lemmas | our own `isPrime` by divisor search |

## ⚖️ what it would cost

- **the gate.** `carry lean` currently compiles in about a second. Mathlib is minutes and gigabytes of
  cache, on every clean machine, for a project whose loop is "change a type, watch the compiler
  answer". That trade changes the character of the work more than it changes the mathematics.
- **the thesis.** This repository exists to say *the proof is a Rust type and Lean is a second
  opinion*. Importing Mathlib makes Lean the authority and demotes the Rust side to a notation. The
  interesting claim would evaporate, and with it the reason for the whole construction.

## 🎯 so the rule

Keep the dependency list empty while the goal is **checking our arithmetic independently**. The moment
the goal becomes **proving the mathematics in Lean**, Mathlib is the first thing to add and the second
thing to audit — in that order, and with `#print axioms` re-run on every theorem that newly touches it.
