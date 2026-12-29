#import "../lib.typ": *
// Theorem N — the census is the arbiter. Uniqueness is never
// asserted; it is counted. The census caught every construction gap
// on the way to the blanket, which is the method's receipt.

== Theorem N (the census is the arbiter)

*Statement.* Every uniqueness claim about a woven map is evaluated by
the sliding-window census — `window()` as the perfect hash readout,
`window_census` as the count — and by nothing else. The census is
sharp enough to *name the failure*: the blanket's first weave returned
$37360\/65536$ (a family gap), the painted weave $64768\/65536$ with
all $768$ repeats at columns $253, 254, 255$ (the missing XOR-closure,
diagnosed from the repeat loci), and route B's Euler-circuit strip
$11264\/65536$ (closure necessary, not sufficient). Three distinct
failure modes, three distinct counts, one arbiter.

*Engine.* The readout is a perfect hash: $("row", "col") -> 16$ bits,
bijective on the torus when the map is perfect. A census below total
is not a numeric disappointment but a localisable defect — the repeat
positions *are* the diagnosis.

*Form.* Receipt: `window_census` in `pipeline::universe`; the failure
signatures in the git history of PRs #255/#256.
