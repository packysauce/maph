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

A *generated* receipt reaches a checker by one of three routes, and the route is
recorded beside the claim rather than inferred from it: a claim with no line in
`sources/claims.txt` is refused rather than skipped.

That file governs the crates `carry` writes, not the whole registry. It currently
names #facts.routes.len() claims, against #facts.stats.claims_checked checks in
the crate; the rest are written by hand as sentences and types. The distinction
matters when reading the table: an empty column means no generated crate takes
that route today, not that the route is unavailable.

#let route_line(prefix) = {
  let names = facts.routes.filter(entry => entry.route.starts-with(prefix)).map(entry => entry.claim)
  if names.len() == 0 { [none] } else { names.join(", ") }
}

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
That is the trade bounded translation validation makes: check the interesting
cases exhaustively rather than all of them, and say where the bound was
@alive2.

== Shape decides

A claim whose truth follows from the shape of one number is universal without any
quantification. *Every odd number's square is odd* is one blanket impl over the
tower; the compiler discharges it for each number named. *$n(n+1)$ is even* is
three impls, one per constructor, and holds for every number with no discharge at
all.

That is the pleasant part of the envelope. The rest of the section is the part
that costs something.

== Two domains, and why they are integers

SU(3) is the colour group of the strong interaction @wilson1974confinement, and it
is usually introduced as a Lie group: generators, commutators, complex matrices. Almost nothing in that presentation is checkable without analysis. The
part that is checkable is the arithmetic around it: how many parameters the group
has, its rank, the order of its Weyl group, and whether two particular matrices are
actually in the group.
Representation dimensions are constants here, and their addition — three times
three-bar is a singlet and an octet — is stated in the source and checked nowhere,
which is the kind of gap a reader should expect to find in a report about checking.

#listing(
  "su3_clock",
  floating: none,
  caption: [The claim about the clock and shift matrices, and the doc comment recording what it replaced.],
) <lst-su3>

The claim is a sentence with four assertions: the clock, the shift and the
identity are in the group, and an odd permutation is not.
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

The envelope is not free. A check the compiler evaluates costs build time, and the
cost grows with the claim, whether the check is a sentence or a type. A primality
search needs about
$sqrt(n)$ steps; `65521` needs a recursion limit in the thousands, while `128`
covers primes up to about a thousand. A symmetric pair of impls overlaps the
moment both operands are the same shape, and the compiler reports `E0119` rather
than choosing. A computed const in type position is `E0747`; an opaque type that
keeps expanding is `E0720`.

The limit that actually bites is not the recursion limit. Raising a sweep from 48
pairs to 96 does not overflow a bound or exceed a step count; the compiler stops
with "constant evaluation is taking a long time", which is a clock. @tab:knee records
the knee, and the cost of that message: the crate cannot learn from the failure how
much work it did, so a bound chosen by a person looks the same as one chosen by
`cargo`.
