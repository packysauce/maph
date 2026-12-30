#import "../lib.typ": *
// Theorem O — the altitude law. The negative result: the perfect-map
// property and the mirror property each live at exactly one scale of
// the blanket, and the tower does not carry either one upward.

== Theorem O (the altitude law)

*Statement.* Read the blanket at coarser granularities: group the
$256 times 256$ into $2^k times 2^k$ blocks and slide $2 times 2$
*block* windows. The census is injective at every altitude $k >= 1$
— but vacuously so: the address space grows as $4 b^2$ bits while
the position count falls as $2^(16 - 2k)$, so above the certified
altitude injectivity is automatic. The perfect-map property *bites*
at exactly one altitude, $4 times 4$ raw windows, where address
space meets position count. The mirror relation degrades instead of
descending: raw rows $128$ apart are $96$ identical : $32$
complement : $0$ mixed; at $2 times 2$ blocks $32 : 0 : 32$ mixed
(a block pairs an identical row with a complementary one); at $4
times 4$ and above, all mixed. One matrix; one perfect altitude;
each altitude owns a different relation to the object.

*Engine.* The complement is a single-row property, so it cannot
survive blocking; the construction ladder (Theorem M(ii)) is what
connects the scales, not a shared invariant.

*Form.* Receipt: the tower probe, `notes/tower-probe.py` in this
paper's directory; numbers reproduced from the decoded answer key.
