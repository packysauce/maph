#import "../lib.typ": *
// Theorem H — the wall's candidate law. The characteristic polynomial as
// the DD's missing ExactSizeIterator; the flail's orbit lesson as the
// mandated fix for its cost.

== Theorem H (the wall's characteristic polynomial)

#boxnote("Setting", none)[
The DD's intermediate ray count — the quantity no law predicts yet, whose
one-step cliff (55 354 → 9 941 399 rays at DD step 409 of $q = 12$) is the
tower's memory wall. The telemetry prints it per step; nothing computes it
in advance.
]

*Hypothesis (pre-registered).* The step-$t$ count equals
$(-1)^"rank" chi(-1)$ of the step-$t$ constraint matroid — Whitney's
characteristic polynomial (1932, deletion–contraction) evaluated by
Zaslavsky's theorem (1975). Referee scope: per-step, at the small rungs,
against the walk telemetry.

*Engine.* Mankind's wheel, not reinvented: Whitney's deletion–contraction
and Zaslavsky's region count are classical; ours is the exact-arithmetic
implementation (`search/arrangement.rs`) and the measured cost. The
implementation's receipts: the known matroids' polynomials —
$U_(2,3)$: $(t-1)(t-2)$; the parallel pair: $t^2 - 2t + 1$ (the case that
caught the row-space collision: a column span is canonicalized by
stacking vectors as *rows*; RREF-ing the #raw("k × |cols|") matrix
canonicalizes the wrong space, and $U_(2,3)$ hides the bug by symmetry
while a parallel pair exposes it); the loop matroid: $chi = 0$ by exact
cancellation.

*The honest cost.* The naive memo's span lattice grows $times 11 - 16$ per
four elements — 255, 4 095, 56 991, 645 289, 8 665 393 at the $q = 3$
prefixes 8..24, ~12 billion extrapolated at $m = 36$. The naive
full-rung evaluation is retired by arithmetic. The mandated fix is the
marginal signature's own lesson (Theorem B): $chi$ is
automorphism-invariant, so the memo keys collapse under the scenario
group — orbit invariants carry the information; representatives suffice.

*Status.* The referee runs per-step at small scope; the census mainline
does not wait for it: the Fourier mace (swing a hyperplane from a legal
direction, tilt in the pinned vertices' exact nullspace, ridge-walk to
neighbors; certify by zero energy on the forbidden modes) strikes facets
one at a time and never materializes the intermediate set the wall killed.
