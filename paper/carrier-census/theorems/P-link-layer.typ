#import "../lib.typ": *
// Theorem P — the exact U(1) link layer. Gauge dynamics with no
// sampling and no floats: the group law is the type's own wrap.

== Theorem P (the exact link layer)

*Statement.* On the blanket lattice, link variables are U(1) phases
in $Z\/65536$ — a $"u16"$ *is* the group, its wrap the group law, so
no modular arithmetic is written down. (i) Every plaquette and every
Wilson loop is gauge-invariant *bit-exactly* under
$theta -> theta + g("source") - g("target")$: each visited corner
cancels pairwise. (ii) The bare divergence is *not* gauge-invariant —
the star touches four different sites and its $g$-factors do not
cancel; the invariant Gauss data lives on the electric field, and the
divergence equation is solved in a definite gauge. (iii) That gauge
is constructive: column budgets close by the zero-total condition,
the top row carries the wrap correction, and
$"div" = q$ holds as integer equality everywhere. (iv) The dynamics —
one phase unit around one plaquette, a closed loop — preserves Gauss
exactly at every step, and greedy sweeps lower the action
monotonically ($168086528 -> 165405576$ over $16$ sweeps). (v) The
fine-vortex slow mode: the blanket's charge sheet is maximally rough
(one quantum per site), so $97%$ of plaquettes carry flux and unit
flips do not anneal it — the smooth sector is unreachable by local
moves.

*Engine.* The negative in (ii) was caught by the layer's own test
asserting the wrong invariant — the verifier outran the physics
intuition, which is the house rule working as intended.

*Form.* Receipts: `pipeline::link.rs` (six tests, integer
identities), `examples/link_dump.rs` (global windings, the
topological sector). PR #259.
