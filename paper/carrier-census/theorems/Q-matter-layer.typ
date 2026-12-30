#import "../lib.typ": *
// Theorem Q — the matter layer. The charged scalar over the links,
// coupled through the covariant difference: the combination whose
// g-factors cancel exactly.

== Theorem Q (the covariant difference)

*Statement.* The matter field is one phase per site, seeded as the
blanket's own $Z\/2$ condensate (a half turn on bright cells). The
gauge-invariant local observable is the covariant difference
$D_mu = theta_mu + phi("neighbour") - phi("site")$ — under a gauge
transform every term moves, and the sum cancels *bit-exactly*, which
is precisely the cancellation the bare divergence (Theorem P(ii))
lacks. Consequences, all integer identities: the coupled action
$sum_mu "dist"(D_mu)$ is gauge-invariant; the greedy dyadic matter
sweep is gauge-*equivariant* — the dressed trajectory is the bare
trajectory plus $g$, site for site, sweep for sweep; the coupled
action relaxes monotonically ($2146558464 -> 2078479104$ over $8$
sweeps) while Gauss's law on the links is untouched.

*Engine.* The coupling never needed the unit-gauge Poisson ansatz
(which was over-constrained and abandoned): matter is independent of
the links and reads them only through $D_mu$ — the compact Higgs
picture with the gauge freedom left intact.

*Form.* Receipts: `pipeline::link.rs`; `--seed gauge` in the bevy
UI (matter phase on channel 0, plaquette flux on channel 1,
screenshot-verified). PR #260.
