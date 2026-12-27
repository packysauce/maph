#import "../lib.typ": *
// Theorem D — the accumulation law. Empirical, formalized as a const fn,
// pre-registered, falsifiable.

== Theorem D (the accumulation law)

*Statement.* The class census of $(2,2,2,q)$ is given by the accumulator
$cal(F)(q)$: two families recur at every rung — the *template*
$(m = 2q^2)$ and *positivity* $(m = 4q^2 - 2q)$ — and at each rung $q = p + 1$
with $p$ an odd prime, exactly
$(p+1)/2$
new classes are born, the real-subfield count of $bb(Q)(zeta_p)$, persisting
thereafter.

*Ledger.* Walked, $q = 2, ..., 8$: #raw("2, 2, 4, 4, 7, 7, 11") — the flat
pairs broken by pulses exactly where $q - 1$ is prime. Formalized as the
const fn `families()` in `search/periodic.rs`: the whole table computable
inside the compiler.

*The mechanism's first lead.* The census counts classes; the stabiliser
orders say where they come from. Every $q = 8$ class's stabiliser order
factors entirely into primes below $q$ (all eleven, machine-checked), the
template class's stabiliser is exactly the ladder base $2((q-1)!)^2$
($c = 1$), and the ladder's divisions hold exactly on four of the eleven
($div 1, div 7, div 14, div 49$; the rest carry extra 2-Sylow freedom).
Sharper still: the stabiliser orders are sub-scenario group orders — the
positivity class's is $|G(2,2,2,7)| = 16 (7!)^2$ and the $9800$ class's is
$|G(2,2,4,4)| = 2 654 208$ exactly. The classes are built from smaller
scenarios' symmetries: that is the $c$-selection rule's mechanism
candidate, with exact receipts in the registry
(`TheFacetStabilisersAreSmooth`, `TheTemplateStabiliserIsTheLadderBase`,
`TheStabilisersAreSubscenarioGroupOrders`). The dual sides' arithmetic
closes the frame: the facet-orbit table contains the positivity orbit's
size $8q = 64$ and the template orbit's size $8q^2 = 512$ exactly — facet
classes and NS-vertex orbits are two sides of one ring, measured where
both sides live.

*Pre-registered.* The silence through $q = 9, 10, 11$; the pulse to 17 at
$q = 12$; +7 more at $q = 14$ (where the $7^2$ fine-structure line must first
appear). Falsifiable by the $q = 12$ walk — the table's judgment day.
