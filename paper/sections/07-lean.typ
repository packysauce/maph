#import "../template.typ": facts, todo, grid as rule-table

// §7 — Lean
//
// Job: explain what the second kernel buys, and exactly how little of it there is.

= Lean as a second opinion


#figure(
  kind: "figure",
  supplement: [Figure],
  grid(
    columns: (1fr, auto, 1fr, auto, 1fr),
    align: (center + horizon, center, center + horizon, center, center + horizon),
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[*HIR* — claims as types],
    text(size: 15pt)[$arrow.r$],
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[*MIR* — the recorded algebra],
    text(size: 15pt)[$arrow.r$],
    block(width: 100%, stroke: 0.8pt + rgb("#1d1d1d"), inset: 7pt, radius: 2pt)[*back end* — `lean::Emitter`],
  ),
  caption: [Three stages, each dropping something: generics, then types, then syntax. The claim cannot drift from what is emitted because nothing is written twice.],
) <fig:stages>

The direction is one way. The claims live in Rust; `carry lean` lowers a tree to
Lean and asks a kernel to accept the result. Lean never writes a proof that comes
back. That asymmetry is the design: the Rust side is primary, and Lean is a
second opinion on what Rust emits, not a place where proofs are authored.

What is being lowered is a proof, and the kernel is checking the translation rather
than trusting the translator — which is translation validation
@pnueli1998translation, made practical for a compiler by Necula
@necula2000translation.
Here the translator is `lean::Emitter` and the checker is Lean
@demoura2021lean.

A *checked* step becomes a theorem the kernel evaluates. A *cited* step becomes an
axiom with a source named in its doc comment. The module ends with

```lean
#print axioms infinitely_many_primes_in_each_class
```

so building the file prints the citation list. That is the audit this project
wanted: not "trust our ledger", but "here is the ledger, as the kernel counted
it". A step with no Lean rendering is a refusal — `carry lean` fails and names it
— so a step cannot quietly stop being exported.

#figure(
  rule-table(
    columns: (1.4fr, 1.6fr),
    head: ([claim], [how Lean sees it]),
    rows: facts.lean.map(entry => (entry.claim, entry.proof)),
  ),
  caption: [Every claim that currently reaches Lean, and the shape of its proof. #facts.lean.len() is a small number, and it is the honest one.],
) <tab:lean>

== Why there is no Mathlib

Mathlib is more trustworthy per line than this repository is: read by better
mathematicians, built on every change, depended on by thousands of projects
@mathlib2020. The absence is not a judgement about Mathlib. It is a claim about
scope.

The audit is only as long as the base. `#print axioms` on a theorem with no
dependencies names three axioms and stops. The same command on a theorem resting
on a million lines names three axioms *and* every definition upstream of them.
Not because the library is suspect, but because "I have checked this" quietly
stops being checkable by one person.

The second cost is the thesis. Import Mathlib and the proof becomes Lean's,
written from Mathlib's lemmas, with the Rust side demoted to a sketch. The
interesting sentence would evaporate.

So the dependency list stays empty while the goal is checking our arithmetic
independently. The moment the goal becomes proving the mathematics in Lean,
Mathlib is the first thing to add and the second thing to audit.

== What the reader carries

The written form is deliberately small. Run over a ladder of ordinary theorems,
the reader accepted five of nine and refused four by name — ordered relations,
biconditionals, and existentials are the shapes it does not know. It never
mis-read: every refusal was #raw("no shape for the goal of <name>"), and the build
stopped.

#todo[
  Re-run the ladder and report it as a table with the four refusals named. The
  current paragraph is a summary of a measurement that belongs in full.
]
