#import "../template.typ": todo

// §10 — Limits
//
// Job: say the things a reviewer would otherwise say, first and better.
// This section is cheap to write and expensive to omit.

= Limits, and what would falsify this

The weaknesses, in the order a careful reader will find them.

- *One author, no users.* Every claim about readability is self-report, and
  nothing here has been given to a mathematician and watched. The case study in
  §7 is the closest thing to outside evidence in the tree, and it is still the
  author's own second project: it shows the analysis transfers, not that a
  stranger could use it.
- *Self-mutation.* The same person writes the claim and the damage it must
  survive, so the mutant set is not independent. Route-generated variants help;
  they do not make the oracle independent.
- *The corpus is small and arithmetic.* The analytic boundary does not move, and
  the crate's own notes say so. A reviewer is entitled to ask whether anything
  generalises past integer identities.
- *Grokkability is asserted, not measured.* "One redneck's grokkability" is a
  standard, not a result. It is the thesis of the project and it has no number.
- *Lean coverage is four claims.* That is a second opinion on a small sample, not
  cross-kernel validation.
- *The numbers drift.* The refusal count in the prose was stale by thirteen
  before this report started generating it. A paper that quotes a measurement it
  cannot regenerate is quoting a memory.

== What would falsify it

Three observations would do real damage.

1. A claim whose damaged variants all survive, and which the pipeline reports as
   green. That would mean the falsifiability discipline does not bind.
2. A claim the crate calls arithmetic that turns out to need analysis to state.
   That would move the boundary and shrink the useful class.
3. A reader who cannot follow a proof the crate calls readable. That would make
   the central standard a private preference.

The third is the one worth designing an experiment for, and the one this report
does not run. A small study would do: twelve to twenty participants, one Lean
proof, one receipt, one prose proof of the same statement; time to explain,
comprehension, and where they stop reading. Pre-register the questions and
publish the null result if it is null.

#todo[
  Decide whether the experiment belongs in this paper or the next one. It is the
  only thing here that can turn the thesis into evidence, and it is also the only
  thing that cannot be produced by reading the repository.
]
