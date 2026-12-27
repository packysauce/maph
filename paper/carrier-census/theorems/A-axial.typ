#import "../lib.typ": *
// Theorem A — axial support.
// The proof engine: additive separability of the two-party facet normal form
// (the I3322 shape — mankind's). Ours: the Fourier consequence, and its census.

== Theorem A (axial support)

#boxnote("Setting", none)[
Let $S = (2, 2, 2, q)$, $P$ its local polytope, and $F$ a facet with
homogenized defining ray $r$. Write $f(v) = r dot v$ for the vertex-value
function on the $4 q^2$ deterministic behaviours, and let $hat(f)$ be its exact
Fourier transform over the mode torus $(bb(Z)/2)^2 times (bb(Z)/q)^2$.
]

*Statement.* $hat(f)$ is supported on the two axes: every mode with both
b-frequencies nonzero has zero energy.

*Engine.* The two-party facet normal form is additively separable across the
parties, $r = A + B$; the transform of an additive separable function is the
sum of two axis-supported transforms. The normal form is classical
(the I₃₃₂₂ shape); the Fourier consequence and its census are the new content.

*Receipt.* Executed exactly, over $Q(zeta_q)$, on all 17 walked classes at
$q in {3, 4, 8}$: every lit mode is axial, no exceptions.

#boxnote("Conjecture A′", "the interior is the nonlocality detector")[
Every nonlocal extreme point of "NS"(S) lights the interior. Unverified;
the NS extreme orbits $P_2, P_3, P_4$ are the first witnesses to test.
]
