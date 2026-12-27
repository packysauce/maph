#import "../lib.typ": *
// Theorem J — the funnel rule. The descent claims' honest form after
// the harness's first full pass: the monotone goal-closer walk (the
// sentence's own walk) cannot cycle, and the funnel is real exactly
// where the machine has room.

== Theorem J (the monotone funnel and the three-class rule)

*Statement.* On each certified machine's class set, order the classes
by Hamming distance to a chosen attractor $g$ and walk by the rule
*step to a strictly-closer-to-$g$ neighbor, preferring a non-$g$
neighbor*. Every step strictly decreases the distance, so the walk
terminates at $g$ from every class — the descent cannot cycle. The
nontrivial content is the *funnel*: the classes that ride at least
one real (non-$g$) downhill edge. Measured across the certified
ladder, the funnel is nonempty exactly when the machine has at least
three classes: $0, 0, 3, 7, 32$ funnel riders against $2, 2, 7, 11,
34$ classes — the two-class machines are pure jumps (their only
other class is the attractor's only neighbor).

*Form.* The registry claims `TheNobleGasIsTheGlobalMinimum` and
`TheRungLadderConverges`, witnesses in the kernel-checked harness.
Toward the noble gas c15, $32$ of the $33$ other classes ride real
downhill edges and one jumps direct — the attractor genuinely
attracts rather than merely being jump-reachable.

*Engine.* The Hamming metric over the certified masks, off the banked
checkpoints, never a re-walk. The receipt command:
`cargo test -p maph --test generated_harness` — the harness calls
every callable witness.

*Honest correction, stated.* The first written witnesses implemented
the nearest-*step* walk (each step to the nearest neighbor whose step
is shorter than the goal distance), which minimizes step size, not
goal distance — it cycles, and the harness caught it the first time
it ran every witness. The sentence always said goal-closer; the code
had to be made to say the same thing. The nearest-step walk's cycles
are real structure (every certified machine's nearest-neighbor graph
carries trivial 2-cycles — the 34-class machine carries ten), but
they are not the descent the claims speak of.
