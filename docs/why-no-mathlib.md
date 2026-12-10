# 🚫 why nothing here imports Mathlib

Mathlib **is** in the build: `lean/lakefile.toml` requires `leanprover-community/mathlib` at the same pin as
`lean-toolchain` (`v4.36.0`), and `lean/lake-manifest.json` resolves **9 packages** — `mathlib`, `plausible`,
`LeanSearchClient`, `importGraph`, `proofwidgets` and the rest. The generated file imports `Std` and nothing
else (`lean/sources/Generated.lean`, first line; the shim imports `Lean`), and **no line of this repository's
proofs passes through a Mathlib lemma**. That is the claim on this page, and it is narrower than the one the
title used to make.

## 👣 the asymmetry being exploited

packy's sentence, and it is the whole premise: **it took energy to make the footsteps, and following them
costs less.** That is not a metaphor, it is the only reason any of this is possible.

A proof is a **witness**, and checking a witness is cheaper than finding one. Dirichlet did not know the
way through; he found it. Once found, every step justifies itself locally — a claim is checked against its
own statement and its own premises, never by re-deriving the trail — so the trail can be replayed in an
order the finder never had. That is why seventeen million lines can be *read by a person at all*, and why
this crate's audit is linear in the claims rather than exponential in the search.

The toolbox graph is that idea made explicit. Its `needs` edges **are** somebody's footsteps; `maph
toolbox` replays them, and the frontier — the tools with nothing in front of them, as the verb prints it — is
exactly where the trail stops. Everything the graph "decides" is derived from energy somebody else spent.

And the one caution, because the exploit is only safe if you can tell a footstep from a rut: **a worn
groove looks the same as a trail.** Bresenham's line is cheap and skips the corner; the brute scan is
expensive and sound. Half of this repository's discipline — count rather than sample, make every assertion
able to fail — exists to tell those two apart. Energy spent is evidence that *something* was there, not
that it led anywhere.

## 📦 what is actually trusted

```text
  lean/sources/Generated.lean   written by `maph lean`, and gitignored
  import Std                    Std and nothing else
  #print axioms                 propext, Quot.sound, Classical.choice
  lakefile.toml                 mathlib required and pinned; not imported by the generated file
```

**Say the true thing first: Mathlib is more trustworthy per line than this repository is.** It has been
read by far better mathematicians than either author here, it is built and checked in CI on every
change, and thousands of projects depend on it. Nothing below is a claim about competence, and any
version of this page that reads as "we don't trust Mathlib" is wrong.

The claim is about **scope**, in two parts.

**1. The audit is only as long as the base.** `#print axioms` on a theorem with an empty dependency
list names three axioms and stops. The same command on a theorem resting on a million lines of library
names three axioms *and* every definition upstream of them -- not because the library is suspect, but
because "I have checked this" quietly stops being checkable by one person.

**2. The interesting sentence would change.** Here the point is not trust at all. This repository says
*the proof is a Rust type and Lean is a second opinion*. Import Mathlib and the proof becomes Lean's,
written from Mathlib's lemmas, with the Rust side demoted to a sketch. That is a perfectly good project
-- it is just a different one, and it would no longer be the sentence on the tin.

## 💰 what the choice costs

Two things, both real.

1. **The Gauss identity cannot be stated in Lean here.** `tau * conj(tau) = q` lives in `Z[zeta_q]`,
   and Std has no cyclotomic integers. That is why [`export::gauss_lean`](../crates/maph/src/pipeline/export.rs)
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

- **the gate.** `maph lean` currently compiles in about a second. Mathlib is minutes and gigabytes of
  cache, on every clean machine, for a project whose loop is "change a type, watch the compiler
  answer". That trade changes the character of the work more than it changes the mathematics.
- **the thesis.** This repository exists to say *the proof is a Rust type and Lean is a second
  opinion*. Importing Mathlib makes Lean the authority and demotes the Rust side to a notation. The
  interesting claim would evaporate, and with it the reason for the whole construction.

## 🎯 so the rule

Keep `import Std` on the generated file while the goal is **checking our arithmetic independently**. The
dependency may sit in the build — it does, pinned, resolved, cached — but a proof that routes through a Mathlib
lemma is a proof about Mathlib's objects, and the sentence on the tin stops being true. The moment the goal becomes
**proving the mathematics in Lean**, the first import goes in the first line of a generated file and `#print
axioms` is re-run on every theorem that newly touches it — in that order.
