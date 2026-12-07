#import "../template.typ": facts, todo, grid

// §4 — Evidence
//
// Job: convince the reader that a green build is not the claim.
// Reader question: why should I believe a passing build?
// Evidence: the refusal catalogue and the mutation report.

= What makes a check evidence

A green build proves that a check passed. It does not prove that the check was
the claim you meant @papadakis2018mutation. The translation could be wrong and still compile, and a
check that cannot fail reads as reassurance rather than evidence.

The crate's answer is to make every claim arrive with damage it must survive.
Mutation analysis is the established name for that move, and it has a long
literature @jia2010mutation @papadakis2018mutation.
What it usually measures is a *test suite*: a program under test, and mutants of
the program that the tests should catch.
Here the thing being mutated is the claim, and the verdict is a build rather than
a coverage score.

The closest published work aims mutation at the oracle itself rather than at the
code @du2026measuring, and asks how much a relation actually proves
@metamorphic2026.
This report makes the same move and reports the consequence in the strictest form
available: a claim whose mutants all survive is a *failure*, not a low number.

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

The rule has already caught its own violations. A review of the registry found
witnesses nothing ever called, and checks that compared a value to itself; a witness
nobody calls is a check that cannot fail, whatever its body says. Those were fixed
and the registry now marks the types that are vocabulary rather than claims.

That was the author auditing the author, which is the weakest form of the test.
The next section is the stronger one.

== What an outside audit found

The disciplines above are the author checking the author.
A stronger test is a reader given only a brief and the tree.
One was: a review agent with no write access and one instruction — separate a claim
whose witness *cannot fail* from a claim whose doc comment states more than the
witness checks — run across the crate on 6 December against the commit this draft
describes.

It read #facts.audit.examined claims.
#facts.audit.true were sound and the check bit.
#facts.audit.vacuous were vacuous, wholly or in part.
#facts.audit.overclaimed stated more in the doc than the witness checked.
#facts.audit.stated_wrong were wrong in the statement itself.
#facts.audit.unchecked could not be settled without analysis a compiler cannot do.

#figure(
  grid(
    columns: (auto, 1fr),
    head: ([verdict], [claims]),
    rows: (
      ([true], str(facts.audit.true)),
      ([vacuous], str(facts.audit.vacuous)),
      ([overclaimed], str(facts.audit.overclaimed)),
      ([stated wrong], str(facts.audit.stated_wrong)),
      ([unchecked], str(facts.audit.unchecked)),
    ),
  ),
  caption: [An independent read of #facts.audit.examined claims. The rows sum to the total, and the collector refuses to build this table if they stop doing so.],
) <tab:audit>

Two of the findings are not style.
The partial sum of a Dirichlet $L$-series at $s = 1$ applies the character's sign
twice, so it computes the odd harmonic series instead of the alternating one, and
the doctest beneath it asserts the wrong value.
The assertion that a quadratic-cost chain stays inside a linear budget is false for
every budget of the form $s^2 + 2s$ — three, eight, fifteen, twenty-four — and the
only budgets ever instantiated are perfect squares, which is why the build stayed
green.
A third is one word: a character sum at the identity is the totient and not the
modulus, and both the doc comment and the `law()` beside it say the wrong one.

Which is the honest result, and it is the one this section was built to earn.
A discipline that catches its author most of the time is worth having.
A discipline that publishes its own miss rate is worth trusting, and printing the
first half and not the second would be the exact failure this report claims to
avoid.
The green build had nothing to say about either computation: one is a sign and one
is an off-by-one in a bound, and neither is a refusal, so no amount of `compile_fail`
would have caught them.

The audit's own taxonomy is worth keeping.
*Vacuous* and *overclaimed* are different failures with different repairs: a vacuous
claim needs its assertion changed, and an overclaimed one needs its sentence changed
to match what the witness already proves.
Collapsing both into "bad" is how a project fixes neither.

The asymmetry is deliberate, and it is Wald's aeroplane run backwards. Wald said:
armour the places the returning planes were hit, because the planes hit elsewhere
did not return. This crate does not sample the planes that came back. It blows
holes in the sky until the only shapes left are the ones that cannot be shot
down. Every refusal is one hole; a proof is the exhaustion of the holes.

The honest limit is the same limit as the original: you cannot blow holes in an
unbounded sky. Each hole is exactly one negation, so the sky has to be described
in families — odd $N$, dimension not in $\{1, 2, 4, 8\}$, a minus from the wrong
place. Anything not yet describable as a family is still air.


#todo[
  Report the kill rate as a number, not a table of two rows. The fuzz corpus has
  two mirrors; the transcription pipeline breaks every generated claim. The paper
  needs the second number, and it needs to say who wrote the mutants.
]
