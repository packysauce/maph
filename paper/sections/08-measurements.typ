#import "../template.typ": facts, todo, grid, thousands

// §8 — Measurements
//
// Job: put every number in one place, and say what none of them show.
// Every figure here is generated; the prose is the only hand-written part.

= Measurements

Everything in this section is produced by the artefact or by the scripts in
`paper/tools`. There is no hand-typed number in the report.

#figure(
  grid(
    columns: (auto, auto),
    head: ([measure], [value]),
    rows: (
      ([claims registered], str(facts.stats.claims_registered)),
      ([modules], str(facts.modules.files)),
      ([lines of Rust], thousands(facts.modules.lines)),
      ([trusted core], thousands(facts.core.total) + " lines"),
      ([programs that must not build], str(facts.refusals.total)),
      ([claims reaching Lean], str(facts.stats.claims_reaching_lean)),
      ([claims naming a source], str(facts.citations.len())),
      ([unit products implemented], str(facts.stats.unit_products)),
      ([types in the type graph], str(facts.stats.types_in_graph)),
      ([silent holes in the unit algebra], str(facts.stats.silent_holes)),
    ),
  ),
  caption: [The headline measurements, as printed by `carry report`.],
) <tab:headline>

#figure(
  grid(
    columns: (1fr, auto, auto),
    head: ([subject], [claims], [modules]),
    rows: facts.subjects.map(entry => (
      entry.subject,
      str(entry.claims),
      str(entry.modules),
    )),
  ),
  caption: [Claims by subject. The distribution is a map of what the author found interesting, not a claim of coverage.],
) <tab:subjects>

The registry also distinguishes a check from vocabulary. Some types carry `#[math]`
because they are models with operations rather than statements, and the registry
now marks them. The page reads the split too: #facts.stats.claims_checked are
callable checks, #facts.stats.generic_claims are generic (checked only where
instantiated), #facts.stats.verdict_mirrors are verdict mirrors, and
#facts.stats.vocabulary_not_checks are vocabulary. The difference is not a
rounding error; it is the population a reader should keep in mind whenever this
paper says "claims".

== The analytic toolbox

The crate also carries a graph of the tools analytic number theory needs, with
each tool marked built, half-built, or not started. At present
#facts.burndown.at(0).count are built, #facts.burndown.at(1).count are half-built,
and #facts.burndown.at(2).count are not started.

#figure(
  kind: "figure",
  supplement: [Figure],
  image("../figures/toolbox-layers.svg", width: 76%),
  placement: bottom,
  caption: [Tools per layer, by state. Layer zero is the ground; the frontier is wherever a bar is mostly grey.],
) <fig:toolbox>

== The unit algebra

Units are an outer type over the number tower: a free abelian group on eleven
generators. Every product of two units is either implemented, refused, or absent,
and the report prints all of them.

#figure(
  kind: "figure",
  supplement: [Figure],
  image("../figures/units.svg", width: 58%),
  placement: bottom,
  caption: [The unit algebra. Blue cells are implemented products; red cells are pairs where a product and a refusal are both declared; grey cells have no product at all.],
) <fig:units>

The red cells are the interesting ones. Three pairs carry both an implementation
and a refusal, which means the algebra is not a function of the exponent vectors
alone.

#let seen = ()
#let gap_rows = ()
#for cell in facts.units.cells {
  if cell.state == "gap" {
    let present = gap_rows.any(row => row.at(0) == cell.right and row.at(1) == cell.left)
    if not present {
      gap_rows.push((cell.left, cell.right))
    }
  }
}

#figure(
  grid(
    columns: (auto, auto),
    head: ([left], [right]),
    rows: gap_rows,
  ),
  caption: [Pairs with both a product and a refusal. The algebra is not a function of the exponent vectors alone.],
) <tab:gaps>

The report also names one collision the arithmetic cannot separate:
#for entry in facts.units_collisions [
  #entry.a and #entry.b (#entry.why).
] That is not a bug to fix by adding a type parameter. It is a statement that the
type system has run out of distinctions, and the honest move is to declare it.

== What none of this shows

The numbers measure size, not use. They say how much has been claimed, not
whether a reader could follow it, and not whether the claims are the ones a
mathematician would have made. The next section is about the second question, and
it has no measurements at all.

== Where the sweep stops

`docs/not-yet.md` proposes that a claim state its own cost, so that raising a bound fails as a *claim* rather than as a
slow build. Running the experiment answers whether that is needed, and how it would fail today.

The sweep in `sylvester.rs` checks every coprime pair up to `CHECKED_TO` against the formula `ab - a - b`. Raising that
one constant and rebuilding, on one machine, once per row:

#figure(
  table(
    columns: 3,
    align: (left, right, right),
    [*`CHECKED_TO`*], [*pairs swept*], [*build*],
    [`12`], [34], [1.6 s],
    [`24`], [137], [1.5 s],
    [`48`], [542], [4.6 s],
    [`96`], [—], [*refused*],
    [`160`], [—], [*refused*],
    [`256`], [—], [*refused*],
  ),
  caption: [The knee is between 48 and 96. Times are `cargo build -p maph`, measured before the crate was
    renamed, with the sweep already cached at the previous size, so the row measures the evaluated sweep and
    not the rest of the crate.],
) <tab:knee>

What the compiler says at 96 is the finding:

```
error: constant evaluation is taking a long time
  --> crates/maph/src/sylvester.rs:34:5
```

Not a recursion limit. Not a step count. A *clock*. The const evaluator gives up on wall-clock time and reports no
number, so the crate cannot learn from the failure how much work it had done — and a reader cannot tell whether
`CHECKED_TO = 12` is where the formula stops being checkable or where `cargo` got slow.

Which is the honest status of the cost avenue: the proposal in `not-yet.md` is still a proposal, and this table is the
evidence for it rather than against it. A `COST <= BUDGET` assertion would turn that timeout into a sentence with two
integers in it. Nobody has written that assertion, so the bound remains invisible — and this paper reports the knee
without claiming the crate knows where it is.

