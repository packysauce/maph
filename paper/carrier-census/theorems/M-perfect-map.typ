#import "../lib.typ": *
// Theorem M — the perfect map. The weave certifies a two-dimensional
// de Bruijn object: every 4x4 torus window exactly once. The proof
// pieces: parity is a theorem, the ladder is dyadic, the closure is
// algebra, and the answer key keeps the census honest.

== Theorem M (the perfect map)

*Statement.* Let $W$ be the $256 times 256$ woven blanket over the
inner order-4 binary de Bruijn loop $D$, the lexicographic step walk
$sigma$, and the dyadic colour ladder. The sliding-window census of
$W$ is $65536\/65536$: every $4 times 4$ torus window appears exactly
once. Three structural facts hold along the way. (i) *Parity is a
theorem:* an order-2 symbol sequence makes the change-bits cancel
pairwise, so the 58k shuffle the construction video performed is
unnecessary. (ii) *The ladder is dyadic:* weaving proceeds
$4096 -> 8192 -> 16384 -> 32768 -> 65536$, each scale flipping one
strip-row-class with one block-index bit, and all $4! = 24$
bit-quadrant assignments are perfect maps. (iii) *The closure is
algebra:* $"⊕"_v "rot"_v (D) = D dot (1+x)^15 mod (1+x)^16$, which
vanishes iff $(1+x) | D$ iff $"popcount"(D)$ "even" — and all
$16$ order-4 binary de Bruijn loops have weight $8$ with
XOR-all-rotations $= 0$.

*Engine.* The answer key: the video's own frame decoded cell-perfect
(origin $(1636, 232)$, cell $5.902$ px, threshold $60$), its recipe
generalised to `weave_blanket_with(colours)`, and `blanket_derived()`
byte-identical to the decode. The σ counts $[23,15,15,13,13,15,17,
15,15,15,17,17,19,13,19,15]$ are all odd — the favourable kernel the
random and prefer-$k$ searches missed at $0\/20000$ and $0\/256$.

*Form.* Receipts: `pipeline::universe` (the weave, the ladder, the
closure tests), `examples/blanket_dump.rs` (the IPv6 dump). PRs
#255, #256.
