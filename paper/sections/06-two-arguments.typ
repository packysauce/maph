#import "../template.typ": facts, todo, grid, breakable

// §6 — Two arguments
//
// Job: prove the mechanism scales past exercises, and show where the boundary
// lands on a real one. The 2026 map is the most distinctive claim in the paper.

= Two arguments

Small theorems show that the mechanism works. Arguments show what it is for.

== Dirichlet, modulo four

The crate carries Dirichlet's theorem in the case $q = 4$: there are infinitely
many primes congruent to $1$ and to $3$ modulo four @dirichlet1837. Three pieces meet. A
character is a table with laws, and the laws are checked by residue. The Euler
product is the counting fact underneath the analytic identity: every whole number
has exactly one vector of prime exponents, so the product over primes assembles
each number once and no number twice. The argument itself is a graph.

That graph is the interesting artefact. A typed chain cannot share a node —
each nesting is a new type — so an argument with a shared premise becomes a
ledger: ids, edges, and a status on every node. A node is *checked* when the
tower proves it, *cited* when someone else did, and *blank* when neither. The
blank is a type with a note saying exactly what has to exist, not an absence.

The distinction that has to be said out loud: the compiler checks the *wiring*,
not the entailment. A node records that a premise was handed over; it does not
check that the conclusion follows. The status is the human claim, and the audit
is the evidence.

== The 2026 map

The hardest test of a weak checker is a strong proof. In November 2026 a Lean
development of the Riemann hypothesis and its generalisation to Dirichlet
$L$-functions was released: 175,187 modules, about seventeen million lines, five
theorems resting on Lean's three standard axioms. @tab:citations carries the
source, and two of this crate's own claims name it. I asked a narrower question:
how much of its *architecture* is type-shaped?

The shape, it turns out, is almost entirely present here. One-sidedness is a
region with no zeros in it. Twisting is a character. Forced divisibility is a CM
condition. Chebyshev's principle is a bounded sum. The Gram sandwich is Hadamard
above and an integer below. The square-root trade is linear gain against
quadratic cost. Six of the twelve moves are shaped and built; three more are
shaped and unbuilt, and all three are ordinary arithmetic.

The content is not present, and will not be. The analytic parts — a zero-density
estimate, theta lifts, Euler systems — are exactly the proof's own open items.
The finding is the negative one, and it is the sentence this paper would like to
be known by:

#block(
  width: 100%,
  stroke: (left: 2.5pt + rgb("#3b6ea5")),
  inset: (x: 9pt, y: 7pt),
  fill: rgb("#f6f8fb"),
)[
  *The intersection of "buildable here" and "open in the proof" is empty.* Every
  remaining opening lies in the bucket where types stop being the right tool.
]

That is not a disappointment. It is the boundary drawn twice, by two very
different methods, in the same place.

== Every step names its supplier

The crate now carries a citation as a type: four fields, two renderings, and a
registry that can answer which claims rest on a nineteenth-century source.

#figure(
  grid(
    columns: (1.25fr, 1fr, auto, 1.5fr, 1.25fr),
    size: 7.2pt,
    head: ([claim], [author], [year], [title], [venue]),
    rows: facts.citations.map(entry => (
      breakable(entry.claim),
      entry.authors,
      entry.year,
      entry.title,
      if entry.venue in ("", "-") { [no venue] } else { entry.venue },
    )),
  ),
  caption: [Claims that name a source, read from the registry. A citation missing an author, a year or a title cannot be constructed.],
) <tab:citations>

The next section is the one place in this report where the graph is pointed at something that is
not maph's own mathematics, and it is worth reading as the counterweight to this one: the argument
above is a map of a proof nobody can finish, and the machine below is a design somebody did.

#todo[
  Decide how much of the 2026 development belongs in a paper that does not
  reproduce it. The current draft cites the shape and refuses the content; a
  reviewer may ask for one worked step, and the honest answer is the Gram
  sandwich.
]
