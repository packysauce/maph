#import "../lib.typ": *
// Theorem G — the reserved pair. The IPv6 reading: the classes are a
// subnet's usable hosts; the count starts at the router and the broadcast.

== Theorem G (the reserved pair)

*Statement.* The class census satisfies
$cal(N)(q) = 2 + sum_(p) f(p)$
with the base 2 fixed at every rung. The two reserved classes are present
in every subnet regardless of width — the router (the all-ones ray, the
trivial solution every marginal row carries) and the broadcast (its
antisymmetric partner). The births $f(p) = (p+1)/2$ at the rungs
$q = p+1$ are the new carriers' usable addresses: the reserved rays
are the phase rotations, one per root of unity.

*Engine.* The cyclotomic arithmetic: the two reserved classes are the
all-ones ray (the trivial solution every marginal row carries) and its
antisymmetric partner — the phase rotations, one per root of unity; the
base 2 is const-checked in Rust at every rung and kernel-mirrored in
Lean. The same reserved pair appears twice in the laws: once as the
$-2$ in the size step (step$(x, q) = x^2 q - x$, the reservation count
in the touched-share arithmetic), once as the $+2$ in the class base.
One pair, counted once as overhead and once as permanent structure.

*Lens.* The IPv6 reading — Patrick White's, borrowed as a monkey-mode
visual helper, not the engine: *you don't count the broadcast and
router addresses as hosts.* It found the shape because the prefix-first
popcount ordering makes the classes' masks structural — ordered that
way, the reserved pair sits at the head of the table and the births
enumerate beneath it, subnet bookkeeping as a viewing instrument. The
lens pointed; the cyclotomic field proved.

*Receipt.* Kernel-checked: the census's base is decided in Lean alongside
the bridge theorem; the Rust witness is const-checked — the base holds at
every rung the compiler can evaluate.

*The reading.* The tower is a set of nested subnets. The carrier at width
$q$ reserves the all-phases pattern (the broadcast) and its partner
(the router); the classes are what remains usable — and the newborns at a
prime rung are exactly the new carrier's usable phase classes, one per
root of unity in the real subfield. Two names, one theorem: the subnet
bookkeeping and the cyclotomic field say the same thing about the same
object.
