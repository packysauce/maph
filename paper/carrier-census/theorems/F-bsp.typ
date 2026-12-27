#import "../lib.typ": *
// Theorem F — BSP exactness. The one born formalized: Lean, kernel-checked,
// zero sorry.

== Theorem F (BSP exactness; no class 35)

*Statement.* Let "NS" be the no-signaling polytope of $(2,2,4,4)$, "L" the
local polytope, and $P_"known"$ the polytope cut from "NS" by the 33
machine-certified closed classes. If every nonlocal extreme point of "NS"
(the $P_2, P_3, P_4$ orbits) is strictly violated by some closed facet, then
$P_"known" = "L"$: no 35th class exists.

*Form.* Lean 4.37.0, kernel-checked, zero sorry, zero Mathlib —
`lean/BellCompleteness.lean`. The proof circumvents class 16's
$41,472$-symmetry-multiplied ridge tree by design: the two machine inputs are
the closed-wall receipts (the walk's own certification) and the exact slacks
$-1/2, -1/3, -1/4$ (Barrett et al. / Jones–Masanes 2005).

*The reading.* The theorem is a BSP-exactness statement: carve the solid
with the closed cuts; if the cut planes' walls agree on the boundary and the
surviving leaves are all killed, the carved world is the whole. The walks and
closures are audits of what the proof already knows — never the data
pipeline.
