#import "../template.typ": facts, todo, grid, listing

// §3 — The envelope
//
// Job: show what the type system can say, with the two new domains as evidence
// that "the checkable part is integers" is a real pattern and not a slogan.

= What the type system can say

Rust's type system was not designed to be a logic. It has no dependent types, no
general quantifier, and no induction principle. What it has is a constraint
solver that will not stop until every obligation has a value, and that turns out
to be enough for a larger class of claims than it looks.

== Three routes

A claim reaches a checker by one of three routes. The route is recorded beside
the claim, not inferred from it: a claim with no line in `sources/claims.txt` is
refused rather than skipped.

#let route_line(prefix) = facts.routes.filter(entry => entry.route.starts-with(prefix)).map(entry => entry.claim).join(", ")

#figure(
  grid(
    columns: (auto, 1fr, 1.25fr),
    head: ([route], [what the claim is handed to], [claims that use it]),
    rows: (
      ([`typing`], [the typechecker, as a value of a type], route_line("typing")),
      ([`numbers`], [the compiler's own arithmetic, at compile time], route_line("numbers")),
      ([`bounded N`], [a sweep over every value below $N$], route_line("bounded")),
    ),
  ),
  caption: [The three routes, as declared in `sources/claims.txt`.],
) <tab:routes>

The third route exists because of what the first two cannot say. *For every
number* is not expressible, so the honest subset is — and the artifact says which
one it is.

== Shape decides

A claim whose truth follows from the shape of one number is universal without any
quantification. *Every odd number's square is odd* is one blanket impl over the
tower; the compiler discharges it for each number named. *$n(n+1)$ is even* is
three impls, one per constructor, and holds for every number with no discharge at
all.

That is the pleasant part of the envelope. The rest of the section is the part
that costs something.

== Two domains, and why they are integers

SU(3) is usually introduced as a Lie group: generators, commutators, complex
matrices. Almost nothing in that presentation is checkable without analysis. The
part that is checkable is the arithmetic around it — how many parameters the
group has, its rank, the order of its Weyl group, and how representations add.

#listing(
  "su3_clock",
  floating: none,
  caption: [The claim about the clock and shift matrices, and the doc comment recording what it replaced.],
) <lst-su3>

The claim is a sentence and a witness, and the witness has four assertions: the
clock, the shift and the identity are in the group, and an odd permutation is not.
The negative case is the one that keeps the other three honest, because a predicate
that answered `true` for everything would fail it. The doc comment records what the
claim replaced: nine typed constants and an assertion standing in for the Weyl
relation.

The same move applies to trigonometry. `sin` and `cos` as functions returning
floats would put a decimal in the rules; as relations, they are exact at the
quarter turns, and the quarter turns are all a rotation needs.

#listing(
  "turn_exact",
  caption: [The quarter turns are whole-number pairs, and the Pythagorean relation holds on each. Nothing here approximates.],
) <lst-turn>

== What it costs

The envelope is not free. A type that has to be built by the solver costs
resolution time, and the cost grows with the claim. A primality search needs about
$sqrt(n)$ steps; `65521` needs a recursion limit in the thousands, while `128`
covers primes up to about a thousand. A symmetric pair of impls overlaps the
moment both operands are the same shape, and the compiler reports `E0119` rather
than choosing. A computed const in type position is `E0747`; an opaque type that
keeps expanding is `E0720`.

#todo[
  Build the table nobody has built: claim size against resolution cost, with the
  recursion limit that makes each one compile. The numbers are scattered through
  the notes; collecting them is the first real experiment in this paper.
]
