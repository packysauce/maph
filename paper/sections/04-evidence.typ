#import "../template.typ": facts, todo, grid

// §4 — Evidence
//
// Job: convince the reader that a green build is not the claim.
// Reader question: why should I believe a passing build?
// Evidence: the refusal catalogue and the mutation report.

= What makes a check evidence

A green build proves that a type was filled. It does not prove that the type was
the claim you meant. The translation could be wrong and still compile, and a
check that cannot fail reads as reassurance rather than evidence.

The crate's answer is to make every claim arrive with damage it must survive.

== Refusals are the load-bearing half

There are #facts.refusals.total programs in the tree whose only purpose is to not
build, spread across #facts.refusals.modules_with_refusals modules. They are not
hygiene tests. They are the evidence that the positive half means something: a
claim you cannot negate is a claim you have not stated.

Four shapes account for almost all of them.

#figure(
  grid(
    columns: (auto, 1fr, 1.15fr),
    head: ([shape], [what is refused], [example]),
    rows: (
      ([out of range], [a value the claim does not cover], [#raw("MiddleIsFixed<N>") refuses an odd `N`]),
      ([wrong kind], [two things that are not one space], [a value's minus added to a plane's minus]),
      ([false claim], [the type is empty], [`Payable<1>`, `SameRatio` on unlike ratios]),
      ([unbuildable], [the structure cannot exist], [subtraction below zero; a growing type]),
    ),
  ),
  caption: [The four refusal families, from `docs/what-we-refuse.md`.],
) <tab:refusals>

#figure(
  kind: "figure",
  supplement: [Figure],
  image("../figures/refusals.svg", width: 78%),
  placement: bottom,
  caption: [Programs that must not compile, by module. The densest module is the number tower, where subtraction has the most ways to go wrong.],
) <fig:refusals>

== Controls and damaged twins

Every receipt arrives with a *control* — itself — which must build, and a set of
damaged variants which must not. If the control fails, the run is worthless
rather than green. If a variant builds, the claim is reported *toothless*, and a
toothless claim is a failure.

#figure(
  grid(
    columns: (1.6fr, auto, auto, auto),
    head: ([claim], [cases checked], [mutants killed], [survivors]),
    rows: facts.fuzz.map(entry => (
      entry.claim,
      str(entry.checked),
      str(entry.killed.len()),
      str(entry.survivors.len()),
    )),
  ),
  caption: [The fuzz report as it stands: two callable mirrors, every mutant killed. The corpus is small, and saying so is part of the result.],
) <tab:fuzz>

The asymmetry is deliberate, and it is Wald's aeroplane run backwards. Wald said:
armour the places the returning planes were hit, because the planes hit elsewhere
did not return. This crate does not sample the planes that came back. It blows
holes in the sky until the only shapes left are the ones that cannot be shot
down. Every refusal is one hole; a proof is the exhaustion of the holes.

The honest limit is the same limit as the original: you cannot blow holes in an
unbounded sky. Each hole is exactly one negation, so the sky has to be described
in families — odd $N$, dimension not in $\{1, 2, 4, 8\}$, a minus from the wrong
place. Anything not yet describable as a family is still air.

The rule has already caught its own violations. An independent review of the
registry found claims whose witness nothing ever called, and checks that compared
a value to itself. A witness nobody calls is a check that cannot fail, whatever
its body says; the fix was to call every one, and the registry now marks the types
that are vocabulary rather than claims. The audit is not a one-time event. It is
the same question asked of the auditor.

#todo[
  Report the kill rate as a number, not a table of two rows. The fuzz corpus has
  two mirrors; the transcription pipeline breaks every generated claim. The paper
  needs the second number, and it needs to say who wrote the mutants.
]
