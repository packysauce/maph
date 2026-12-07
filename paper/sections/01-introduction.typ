#import "../template.typ": facts, todo, project

// §1 — Introduction
//
// Job: make the reader want §2.
// Reader question: why should I care about another hobby proof checker?
// Keep: one page. End with the four contributions and the non-goals.

= Introduction

Mechanised mathematics has a scale problem in both directions. A large formal
development is now tens of millions of lines: the 2026 Lean proof of the Riemann
hypothesis is reported at 175,187 modules and about seventeen million lines,
checked by a kernel and read by nobody. @tab:citations names its source, because
this report will not quote a number it cannot attribute. A textbook proof is four pages and read
by people, but its checking is social — a referee follows the steps and either
believes them or does not.

This report is about a third position, small enough to sit between the two. I
describe #project, a proof checker built out of the Rust compiler. A claim is a
statement the compiler evaluates. Most are sentences: one block of code that
fails the build when false and runs again as a test named after it. The
structural ones are types, proved by a value of that type, and a false claim is a
type with no value. Nothing in the trusted core is outside `core`: no standard
library, no allocator, and no dependency in the proof path.

The mathematics is not mine and is not new — Euler, Dirichlet, Gauss — and the
nearest modern formalisation already exists in Mathlib @loeffler2025zeta. What
this report is about is the craft around the arithmetic: how you know a check can
fail, what a refusal is worth, and what a weak type system can carry of a strong
proof. None of those questions needs a stronger logic. They need a discipline.

== Contributions

- *A mechanism small enough to audit.* The trusted logic is
  #facts.core.lines.claims lines in `claims.rs`; with the tower of whole numbers
  it stands on, #facts.core.total lines. This is not a proof assistant, and the
  point is that it does not need to be one.
- *A measured envelope.* #facts.stats.claims_checked checks among
  #facts.stats.claims_registered registrations, across #facts.modules.files
  modules: what stable Rust accepts, what it refuses, and the workaround each
  refusal forces.
- *A discipline that makes a green build mean something.* #facts.refusals.total
  programs that must not compile; damaged variants that must be killed; a control
  that must survive; and a *toothless* verdict for any claim whose damage also
  compiles.
- *An auditable boundary.* Every step of an argument is checked by a machine,
  cited to a person, or left blank with a name, and every claim that names a
  source carries that citation as a type.

== What this report is not

It is not a new proof assistant, and it does not claim to compete with one. It
contains no new mathematics: the theorems are Dirichlet's, Euler's, and Gauss's,
and the reader is owed that sentence before any other. It does not claim that
Rust is a better logic than Lean. It claims something narrower and, I think, more
useful: that a type system built for something else can carry a useful class of
proofs, and that saying exactly where it stops is part of the result.

#todo[
  Decide before the next draft whether the opening should be the 2026 proof (the
  scale argument) or the macaroni-art story (the attention argument). The current
  draft argues from scale; the essay argues from craft. Only one of them can be
  the first paragraph.
]
