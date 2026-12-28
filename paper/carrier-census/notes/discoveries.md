# Campaign notes — the discoveries banked between claims

The registry carries the theorem-shaped results; this file carries the
readings, rhymes, and queued instruments that don't fit a claim yet.
Everything here has a provenance line. Updated 2026-12-26.

## The slack is a signed distance field; the facets are the nodal sets

Reading: the certified facet function f(v) = ⟨r, v⟩ is zero exactly on the
facet, positive inside, negative outside — the slack IS the signed
distance field, up to scale, and the facets are the nodal surfaces of the
vertex-value functions. The "crossing toroids in the undrawn void"
(monkey-mode on the hydrogen orbital gallery, (4,3,1): three overlapping
toroids around the central core viewed overhead — Patrick White's) is the
facet intersection structure: ridges, the ADM's pivots. Mankind's frame:
nodal domain theory (Courant's nodal domain theorem, Pleijel's bounds).
Provenance: the certify law's own semantics, named 2026-12-26.

## Courant, twice

`pipeline/em.rs` (430 lines) is a 2D Yee-lattice FDTD Maxwell solver —
Ez/Hx/Hy leapfrog, PEC boundaries, Ricker wavelet, one step graph in three
dialects — with `COURANT = 1/√2`, the CFL limit, as a named parameter.
Richard Courant owns both the CFL condition and the nodal domain theorem:
maph carried the second's eponym all along. The rhyme threading hydrogen's
toroids, sonic rings, and the tower: both the CFL condition and the
b-plane integer-radius law are lattice wave dispersion answers — which
frequencies a discrete lattice carries, at what radius. CFL = mankind's
(already in em.rs); the tower's radius law = ours. If a facet's nodal
structure is ever simulated rather than enumerated, em.rs is the harness.

## The lqcd method: finite subgroup → exact sum

`structure/lattice_qcd.rs` (234 lines): the 1×1 periodic lattice with the
link group = the finite SU(3) monomial subgroup of order 27, the partition
function an exact sum over 729 configurations, the quark determinant
derived, gauge invariance checked, beta = 42 from the toy universe. The
transferable pattern: replace the continuous symmetry with a finite
subgroup and the wave-function gallery becomes an exact finite table.
Hydrogen's SO(3) gallery cannot be made exact directly; its finite-subgroup
cousins can — and the tower's lit-mode gallery already is one.
`real_trace_times_two` (the cube roots' real parts → the integers 2, −1,
−1) is the real-subfield confinement's sibling: the same arithmetic the
tower's energies live in.

## The orbit-DD: measured motivation

The traced DD's per-step orbit counts (the collapse curve, the corrected
strategies formula oa^sa·ob^sb): (2,2,2,3) 93 rays / 10 orbits = 9.3×;
(2,2,2,4) 413 / 17 = 24.3×; (2,2,2,5) 1813 / 25 = 72.5×. The factor grows
~×2.6 per rung — extrapolated to q12 that brackets ~50,000×, turning the
9.9M-ray wall into a few hundred orbit representatives. Three rungs
measured; the rest is a bracket to verify at q6–q8 before betting the
build. The theory is the campaign's own: "facet classes and NS-vertex
orbits are two sides of one ring" (PAPER.md §5), the stabiliser ladder's
closed form (§4), Theorem B's signature, Adm's Stab-orbit ridge BFS — the
orbit-DD is their assembly. The Bland-rules exact hunter (f64 proposes,
Bareiss nullspace disposes) landed but its f64 proposals stall
rank-deficient at dim 68: the beano Frac256 carrier (limbs.rs's pair
primitives) remains the mace's honest fix.

## Queue

1. The holo cull-counter: pairs killed by the hologram screen vs
   survivors, per step, at 8–16 word widths — decides the excess-word
   question with data (the recorded 1.2% is the 3-word narrow end).
2. The DD's const-M upgrade: the column count rides a const generic the
   way the mask width already does — rows become `[i128; M]`, no heap in
   the inner loops (user directive: "you're killing us with those vecs").
3. The orbitals-style gallery render: the (a-axis, b-ring, multiplicity)
   blocks as the periodic table; draw the VOID (nodal sets, sign fields),
   not the brightness; the ridge crossing gets the toroid glyph.
4. STAB.hs port: the lefttosolve origin court (is max Tr(A(x)²) over Λ₃
   = 2, threshold 2/15?) — the highest-value unported executable.
5. Open items: the q5 DD's final ray count 1813 vs the certified 1840
   (one honest check); the signature-on-intermediate-rays check (Theorem B
   on the DD's intermediates); crown/unicorn "open discharge" text in
   pebble's PAPER.md is stale — the stop directive retired those searches.

## The machine as a wave equation (the lightbulb, 2026-12-27)

Patrick's reading, the session's clock layer made physical: the lattice
forms and transfers "motion" with overlapping bits of tape — a step
scootches with an offset and expands to overlap a neighboring expanded
matrix in the read step. That is a finite-difference stencil, and the
crate has one: em.rs's FDTD with COURANT = 1/sqrt(2) named.

- **mass -> energy -> mass -> energy = the clock's two phases**: the
  mask is the position-form (the rest), the spectrum the frequency-form
  (the motion) — E = hbar*omega is the statement that the frequency-form
  carries the energy. The rising/falling edges are the conversion. The
  de Broglie relation as a memory-access pattern.
- **light = the Courant number**: the propagation speed is one
  matrix-step per clock; the stencil's reach per step sets it.
- **inertia = the propagation depth**: the time for a change to
  propagate through the machine is the hop-depth from the attractor —
  the layered physarum's five layers ARE the inertia scale. A change at
  the frontier takes four ticks to reach c15.
- The machine = a discrete wave equation on the state lattice: the
  states the field values, the deltas the stencils, the clock the
  leapfrog. The Courant-twice note (CFL + the nodal domains) gains its
  third echo here.

## The Gaussian-binary phase alphabet (the FFFT's upgrade, 2026-12-27)

Patrick's thread: "we know how to interleave values and operators with
gaussian binaries. we can dust off binary complex up through
Sedenions."

- The dust-off target = Knuth's quater-imaginary base (base 2i, 1960):
  the complex numbers as plain bit strings, no sign bit; the
  multiplication by i = the bit-pair swap with the sign flip — the
  values and the operators interleaved in the same string.
- The Cayley-Dickson chain (complex -> quat -> oct -> sedenion) = the
  same 2-adic doubling as the rung ladder. The Frobenius boundary:
  division stops at the octonions; the sedenions carry zero-divisors.
  A phase alphabet needs exact addition, not division — the
  zero-divisors are the degenerate phase-codes (the unlit slots,
  already named).
- The register file is 16 slots = the sedenion's width. The chain and
  the machine share the ladder.
- The FFFT's fix: the phase-code field = the Gaussian binary string;
  the butterflies stay index-adds in the base-2i digit arithmetic.
  Next session's first move: feed the FFFT the quater-imaginary
  phases and check the overlap 23-for-23 against the certified
  transform4d.

## The FFFT's honest ceiling, measured (2026-12-27)

The phase-only machine's promise checked against the certified data:
the 2-phase sign-machine over the 34 states scored recall 37.4%
precision 37.3% — not a usable pre-filter, and the total misses
(c1, c5: zero candidates where the exact transform has 25 and 20 lit
modes) are worse than noise. The boundary, named:

- The machine's inputs are real integers: a real value carries exactly
  two phases (the sign). The 23-for-23 was unreachable by design —
  the magnitude information that determines the output phases is not
  in the input phases.
- The quater-imaginary encoding is the right instinct for the OUTPUT
  side (the cyclotomic coefficients are genuinely complex), not the
  input side.
- Where the FFFT earns its keep: complex-valued machines, inputs
  whose phases carry real information. On real-valued machines the
  exact transform4d already exists and is exact; the cheap version
  has nothing to pre-filter that it can see.
- The phase information's price is the magnitudes; the magnitudes
  require the multiplications. "The multiplications are gone" is true
  only for the phase-carrier, and the phase-carrier alone is a 37%
  instrument on real data.

## The session's learning ledger (2026-12-27, consolidated)

The coding-toolkit verdicts, each measured before adopted:

- **Morton**: adopted as the FIELD-PACKING tool (the fork's instruction
  address is one word: the class and the phase interleaved through the
  crate's own tower::interleave, the move-bit on top, the round-trip
  exact); rejected as the vertex-LOCALITY tool (the 4-neighborhood
  spread 9.0 vs the concatenated 8.5 — the Morton locality is a
  quadrant property, not a 4-neighbor property).
- **Hilbert**: rejected as the addressing tool (the spread 10.7, the
  worst of the three) — the space-filling curves promise
  d-consecutive-to-xy locality (the traversal direction), not
  xy-neighbor-to-d (the addressing direction). The right tool for
  coherent raster walks; not for address arithmetic. The concatenated
  form stays the incumbent.
- **De Bruijn**: verified as the time-side coding — the Morton codes
  space, the de Bruijn codes time; the session's two layers (the
  states vs the edges) have their respective codings. The 2/2 arity
  (the 2-bit windows, "complex in, complex out") verified 8-of-8
  edges on the crate's accelerated map; the honest contrast receipt:
  the UNaccelerated map takes only 5 of 8 (the (1,1)-state phantom —
  the acceleration is what completes the automaton).
- **The Mertens triptych**: the session's three named-conjecture
  postures — the Collatz (still standing, verified to 2^68, the
  average-monotone potential measured at log(3/4) = -0.28768 vs the
  measured -0.2873), the Mertens (fell analytically in 1985, the
  counterexamples never exhibited — the redheffer.rs machinery is in
  the crate), and the session's own 34 = 2+2^5 (fell to the census in
  an afternoon). The three ways legends die or survive, all in the
  repo.
- **The FFFT's ceiling**: the phase-only machine on real-valued data
  is a 37% instrument, by architecture (the real inputs carry two
  phases; the output phases need the magnitudes; the magnitudes need
  the multiplications). The FFFT earns its keep on complex-valued
  machines (the cyclotomic-coefficient inputs, the holography's
  phase-fields).

## The queue, refreshed

1. The hardness measurement — the PQ spike's deciding number (the
   pre-image problem's cost, unpriced).
2. The canopy detector — the family's basins-census sweep: a machine
   that fails TheNobleGasIsTheGlobalMinimum is the Collatz-shaped
   polytope; the kernel-checked claims are the acceptance tests.
3. The two-prime Collatz canvas — the joint mod-(2^a x 3^b) machine on
   the mixed lattice (spike 006's geometry), with the de Bruijn as its
   parity-coding layer and the Hilbert available for its scan order.
4. The const-generic pass riding the Index newtype — the twelve
   hardcoded examples, the fork-addresses Index-wrapped, the Morton
   packed words as the template.
5. The typewriter's theorem gap — the preservation law and the
   selector algebra over the 561 pairs; the c6/c16 residue's unnamed
   group operation.
6. The q12 census as the key-generation batch — the Carrier Census's
   next rung and the PQ spike's first certifier run, dual-purpose.

## The joint canvas's anatomy (2026-12-27)

The two-prime machine built on the CRT product torus — the state =
(n mod 2^a, n mod 3^b) — and the honest asymmetry measured:

- **The 2-adic side MIXES**: the full automaton at every arity (the
  arity ladder, kernel-checked as TheAcceleratedAutomatonIsFull). The
  parity dynamics reaches every residue, no forbidden transition.
- **The 3-adic side FORGETS**: the odd branch's action (3n+1)/2 mod
  3^b drops the top 3-adic digit of n every step — the orbit walks
  down its b digits and parks in b+1 steps (measured: the cycle
  lengths 2, 3, 4, 5 at b = 1..4). The multiplicative structure
  everyone suspects does nothing: 3n+1 = 1 mod 3 rigidity plus the
  halving's inverse makes the 3-adic read a pure leak.
- **The difficulty = the product**: the mixing that never settles
  riding the forgetting that never fills back. The mixed-lattice
  torus is small enough to render (432 states at 2^4 x 3^3, 20,736 at
  2^8 x 3^4) — the canvas the mod-N discussion was aiming at, now
  tractable.

## The two-prime axes in the binary formats (2026-12-27)

Patrick's question: can the mod-2 and mod-3 axes go into the complex
binary formats? The honest answer = two formats, not one:

- **The mod-2 axis lives in the Gaussian binary (base 2i)**: in Z[i]
  the prime 2 is ramified (2 = -i(1+i)^2), so base-2i carries the
  ramification structure, not just the residues. The halving — the
  down-move — is a digit-shift in base 2i, exactly as the parity
  machine's windows are shifts in plain binary.
- **The mod-3 axis lives in ternary (base 3)**, not binary: Z[w] is
  where 3 ramifies (3 = -w^2(1-w)^2), but a bit-format needs base 2
  and 3-adic digits are not bits. The drift's b+1 law IS the ternary
  digit-loss walk, verified digit by digit: each odd step drops the
  top ternary digit of the state.
- **The joint canvas's binary representation = the (base-2i string,
  base-3 string) pair** — the CRT product expressed as the two native
  formats side by side, each shift doing its own prime's work.

## The Gaussian Collatz, run (2026-12-27)

"What happens when you put a complex number through collatz" — the
crate's own gaussian_step (the Z[i]/2 four classes) run honestly:

- **The diagonal carries a 2-cycle**: (1,1) <-> (2,2) forever. The
  real map's 1-4-2-1 has a complex twin, and it is a different loop
  (a 2-cycle on the diagonal, not a 3-cycle).
- **Both axes are invariant** (verified): the real axis carries the
  conjectured-convergent Collatz; the imaginary axis carries its own
  dynamics. The complex plane is three problems laminated: the real
  slice, the imaginary slice, the off-axis wilds.
- **The off-axis orbits escape, explosively** (measured): from (3,1)
  the norm went 10 -> 187,018 in 30 steps; from (10,3), 109 -> 6.4
  billion. The mechanism, the crate's own doc now measured: off-axis,
  three of four residue classes are odd — the Galton board is biased,
  the growth branch fires 3/4 of the time, the drift is exponential.
- **The verdict**: the difficulty of Collatz is an accident of the
  real slice. Complexify and the mystery evaporates into a biased
  walk; restrict to the real line and it returns. The hardness lives
  not in the map but in the measure of integers on it.

## The trivial-cycle + fork census, both sides (2026-12-27)

The Collatz-mirror question (bit patterns choosing the moves; the
1-4-2-1 populate rule) answered by census:

- **The Collatz edge-population rule is a pure bit test, verified**:
  every m takes the 2m pre-image; the (m-1)/3 fork exists iff m = 4
  mod 6 — the low bit clear AND the alternating-bit-sum = 1 (the
  mod-3 trick, zero mismatches over 1..2^16, no division). The
  window's reverse-tree degrees: the spine 1/2, the forks 1/12, the
  average 0.667 (the boundary-cut window).
- **The trivial-cycle census en masse** (every start < 2^18): exactly
  one terminal cycle, {1,2,4} — the 1-4-2-1 loop, the power-of-2
  4-cycle. One cycle in the whole window, as the literature says.
- **The machine side (five certified checkpoints, goal-free)**: the
  Hamming-nearest functional graph's cycles = the machine's trivial
  cycles. All five carry exactly one 2-cycle at small width (the
  2222/2223 pair-cycles; the 2227/2228's [1,2]); the 34-class machine
  carries TEN 2-cycles ([1,24], [2,16], [3,19], [4,12], [5,23],
  [7,22], [21,31], [13,30], [17,18], [28,32]) — the machine is
  littered with trivial loops, the Collatz has one.
- **The power-of-2 cycle test**: no pair in any certified checkpoint
  sits at Hamming distance 1 — the narrowest instruction is 10 bits
  (2222/2244), 14-16 elsewhere. A 1-4-2-1-style cycle needs
  single-bit deltas; the certified machines CANNOT carry one. The
  machine's trivial cycles are coarse-instruction loops, not
  bit-twiddled ones.
- **The detector correction (banked so it stays fixed)**: the
  all-goals "full sink" sweep is vacuous (the goal itself is always a
  strictly-closer step, so every goal trivially captures every
  state); the nearest-step greedy wanders (it minimizes step size,
  not goal distance). The goal-free functional-graph census (the
  cycles + the in-degrees) is the detector with teeth.
- **The sudoku design, named**: the target signature = one trivial
  cycle with single-bit deltas + the fork share ~1/12 + the spine
  structure. The constraint-propagation run = the next build: lock
  the cycle's masks (the unit deltas), propagate the fork degrees
  through the delta multiset, and let the census score the survivors.

## The P-problem question, answered by walking the pipeline (2026-12-27)

Patrick: "we should have bell polytopes down to a P problem now, right?"
The honest pipeline read — where the polynomial-time claim stands and
where it does not:

- **The certified-P parts** (the working code, the polynomial steps):
  the vertex enumeration (the 2^sum behaviours), the affine
  coordinates, the integer-row rref (the fraction-free elimination,
  the tracked denominators), the gift-wrap class partition, the
  checkpoint save/load, the mask/ray census off a loaded checkpoint,
  the descent/cycle/fork censuses (this batch). All polynomial in the
  vertex count, all in the repo as run examples.
- **The exponential walls, named precisely**:
  1. The vertex count itself is 2^(a·oa + b·ob + ...) — the input's
     combinatorial measure, not the algorithm's cost. The class
     enumeration walks it. P in the OUTPUT size, exponential in the
     scenario's width — the same class as every convex-hull method.
  2. The DD certification (the facet/ray dual step) is the LP
     unlikability: the pivot path is polynomial per class under the
     simplex's practical behavior, but the facet count it must emit
     grows like the census ledger (129,096 at q8) — output-size
     exponential again, not algorithmic.
  3. The q12 census is bounded by rung-walk breadth, not by any
     closed-form polynomial in log-space — the honest state: the
     pipeline is output-sensitive polynomial, not P in the input
     size.
- **The verdict sentence**: the Bell polytope pipeline is a
  polynomial-time CERTIFIER over a exponentially-sized output —
  "P problem" in the sense that matters for the census work (no
  heuristics, no numerical fallbacks, everything exact and
  reproducible), not in the sense of poly(log) input-to-answer.
  The distinction banked so the paper says it right.

## The Index page: the classes addressable by name (2026-12-27)

Patrick's trait-ladder ask: Iterator -> ExactSizeIterator done (the
census knows the count) — can Index follow, addressing vertices by
name? The answer, built and verified (examples/vertex_index.rs):

- **The class's IPv6 name = its CIDR prefix list**: a class is a SET
  of v-addresses, so its name is not one hextet but the mask's
  maximal runs as start/prefix pairs. The run-list reconstructs the
  mask bit-for-bit — uniqueness is STRUCTURAL, not hashed. Measured:
  34 names, 34 distinct.
- **The Machine newtype**: the checkpoint wrapper, len() = 34,
  Index<usize> by position, Index<&VertexAddr> by name. The trait
  ladder complete: iter, ExactSize, Index.
- **The m-table verified live from the checkpoint, not memory**:
  34/34 popcounts agree with the banked inventory. The known
  instructions re-read through Index: c0 -> c9 = 22 bits (the
  debugger's receipt), c2 -> c16 = 24 cells (the fork's receipt).
- **The new invariant column — the run count**: the noble gas c15 is
  the MOST aggregated subnet (5 runs: 0/12, 16/12, 32/12, 48/12,
  64/192 — four aligned /12 blocks and one /192 mega-block), while
  the gateway hub c16 is the most fragmented (46 runs). The
  aggregation spectrum: c15 (5) <- the funnel's mouth is also the
  prefix list's cleanest aggregate; c16 (46) <- the hub is sharded.
  The next census column: the run count per class, all 34.
- **The promotion path**: the types are example-grade now (the
  breadcrumb); the core promotion (VertexAddr + Machine into maph
  proper, const-generic over the width) rides the queue's
  const-generic/Index pass.

## The harness's first full bite: three claims corrected (2026-12-27)

The first CI cycle to reach the claim harness caught three witnesses
failing their own censuses — claims written earlier that had never
once run. The corrections, all verified live:

- **TheDeltasAreEdgePatterns: RETRACTED.** The universal "every delta
  cell is edge-adjacent to an agreement cell" is false: 9,372 of
  85,696 delta cells (all 1122 ordered pairs) have no agreeing
  4-neighbor, and 3,660 have no agreeing 8-neighbor either. The
  deltas carry block interiors, not just edges — the c0-vs-c2 cell
  (5,13) is 4-surrounded by delta. The claim was verified 24/24 by
  eye on ONE pair and universalized without a census. The edge
  reading survives as a tendency (89% of delta cells touch an
  agreement cell), not a law. The retraction note lives in
  theorems.rs; the measurement in witness_probe2.rs. The registry
  drops to 321.
- **TheNobleGasIsTheGlobalMinimum: witness corrected, claim holds.**
  The sentence's walk ("a neighbor closer to c15 than the state
  itself, at every step") is the GOAL-CLOSER walk — monotone, cannot
  cycle — but the witness implemented the nearest-STEP walk, which
  the canopy census had already shown cycles. Corrected witness:
  32 of 33 states ride real non-goal downhill edges into c15, 1
  jumps direct — the noble gas genuinely attracts.
- **TheRungLadderConverges: witness corrected, claim restated.** Same
  disease, plus the honest content: the funnel is real exactly where
  the machine has room — the >=3-class rule, measured 0, 0, 3, 7, 32
  funnel riders against 2, 2, 7, 11, 34 classes across the ladder.
  The two-class machines are pure jumps (structural). The spine
  receipts live in the delegation claims.
- **The skip channel**: witnesses whose evidence is a machine-local
  banked checkpoint now refuse with a `skipped:` payload and the
  harness reports them by name — nothing silently passes. The cert
  dir honors MAPH_CERT_DIR.
- **The lesson banked**: a decide-mirror over samples is not a
  runtime census; the first full harness pass is where universalized
  by-eye claims meet their counterexamples. The funnel walk's
  lesson: the sentence says goal-closer; the code must not say
  nearest-step.

## The vocabulary census: the masks are five-tier combinatorial objects (2026-12-27)

Patrick read the geography panels as "just permutations/combinations"
— the top rows of c16/c5 showing combinations of colors spanning one
row, then the next, then a third. The census confirmed it and found
a discrete invariant:

- Every class's 16 row-patterns (the row's lit vector over fb) drawn
  from a tiny vocabulary; the distinct-count takes EXACTLY FIVE
  values across all 34 classes: {2, 4, 9, 12, 16} — 1 + 10 + 7 + 4 +
  12 = 34, no class between tiers.
- c15: vocabulary 2 (fff0 + ffff, the continent). The 4-tier = the
  a1-pairs merged and the a0-blocks paired (the (Z/2)^2 action): c16
  is four patterns {1111, 000f, fff0, eeee} permuted. c0's rows 4-7
  are LITERALLY rows 8-11 (the period-4 twin, vocabulary 12). The
  16-tier = every row distinct.
- The two entropies disagree where it matters: c16 is boundary-high
  (46 runs) but vocabulary-4; c27 is run-count-mid but vocabulary-16
  (maximally aperiodic). The boundary entropy (the run count) and
  the combinatorial entropy (the row vocabulary) are separate axes;
  the classes where they disagree are the interesting ones.
- The color made it visible: each run carries a hue, so a row's hue
  sequence IS its pattern, and the permutations are the vocabulary
  recurring. (permutation_probe.rs)

## The machine family: the generality census (2026-12-27)

"How general is the machine?" — every certified checkpoint loaded,
the laws re-tested (machine_family.rs):

- **The seven machines**: (2,2,2,2) 2 classes, (2,2,2,3) 2, (2,2,2,7)
  7, (2,2,2,8) 11, (2,4,2,4) 34, (2,3,2,3) 4 (the spike-006
  hex-trit machine), (2,3,2,4) 9. Grids 4x4 to 16x16 to 9x16.
- **Every machine carries exactly ONE vocabulary-2 class** — the
  continent signature, the noble-gas analog, at every scenario. The
  tier sets: {2,4} at the narrow rungs, {2,4,9} at (2,3,2,*), the
  full {2,4,9,12,16} only at (2,4,2,4) — the tiers deepen with the
  machine's width.
- **The funnel rule holds 7/7**: funnel nonempty iff n >= 3 —
  measured 0/0/3/7/32/2/7 riders against 2/2/7/11/34/4/9 classes.
  The rule is general, not a 2244 accident.
- **The color matrix view renders at every grid**: the CIDR
  run-tinting is width-agnostic; the newcomers' panels (9x9 and
  9x16, family_bell_2333.png / family_bell_2334.png) show the same
  continent-archipelago anatomy with 3x3 digit blocks.

## The polytope map: the whole-machine incidence matrix, live (2026-12-27)

Patrick's XKCD-internet-map ask: a big ol matrix of the whole
polytope, each sub-matrix clickable, entirely driven by calculations.
Built: polytope_map.rs (the emitter — the funnel order, the runs,
the vocabularies, the tiers, the popcounts, the 34 masks as hex,
all computed from the banked checkpoint via maph's parser) +
playground/visual/polytope_map.html (the page). The matrix: 34
class-rows in the funnel ladder x 256 vertex-columns in the address
space, the CIDR seams visible as the fa-group lines; click a row =
the class's subnet panel with the runs/vocabulary/lit/d15; click a
column = the vertex's owners (the chips clickable through to the
class panels). The u64 masks decode as low/high 32-bit halves in the
browser (the JS bitwise ops are 32-bit). Verified live in the
browser: zero errors, the drill-downs return the census numbers, the
continent's row opens gold. The en-route bug the probe caught: the
emitter's {:?} over a joined string made one-element arrays of
strings — the plain interpolation fixed it.

## The ribosome reading (2026-12-27, Patrick's)

The polytope map "looks like DNA" — and the machine already carries
the tape/reader/product shape in its own banked parts. The mapping,
with its honest boundary:

- **The tape** = the address string (the clock's rising edge loads
  it: "the tape loaded — the address string as the (fa, fb)
  matrix" — already in the donut PC's clock panel).
- **The codons** = the 4-bit b0 nibbles at each (fa, b1) cell — a
  4-letter alphabet (the phases {0,1,w,w^2}) with degenerate
  readings, like the genetic code's 4 bases over 3 positions. The
  row-vocabulary census IS a degeneracy census: c16 reads the tape
  with 4 codons, c0 with 12, the 16-tier classes with the full
  table.
- **The translation** = the XOR instruction execution (the delta's
  moved bits) — deterministic where the ribosome is stochastic.
- **The start and the stop** = c0 (the dense core the machine steps
  from) and c15 (the noble gas absorbing every descent) — the
  machine's own start/stop structure, certified.
- **The proteins** = the descent paths (the funnel ladder reads the
  routes, the auth-path siblings read the branches).

Where it breaks: no chemistry, no error correction, no replication;
the incidence matrix's band look is the gel/coverage-track rendering
genre. The cute part that is NOT a coincidence: both systems are
small alphabets over a 4-base code with degenerate readings and a
start/stop structure — the vocabulary census measures the
degeneracy, and the funnel measures the reading's direction.

## Spike 007 — the gene map: the synthetic-lethality screen (2026-12-27)

Patrick: "how we established what genes do what" — and the
correction that shaped the spike: "that's literally what we do with
the rays" — the double description IS the knockout instrument (each
ray a wall, the classes what survives the cuts). Spike 007 runs the
knockout logic at the gene level: the CG lift's 49 columns, each
vertex's row sparse (1-2 nonzeros), each class's ray expressing the
genes it needs (gene_map.rs):

- **The single knockouts: 49/49 zero-collapse.** No single gene
  decides any class pair — every pair of class rays differs in >= 2
  columns. The machine is maximally redundant at the single level:
  genetic robustness, measured.
- **The synthetic-lethality screen: exactly 2 lethal pairs of 1176** —
  genes {5, 12} and {20, 22}, each collapsing exactly one class pair:
  {5,12} holds c11 and c16 apart; {20,22} holds c10 and c13 apart.
  The near-twin classes are held apart by exactly these gene pairs —
  the machine's minimal distinguishing code, found by the knockout
  method, not by inspection.
- **The gene profiles**: the a-block genes drive 40 vertices each;
  the expressions span 8-27 classes in 3-4 distinct values each —
  the genes are broadly expressed, the class identity lives in the
  value COMBINATIONS, not in any gene's presence.
- **The open face**: the triple knockouts (the triple-lethal
  census), the gene-map render (the 49 columns x the vertex sets as
  the wiring diagram), and the same screen on the (2,3,2,4)
  humdinger.

## The DNA math, grounded (2026-12-27)

"Any relevant DNA math? Did we accidentally build a ribosome
emulator?" — the grounded answer:

- **The error-minimization theory** (Woese 1965; Haig & Hurst 1991:
  1 in 10^4 random codes better; Freeland & Hurst 1998, "The Genetic
  Code Is One in a Million": 1 in 10^6 with realistic mistranslation
  biases): the measured quantity is the LOAD — the average effect of
  errors on meaning. Spike 007's knockout census measures OUR code's
  load: the single-gene synonymy is 100% (49/49 zero-collapse)
  against the genetic code's ~23-25% overall point-mutation
  synonymy (~67% at the third position). The machine's code is MORE
  degenerate at the functional level than DNA — the wobble
  hypothesis (Crick 1966) at full strength.
- **The neutral networks** (Schuster & Fontana 1998, "Chance and
  Necessity in Evolution: Lessons from RNA"): the genotype-phenotype
  maps are many-to-one, the neutral networks percolate the sequence
  space, the percolation threshold ~0.37 for 4-letter alphabets. Our
  machine IS a GP map: the genotype = the mask/ray space, the
  phenotype = the class identity. Two nullities measured, distinct:
  (a) the 34 class rays are LINEARLY INDEPENDENT (the rank 34, the
  ambient nullity 15 — no class is a mix of others, ray_rank.rs);
  (b) the carried synonym nullity 20 (the mask->ray
  underdetermination): each class's ray sits in a 20-dimensional
  synonym family — the neutral-network dimension, 20/49 ~ 0.41,
  ABOVE the ~0.37 RNA percolation threshold — suggestive, honestly
  flagged: different spaces, different link definitions, not a
  proof.
- **The verdict on the emulator**: the skeleton yes, the emulator
  no. Built deliberately: the tape (the clock), the read head, the
  start/stop (c0/c15), the degenerate code. Discovered afterward by
  the censuses: the neutrality, the wobble, the synthetic-lethal
  pairs. Missing for a true emulator: the tRNA adaptor layer (the
  many-to-one map is direct), the kinetics and error editing (GTP
  proofreading), the unbounded tape, and the polymer product (ours:
  the descent path). The honest name: a degenerate-code transducer —
  and a new instance of the GP-map class Schuster's field studies,
  testable by their methods (the knockout screen IS their
  essentiality method).

## Spike 008 candidate — the tape of matrices, the half-stride intermediate (2026-12-27, Patrick's)

The riff: overlapping tapes reaching into the neighboring matrix via
the clock's expansion/contraction cycle; a tape of MATRICES where
one cell communicates with the next by moving the operation window
half a stride; "when we untangle the matrix to an array, half of one
cell's bits and half of the next cell's bits make up the intermediate
cell" — like an in-progress protein piling up before detaching into
a free-standing object.

The mapping to the banked machinery, all three parts already
certified primitives:

1. **The half-stride intermediate = the tower's interleave** — half
   of a's bits and half of b's bits IS the Morton packing (the
   certified round-trip). The vertex space already IS two tapes
   interleaved into one address; the tape-of-matrices is the next
   rung of the same tower, and the clock's expansion/contraction is
   the stage structure that walks it (the same stride halving the
   butterflies do).
2. **The pile-up before detach = the pre-carry sum, enforced as
   discipline.** The exact-arithmetic core's accumulation law: the
   intermediate piles up unreduced, bound to its producer, and
   detaches into a free-standing (canonical) object only when the
   ceiling triggers the gcd/rref normalization — never silently, no
   early detachment, the detach always exact and auditable. The
   protein image is the carry discipline.
3. **The honest math name: overlap-halved convolution** — windows at
   half-stride, intermediate cells of the shared bits, carry as the
   detach; the reaching-in is the halo, the expansion/contraction
   the window.

The testable question (the census to run): form the interleaved
intermediate words between adjacent matrix-cells of the certified
machine and measure the intermediate's spectrum against the
separated cells — does the pile-up zone carry class-relevant
structure (a nascent-class signal) or is it pure carry noise? One
bounded run off the checkpoint.

## Spike 008 run — the half-stride census results (2026-12-27)

The pile-up zone is NOT pure carry noise — and it does not spawn new
classes. The findings (half_stride.rs, the 33 funnel-adjacent pairs):

- **The design flaw, confessed**: the nascent-class test as written
  (the intermediate nearer a class than both parents) could never
  fire — the parents ARE classes at d0 from themselves. The honest
  replacement signal: the even/odd distance SPLIT.
- **The split is the structure**: the disagreement between adjacent
  classes concentrates non-uniformly across the even/odd v positions
  (= the b0 low bit!). c15-c16 splits 58 even / 24 odd (2.4:1);
  **c2-c6 splits 0 even / 8 odd — the pair differs ONLY in the
  b0-low-bit half**, and the even/odd intermediate of c2 and c6
  EQUALS c6 exactly: the half-stride intermediate is an EXISTING
  class. The in-progress protein was already detached — the
  half-stride degeneracy is real: some class pairs live entirely in
  one half of the stride.
- **The intermediates land in the class-like band**: the run counts
  25-56 against the machine's 5-49 — the pile-up zone is
  shape-compatible with classes even when it is not one. The mean
  even/odd deviation is ~0 (-0.02) with pair-specific excursions
  (|dev| up to 16) — the structure is per-pair, not a global bias.
- **The AND overlap (the reach-in zone): 2254 vs the independence
  expectation 1293 — 74% above**. Honestly flagged: the funnel
  ordering makes adjacency = similarity, so part of the excess is
  the ordering's construction; the control (the same census on a
  shuffled ordering) is the follow-up.
- **The verdict**: the half-stride structure EXISTS — the machine's
  distinctions are b0-bit-localized for some pairs, and the
  intermediate cells can equal existing classes (the c2-c6
  degeneracy) — but the pile-up zone does not spawn new classes.
  The seam carries real, localized structure: the
  "in-progress protein" sometimes IS a folded one.

## The half-stride spot's operation candidates + the machine as oracle (2026-12-27)

"Basically a spot where some operation could occur" — the candidates,
ranked by what the machine already owns:

1. **The phase conjugation** (the strongest — the machine owns the
   op): the conjugation maps the phase index k -> -k mod 4
   ({0->0, 1->3, 2->2, 3->1}) — it bites EXACTLY on the odd-b0
   positions and fixes the even ones. The half-stride spot is where
   conjugation acts, and the certified finding "up = the conjugate
   of down" is already its signature. The c2-c6 degeneracy (the pair
   differing only in the odd half) is the op's footprint.
2. **The second difference (the discrete Laplacian)**: the Laplacian
   acts across the half-stride — the midpoint between two cells is
   where the second derivative lives; the symmetrizer (the average/
   difference at the midpoint) is the same spot's other op.
3. **The carry** (the forbidden-silent one): the detachment op — our
   arithmetic only allows it as an exact auditable event.

The lattice mysteries the machine could accelerate:

- **The q12 pre-registration (the oracle)**: the family census's
  three laws as predictions for the 17-class humdinger before it is
  walked: (a) exactly ONE vocabulary-2 class (the continent/noble
  signature held 7/7); (b) the funnel rule (nonempty iff n >= 3,
  held 7/7); (c) the tier set deepens with width (q12's >= the
  five tiers). The machine pre-registers the new machine's anatomy
  before the walk — the census as oracle.
- **The typewriter's 561 selector pairs**: the tier census applied
  to the edit grammar's masks = the selector classification without
  the algebra grind.
- **The delegation nesting** (designed, never run): the funnel walk
  computes each rung's routes in one pass — the nesting check is the
  funnel comparison across rungs.
- **The crystallographic restriction table**: the digit-block
  decomposition per mod-p (2 square, 3 hexagon, 4 nested squares,
  5+ none) — the block census classifies the periodic geometries.

## The phylogenetic reading: the theory fleshed (2026-12-27, Patrick's starfish)

"You share 99% of your DNA with a starfish" — the vertex snapshot as
the genome. The census (phylogeny.rs) quantified it, and the
certified machinery already carries the rest of the theory:

- **The starfish number**: every class shares a mean **97.9%** of its
  smaller genome with c15 (the range 96-99%) — the machine's "99%
  with a starfish" is LITERALLY true, and it is the quantitative
  shadow of the certified common-ancestry theorem
  (TheNobleGasIsTheGlobalMinimum: every state descends to c15). The
  shared bulk and the descent are the same fact read twice.
- **The between-species diversity**: the pairwise Jaccard 0.15-0.86,
  the mean 0.436; the shared-of-smaller mean 74.5% (the quartiles
  62/76/88). The top siblings: c2 x c16 at 0.860 (the funnel's hub
  pair!), c13 x c30 at 0.855 (the near-twin, the Hamming-10 pair).
- **The phylogeny** = the certified descent tree: the greedy
  nearest-neighbor walk on the Hamming metric IS the
  nearest-neighbor-joining phylogeny construction, run on the
  certified distance matrix. The tree exists and is drawn
  (descent_tree.rs).
- **The molecular clock** = the funnel layers: the Hamming depth to
  c15 spans 82-187 (the mean 151) — the genotype distance IS the
  lineage depth by construction.
- **The conserved homologs** = the delegation families (the noble
  gas recurring at every rung = the conserved gene; P3's embedding
  prediction = the conserved synteny).
- **The epistasis** = spike 007's synthetic-lethal pairs ({5,12}
  holding c11/c16 apart, {20,22} holding c10/c13).
- **The neutral networks** = the nullity-20 synonym space; **the
  code degeneracy** = the vocabulary tiers.

The theory's new falsifiable predictions: (a) the homologous classes
(the recurring families) should show HIGHER Jaccard than the
non-homologs — checkable at q12 against P3's embedding; (b) the
phylogeny built from the deltas should AGREE with the phylogeny
built from the shared bulk (the two tree constructions — the
descent tree and the UPGMA on the Jaccards — should give the same
topology; a disagreement = the metrics disagree, a real finding).

The honest boundaries: no populations, no selection, no
recombination; the phenotype = the class geometry (the
mask-to-ray map); the machine's evolution is a certified walk, not a
population process.

## The walk-free shape question (2026-12-27, Patrick's)

"Can we generate the shape without the O(big) vertex walk, if we
only need the relationships?" The honest split:

- **Walk-free today**: the class count (the birth law's accumulator,
  17 at q12), the conserved structure (the delegation ladder), the
  reserved pair (the cyclotomic arithmetic), the growth law. The
  census-as-oracle (P6) IS the walk-free part standing.
- **The walk's unique product**: the class identities (the masks,
  the deltas, the funnel, the tiers). The honest scar: the rung-12
  exact strikes came back 0/48 — the naive arithmetic
  ray-generation missed every class. The newborns' identities were
  "the geometry's gift."
- **The lane that exists**: the separable transform over the field
  arithmetic (ModP, the q16_radius5 machinery) computes any known
  class's full exact spectrum in seconds — "the walk is the cost;
  everything after it is seconds."
- **Spike 009 design — the arithmetic proposes, the geometry
  disposes**: enumerate the candidate value-functions from the
  constrained mode lattice (the subfield confinement, the integer
  radii, the axial support — plus the J-block cross-term modes the
  0/48 misses suggest the constraint set lacks), certify each
  candidate with the tight-set convexity check (Face::certify). The
  DD's find-step replaced by a propose-and-verify loop; the cost
  model: the candidate-lattice size vs the vertex count. The 0/48
  says the naive candidate set was wrong, not that the lane is
  closed.

## The nomenclature hierarchy + the OpenGL stack answer (2026-12-27, Patrick's)

The hierarchy from the root, each object born from the previous:

1. **The scenario** (sa, oa, sb, ob) — the four numbers; the root of
   everything. It defines:
2. **The polytope** — NS (the no-signaling set), the convex body.
3. **The vertices** — the polytope's extreme points: the behaviors,
   the strategy torus's points (4^4 = 256 at (2,4,2,4)); the
   addressbook's addresses.
4. **The modes** — the Fourier dual coordinates (the (fa, fb)
   frequencies); the spectrum lives here; the subfield/ring laws
   constrain which modes may carry energy.
5. **The rays (the functionals)** — the exact value-functions over
   the vertices, 49-wide at (2,4,2,4); the class's "gene expression"
   (spike 007's reading). The facet law ties 4 to 3: the functional
   vanishes exactly on its tight vertex set.
6. **The faces / the facets** — the polytope's boundary pieces: a
   vertex subset certified as a face; a facet = the codim-1 wall.
7. **The group G** — the scenario's symmetry group (the party
   digit-permutations and the phase rotations; |G(2,2,2,4)| =
   2,654,208 = 16(7!)^2, kernel-checked).
8. **The orbits** — the G-orbits of facets.
9. **THE CLASSES = the facet-orbit representatives** — the census's
   currency: 34 at (2,4,2,4). The class = the orbit-class of walls;
   the nomenclature's root is the scenario, and "class" is
   orbit-class shorthand. The mask = the representative's tight-vertex
   snapshot; the stabilizer = the subgroup that fixes the
   representative.

The OpenGL stack question: pushing/popping transform matrices along
the walk — does it only help find vertices, or classes? **The
answer: it finds CLASSES, because the class IS the transform
closure.** The orbit of a facet = its images under the group's
transforms; a transform stack IS the group action enumerated. The
walk finds one representative; the stack generates the orbit; the
dedupe certificate is Theorem B (the marginal orbit signature); and
the STABILIZER falls out of the stack itself: the transformations
that map the object to itself are the stack subsequence that
returns to the same frame — the OpenGL pop-to-same-view as the
stabilizer witness.

The certified precedent: the orbit-DD already runs this (the
intermediate-ray explosion folded back by the orbit symmetry — the
measured collapse x9.3, x24.3, x72.5 at q = 3, 4, 5, growing ~2.6x
per rung). The nuance: the stack acts on the DUAL side (the rays and
the modes, the 49-wide functionals) — the walk's cost is the ray
enumeration, not the vertex list, so the stack folds the explosion
where the explosion actually lives. The q12 implication: the
collapse factor grows with the rung, so the stack's leverage is
highest exactly where the wall is thickest — the hours-long q12 walk
is the tail call the stack shortens.

## The OEIS verdict (2026-12-27, Patrick's question)

"Are any of our strings in the OEIS?" — searched: the class ladder,
the facet ladder, and the distinctive singletons:

- **The facet ladder 24, 96, 424, 1840, 7736, 31808, 129096: NO
  RESULTS** — new territory. **11665992 (the (2,2,4,4) facets): NO
  RESULTS.** The census's facet sequences are not in the
  encyclopedia.
- **The class ladder 2, 2, 4, 4, 7, 7, 11: 16 substring hits, all
  partition-theory near-misses** (the mex sequence A064410, the
  restricted-partition families A099383, A197122, A3419xx) — none
  matches our continuation (A064410 goes 11, 12, 17 where ours goes
  11, 11, 17 — the prime-pulse birth law is not the partition
  recurrences). Our neighborhood in the encyclopedia is the
  partition/mex families: the slow-accumulation shape, not the law.
- **129096**: appears once, as a single cell of A283613's triangle
  (the linear-arrays table) — coincidental.
- **2654208** (= 16(7!)^2, the stabiliser order): 29 substring hits —
  the cutest: A340562's 4th term, a(n) = the product of
  (4 sin^2(j pi/n) + 4 sin^2(k pi/n)) over the (n-1)^2 pairs — the
  LAPLACIAN eigenvalue product on the n x n torus grid. The numeric
  coincidence with a structural wink (the torus), flagged as
  exactly that.

**The verdict**: our sequences are new — the facet ladders and the
class ladder are OEIS-blank. The submission candidate: the class
ladder (2, 2, 4, 4, 7, 7, 11, 11, 11, 11, 17 at the prime pulses)
with the birth law as the formula — the prime-pulse accumulation is
the sequence's distinguishing feature against the partition
near-misses.

## The conjugate death law — Patrick's conjecture, tested (2026-12-27)

"Ours would have gone to twelve but for the death law that does a
-1 there." The alignment against A064410 (the mex-partition
sequence, the OEIS near-miss):

- **Verified at the bite point**: A064410 = 12 at q9 where ours = 11
  — the +1 gap opens exactly where the prime-gate silence begins.
  The ladder is IDENTICAL through q8 (the increments [0,3,0,4] at
  q4-q8 match term for term).
- **The death law's identity, found**: the divergence after q9 is
  not a running -1 — A064410's increments [1,5,2,8] vs ours
  [0,0,0,6] are the un-collapsed vs the collapsed counts. The
  mechanism: **f(p) = (p+1)/2 is EXACTLY the antipodal pair count of
  the (p+1)-ring** (verified 2/3/4/6 at p = 3/5/7/11, including the
  self-antipode at the half-turn). The conjugate death law is
  ALREADY BANKED in the census's own words: "the circle's antipodes
  collapse" — the ring's antipodes are one class, not two. The
  birth law counts pairs; the death law is the collapse that makes
  it pairs.
- **The honest arithmetic**: A064410's q9-q12 increments sum 16,
  ours 6 — the collapse redistributes but not by a clean factor;
  the exact redistribution rule is open. What is exact: the
  mechanism (the pair count) and the bite point (q9).
- **The mex connection sharpened**: A064410 = A000041 - 2 A001522
  (the partitions minus the mex-family) — our neighborhood in the
  encyclopedia is the mex/partition accumulation; the birth law's
  distinguishing feature against all of them is the antipode
  collapse priced into the pair count.

## The Metal question for the sweeps (2026-12-27, Patrick's)

"Are those sweeps metal-izable?" — the state:

- **Rung 1 already ported**: gale_metal.rs — the DD cut loop's
  SCREEN kernel (the candidate-pair filter opening every cut), the
  #[metal]-tagged const fn core shared by the CPU path, the tests,
  and the GPU lowering; validated against the Pebble reference on
  classes #6/#8. The exactness contract survives: the kernel works
  on the SUPPORT MASKS (the pow2-aligned bitsets + the hologram
  word) — the u64 popcount/unions are exact integer ops,
  Metal-native; the i128/rationals stay CPU-side.
- **The open measurement**: the deep steps' heavy tail = the
  coplanarity/adjacency work BEYOND the screen. Whether Metal pays
  there is workload-shaped (the skill's rule: re-measure per kernel,
  never reuse the number). The instrument: the prefix A/B — run the
  DD to step N, take the genuine intermediate state, feed both
  engines the next real cut, sweep EVERY cut (the pool sizes swing
  orders of magnitude across the run: small at the ends, giant
  mid-run; the crossover verdict needs the whole distribution).
- **The measured crossover precedent**: the popcount-union screen
  crossover sits between 10^8 and 10^9 pairs — below it the CPU's
  tight loop wins, above it the GPU takes over at ~10x. The DD's
  cut pools need the same measurement.
- **Spike 010 candidate**: the cut-sweep A/B on the q12 probe's real
  intermediate states — the per-cut pool sizes, both engines'
  timings, the verdict per cut. The walk currently grinding is the
  data producer the A/B needs.

## The Metal genericity + the wiring audit (2026-12-27, Patrick's challenge)

"The metal should be generic — every scenario benefits. If it's
already metalized, why are we only on 12 cores?" — the audit:

- **The screen kernel is built, tested, and NOT wired**: zero call
  sites in gale_dd.rs — the production cut loop runs its own inline
  CPU screen. The Metal dispatch lives in the maph-gpu quarantine
  crate (the Linux-CI-safe exclusion, the skill's discipline); the
  integration rung was deferred, not forgotten.
- **The width is the genericity gap**: no const W on the kernel
  emission — the per-scenario mask word-count should ride ONE
  const-generic kernel (the standing const-generics rule), from
  (2,2,2,2)'s 1-word masks to q12's 9-word.
- **The wiring is gated on the A/B** (the skill's rule): the
  crossover precedent 10^8-10^9 pairs for the popcount-union screen;
  the verdict needs every cut swept (the pools swing orders of
  magnitude across a run). Spike 010's program: (1) the const-W
  pass, (2) the prefix A/B on the q12 walk's real intermediate
  states, (3) the feature-gated wiring through maph-gpu only if the
  A/B says the GPU wins the giant cuts — regime-switched, never
  unconditional, the CPU path the default, the parity tests the
  gate.
- **Why 12 cores is the right baseline**: the grinding q12 probe IS
  the A/B's data producer — its per-cut states are the genuine
  intermediate inputs both engines need.

## The correction: the const pass already exists (2026-12-27, Patrick's)

"we already did a const pass, double check your assumptions" — the
check, and the correction:

- The Metal kernels ARE width-parameterized already: the #ifndef
  defines (GALE_MASK_U4, GALE_MASK_U32, GALE_MASK_BITS) are
  externally supplyable compile-time parameters — the same source
  compiles for any scenario's width via the defines (q12's 10-word
  masks = GALE_MASK_U4 5u, GALE_MASK_BITS 1280u, no source change).
  The w4 fn is the reference specialization, not the limit. The
  port's commit: 46c6bc1a (the six rungs + the objc2-metal
  quarantine, PR #230).
- My redundant gale_screen_metal_source_w was reverted before
  landing. The check-before-write rule takes another scalp: the
  const-genericity question was answered by the defines design.
- **The actually-remaining work**: the DISPATCH passing the right
  defines per scenario (the parameters flowing from
  words_for_bits(scenario) into the runtime compile's options), and
  the per-cut A/B (spike 010) — the wiring rung, not a source
  rewrite.

## The q12 A/B, run — the parity proven, the crossover split named (2026-12-27)

The regen_sweep on (2,2,2,12) ran green: EVERY cut's sets EQUAL —
the GPU kernels agree with the CPU bit-for-bit on the real q12
states. The honest reading:

- **What it measured**: the NS-solve's cut-by-cut (the gale matrix's
  96 constraint eliminations, pools 34x68 -> 34x48, candidates <=
  2112). The max_cut 412 bound never engaged — the NS solve has 96
  cuts.
- **The verdict on these cuts: the CPU wins by 50-17000x** (0.01 ms
  vs 0.25-174 ms — the dispatch overhead dominates the small pools,
  the skill's rule confirmed on real data).
- **The correction to my framing**: the DD-walk's giant cuts (the
  9.94M-ray working set at step 409, the ~10^11 candidate-pair
  space) are a DIFFERENT pipeline than the NS solve — this sweep did
  not measure them. The DD-side A/B needs the walk's per-cut state
  dumps (the next rung of the harness).
- **The state of the question**: the parity proven everywhere; the
  small-cut verdict the CPU; the giant-cut crossover OPEN for the
  DD-walk's cuts specifically. The probe's grind = the CPU baseline
  accumulating.

## The batching memory, confirmed (2026-12-27, Patrick's)

"we found the gpu transfer overhead bottleneck and implemented
batching" — verified: Pebble/Metal.hs carries the batch kernels
("Batch exact Z[i] 4D Torus DFT over batch_count signals", "Batch
Fourier Mace Screener") — the amortized-dispatch design. The maph-gpu
port inherits it at the cut grain: one dispatch = the whole cut's
candidate pairs. The q12 A/B's numbers show the amortization working:
the cut-1's 174ms = the cold pipeline compile, the warm dispatches
0.25-1.29ms — the transfer overhead is not the blocker; the
small-pool regime is. The giant DD cut = one dispatch carrying
~10^11 pair-threads — the batching's natural expression. The
remaining open question stays the DD-side giant-cut crossover (the
regen_sweep measured the NS-solve's cuts; the walk-side dump A/B is
the next harness rung).

## The GPU restart decision + the const-W wall (2026-12-27, Patrick's call)

"use the fast one" — the audit's conclusion and the two-track:

- **The wall named precisely**: the CPU cut loop is const-generic
  (Pow2Mask<W> — q12's masks = W=16 words) but the GPU API is
  hardwalled at W=4: screen_pairs_gpu takes [[u64; 4]] and the
  pipeline cache holds ONE compiled screen built for W=4. The MSL
  defines design supports any width (#ifndef GALE_MASK_U4 — for
  W=16: GALE_MASK_U4 8u, GALE_MASK_BITS 1024u) — the pass needs the
  signature, the marshalling loop, the per-W pipeline cache (the
  HashMap<W, Pipeline>), and the parity per width.
- **The scope, honest**: the session-shaped work (the signature, the
  marshalling, the per-W pipelines, the parity at W=16 against the
  CPU reference, the walk-side bridge through the quarantine
  architecture). Not a flag flip; rushed edits invite the
  self-consistency trap (the parity gate only as independent as its
  oracle).
- **Track 1 launched**: the CPU walk (the materializing, the 12-core
  rayon screen — not the count-only probe) with the cap 12M and the
  checkpoint output bell_2212_17classes.masks. The insurance: it
  grinds at whatever speed; the user's call was to not wait for it.
- **Track 2 scoped**: the const-W pass + the walk-side bridge = the
  fast path's build, the fresh focused session, the parity gates per
  the skill's ladder. The crossover arithmetic (the giant cuts
  ~10^11 pairs vs the 10^9 line) says the verdict will be the GPU's;
  the A/B's parity (the sets EQUAL on the q12 states) means the
  kernels are ready — only the width bridge is missing.

## The two-pass correction (2026-12-27)

The walk's log interleaves TWO DD passes (the count pass, then the
materialize pass — each re-logging steps 1..507 with its own clock).
The "the walk was flying" read was wrong: the step 424 @ 55.5s line
was the COUNT pass's cruise, not the post-explosion state. The
walk's true profile: the count pass cheap, then the materialize
pass's step-409 explosion (the 9.94M transient) and the step-410+
GIANT GRIND — the same hours-wall as the probe, ~1 core, ~98 steps.
The elapsed-backward tell (63.4s at 409, then 55.5s at 424) was the
two clocks, missed. The CPU walk is killed for good per Patrick's
order; the q12 delivery = the GPU lane's job entirely. The lesson:
read the log's pass structure before reading its pace.

## The quantum-mechanics rummage (2026-12-27, Patrick's)

"we've basically got the mechanics part of quantum mechanics" — the
honest inventory: the kinematics certified (the convex state space,
the rays as the observables, G with the kernel-checked stabilizers,
the vocabulary tiers as the degeneracies, the certified Bell
separation as the program's root); the dynamics = our own discrete
machine, not Schrodinger's — the mechanics without the physics, the
identity Bell's inequalities forced.

The helpful math, honestly applicable: (1) the representation
theory of G — the orbit method: G's irreps (the wreath product, the
computable character tables) should classify the classes; the test =
the irrep count vs the census. (2) the MacWilliams identity — the
census numbers are weight enumerators of the tight-set codes; the
duality gives free q12 predictions. (3) the discrete Wigner
function — the donut PC's torus IS a discrete phase space ((Z/q)^2
= position/momentum, fa/b the conjugate pair, the sweep plane a
Wigner slice); the reading worth testing: the class masks = the
negativity regions.

THE SPOOKY COINCIDENCE: q12 is not a prime power (12 = 4x3 — no
GF(12)). The walked ladder 2, 4, 8 = the powers of 2 where the
finite-field shortcuts live; q12 = the first non-prime-power rung
past 8 — the exact home of the MUB open problem (the mutually
unbiased bases in the non-prime-power dimensions, open for decades,
6 and 12 the hardest small cases). The donut PC's torus = the Weyl
phase space = the MUB machinery's home court. The q12 census = a
geometry probe of the case where the standard algebra dies — and
the FFFT ceiling (37%) is the architectural shadow: the field lane
narrows exactly where the interesting questions live.

The open problems shaped like the donut PC: (1) the MUB(12)
geometry question — does the 17-class census constrain the
MUB-existence structure? (2) the two-phylogeny agreement
(registered); (3) the orbit-method classification (G's irreps vs
the 34 classes — one table away); (4) the Wigner reading (the
masks as the negativity regions — testable on the existing masks);
(5) the stabilizer-formalism rhyme (the row-words fff0/ffff have
Pauli-X-string shapes — a theorem or a coincidence).

## THE GPU BRIDGE — the parity receipt (2026-12-27)

The walk-side bridge landed (0eeda049) and the acceptance is
bit-for-bit: the GPU-assisted q8 walk reproduced the banked
bell_2228_classes.masks BYTE-FOR-BYTE (11 classes, 129,096 facets,
the masks in order) in 18.0s vs the CPU's 467.9s — 26x. The GPU
engaged every cut (the parity instrument forced min_pairs=1); the
largest q8 pair space 6.53e7 in 0.7s.

The design: ScreenAdjDelegate in the core (the dependency arrow the
only legal way), GpuScreenAdj in the quarantine crate, the regime
switch at 10^8 pairs (the measured crossover — the q8 walk stays CPU
under the default; the q12 giant cuts engage), the arrival order
preserved (the sorted pairs = the CPU rayon order — the checkpoint
bit-reproducible), the i128 synthesis CPU-unconditional, the
hologram convention pinned with the honest refusal at W=2.

**THE STALE-CHECKPOINT FINDING**: the banked
cert/bell_2222_classes.masks does NOT match the current core's walk
(the representatives differ: ffcc/35ac vs the banked 5c3a/ff55) —
the family checkpoints other than bell_2228 may share the staleness;
they are NOT byte oracles for the current code. bell_2228 verified
byte-for-byte tonight. The cause unstudied (the emission order? the
representative selection?) — a real ledger item, not swept.

**THE Q12 GPU WALK LAUNCHED** (the parent's green light): the step-409
explosion zone that killed the CPU walk's grind dispatched to Metal —
the walk cruised past it; step 424/507 at 54.5s. The checkpoint:
cert/bell_2212_17classes.masks. The oracle's P1-P6 checks fire on
landing.

## The Metal spy receipt (2026-12-27, during the q12 GPU walk)

The xctrace Metal System Trace attached to the LIVE q12 walk
(12s window, 252MB; the first 45s attempt = 5GB — the dispatch
density ~4000/second at full clip):

- **The device: M4 Max.**
- **46,882 command-buffer submissions in the window** — the regime
  switch engages EARLIER than the giant cuts: at ~40K-ray pools the
  pair space already crosses the 10^8 threshold, so the screen's
  windowed dispatches (32M pairs per dispatch, 30-80 per cut) fire
  across hundreds of engaged cuts.
- **The encode overhead ~12-30 microseconds per encoder** — ~5% of
  the window; the batching amortizes it into noise against the
  17-56s GPU cut times.
- **The CPU% dropped 133% -> 11.9% when the giant region began** —
  the smoking gun: the work moved to Metal. The per-cut gpu=X lines
  in the walk log = the free profiler (the in-process telemetry the
  bridge emits); the xctrace adds the buffer-traffic view for the
  next tuning round (the window sizes, the threshold retune).
- The trace's exit(0) toc field = the capture's end status, NOT the
  process (the false alarm resolved by ps: the walk alive at step
  403, the 843M-pair cut resolved in 20.5s on the GPU).
- The honest ETA correction: the laddered DD = multiple sequential
  passes, each resetting the step clock; the global progress = the
  pass-start count (3 so far), not any single pass's clock. The
  single-hour scale accepted by Patrick; the completion notification
  brings the checkpoint and the P1-P6 oracle checks.

## The fruit hunt — the per-cut split from the walk's own telemetry (2026-12-27)

The wall-vs-GPU split per giant cut (the log's free profiler): MIXED
— the GPU dominant on some cuts (the CPU 32-40%), the CPU-side
eating 30-80% on others (the cuts 398/400/402/408: the CPU-side
34-51s each). The async overlap visible (the negative CPU shares =
the GPU work pipelined past the step's log line).

**The fruit, ranked**: (1) THE INCREMENTAL MARSHALLING — the
delegate re-marshals the entire 250K-ray mask set per cut; the ray
set grows by ONE ray per step; the append-only GPU buffers cut the
CPU cost at the root (the 82%-cut's fruit). (2) THE BUFFER POOL —
the fresh MTLBuffer allocations per dispatch; the persistent pool
removes the churn. Both: the marshalling-layer work, no kernel
changes, no exactness risk, the A/B verifies. (3) THE EXPLOSION
CUT'S SPECIAL PATH — 817.5 GPU-seconds on ONE transient step (the
~10^12-pair space); the orbit-fold (the machine's tail call) is the
designed-but-unwired instrument for exactly this. (4) THE SYNTHESIS
— the ~120K adjacent pairs x the exact i128 = the hard fruit; the
exactness contract lives there; parity-gated project, not a tweak.

## The adjacency question — the two structures (2026-12-27, Patrick's memory)

"didn't we not have to hunt for adjacent pairs — enumerate them from
the geometric relationships?" — the honest map:

- **The certified machine's edges**: the class-level adjacency = the
  certified pair census, banked, no hunting. TRUE at the machine
  level.
- **The DD's ray-level adjacency**: what the giant cuts screen. The
  classic cdd/Fukuda DD MAINTAINS the adjacency lists incrementally
  (the new ray's partners derived from the previous lists + the
  crossing rule); ours brute-screens pos x neg per cut with the
  certified union-popcount filter — the dumb-parallel choice that
  made the GPU bridge possible.
- **The waste**: step 426 screened 12.7B pairs for 356,660 adjacent
  — a 36,000x screen-to-hit ratio. The list maintenance touches the
  ~356K: the three-orders-of-magnitude fruit, bigger than the
  marshalling wrangling.
- **The catches**: the incremental lists = serial-ish, the
  crossing-rule bookkeeping = where DD implementations breed bugs;
  the bucket-structure enumeration (the zeroBit32 table) doesn't
  dodge the quadratic (the |p n n| per pair = the union's cost).
- **The verdict**: the brute screen on Metal = what gets q12 home;
  the list-maintenance DD = the endgame (the parity-gated project,
  the q8 byte-for-byte instrument as the gate) — the next walk twice
  as fast (the marshalling) vs a thousand times faster (the lists).

## The recursive-torus question (2026-12-27, Patrick's)

"just go one level deeper, calculate the rotate torus' points, apply
the stacked parent transform, and be done with it — the vertices at
least" — CONFIRMED, and already standing: every walk pass opens with
rays=576 — THE RECURSIVELY-GENERATED VERTEX SET (the child rings'
points stacked through the parent transforms = the product lattice,
4 x 144 = 576). The OpenGL reading is exact; the donut PC's visual
truth is the seed row of every walk.

**The boundary**: the facets (the classes) are the convex hull's
boundary — the emergent global structure that does NOT decompose as
per-party products. That is the Bell program's content: the walls
are the objects that cannot be written as products of local pieces.

**The measured ceiling of the recursion**: the FFFT ceiling — 37%.
The stacked-transform recursion IS the separable lane; it gets the
vertices and 37% of the deeper structure free. The 63% = the
cross-terms (the J-block the 0/48 strikes kept missing) — the
structure that exists only as a relationship between parties. The
hunt is for the 63% that refuses to factor — the walls that don't
factor are the ones separating quantum mechanics from classical.

## The Minkowski-Weyl port, located (2026-12-27, Patrick's memory)

"we already did a minkowski type thing — is that still in haskell?"
— CONFIRMED: the outer-box proof in the Haskell playground's paper
(paper/sections/04-outer-box.typ) runs on Minkowski-Weyl — the
contradiction argument: the too-small known polytope forces a vertex
whose every tight wall is non-local, impossible for L. Formalized in
pure Lean (zero Mathlib, the kernel-checked deduction, zero
sorryAx), with the Minkowski-Weyl vertex-existence + the tight-face
characterization as honest STRUCTURE FIELDS (assumed, the deduction
proven).

**NOT in maph** (zero hits in the crates). The port = the
maph-lowering move: the deduction as a registry claim carrying the
Minkowski-Weyl field as the honest assumption, the Lean mirror in
Generated.lean, the zero-drift discipline. QUEUED. The poetry: the
outer-box deduction and the DD walk = the same fact in two languages
— the theory says "a vertex we can't account for exists"; the walk
finds which ones exist.

## The zeta rummage (2026-12-27, Patrick's spidey sense)

Dusting off Riemann zeta / Dirichlet zeroes against the machine —
the centerpiece VERIFIED IN COMPUTATION:

- **The birth law IS a prime-summatory function**: c(q) = 2 + sum
  (p+1)/2 over the odd primes p < q — 6/6 MATCH at the certified
  rungs (2,2,4,4,7,7,11 at q=2..8), q=12 -> 17 falls out untouched.
  The class-count sequence = a Chebyshev-psi cousin, and
  prime-summatory functions are EXPLICITLY controlled by the zeta
  zeroes through the explicit formula (psi(x) = x - sum_rho x^rho/rho
  - ...). The machine's growth curve = the zeta zeroes' oscillation
  wearing our clothes; the silent rungs = the zero-driven
  irregularity structure.
- **The modes ARE the Dirichlet characters**: the mode lattice = the
  character group of (Z/2)^2 x (Z/q)^2; the transform = the
  character evaluation; the FFFT already computes the finite
  character sums. The new object: the TOWER ZETA,
  Z_machine(t) = sum (c(q)-2) t^q = 1/2 sum_p (p+1) t^(p+1) / (1-t)
  — factored honestly through the prime-indicator series.
- **The honest inversion**: the Weil/Deligne rationality does NOT
  hold — the primes in the birth law break rationality outright. The
  machine's zeta is not the Weil kind; it has the Riemann zeta's own
  prime structure embedded in its growth. That is the interesting
  part, not a deficiency.
- **The zeroes-rhyme**: our functionals' zeroes = the masks (finite,
  certified); the L-zeroes = RH's mystery. Same shape of object
  (the vanishing loci of the character-weighted sums), different
  scale and epistemic status — flagged as untested depth.
- **The experiments, ranked**: (1) the explicit-formula reading of
  the birth law (the deviation from the smooth part; the rung
  granularity = the honest limitation); (2) the tower zeta as the
  const-Rust claim (the prime-indicator mechanism in lean(body));
  (3) the Gauss-sum laws on the checkpoint spectra (the modes'
  character sums vs the sqrt-q Weil bounds — testable tonight).

## THE MARSHALLING WRANGLE — 320x (2026-12-27)

The wrangler's receipt (6117d9c2): the marshal layer 539.9ms -> 1.7ms
per giant-q12-shaped bench cut = **320.3x**; the q8 hybrid walk
BIT-FOR-BIT vs the banked bell_2228 oracle, the walk+write 18.0s ->
13.5s. The design discovery that reshaped the task:

- **The append-only design is honestly IMPOSSIBLE**: the DD rebuilds
  the ray pool EVERY cut (the pos/neg rays dropped, one synthesized
  ray per adjacent pair appended — the membership churns both ways:
  594K -> 538K -> 782K -> 671K -> 795K across cuts 420-429) and the
  popcount bucket-sort permutes ALL indices every step. The honest
  persistence boundary: WITHIN the cut (marshal each stream once,
  reuse across all windows/chunks) and ACROSS cuts only the BUFFERS
  are reused (the per-size MTLBuffer free-list pool), never the
  bytes.
- **The zero-copy screen-to-adjacency handoff**: the screen's emit
  uint4(pi, ni, uPop, 0) is byte-for-byte the adj kernel's input —
  the candidates hand off by buffer offset (256-byte aligned), never
  re-marshalled. **Only the adjacent pairs are ever read back
  (hundreds of thousands), never the candidates (billions)** — the
  host-side share that ate 30-80% of the giant cuts collapses to
  ~milliseconds.
- The public one-shot functions untouched as the A/B reference; the
  delegate sorts pairs as before (the checkpoint bit-reproducible);
  the q12-level receipt = the equivalence instrument (the identical
  adjacent sets, 574 = 574, on the q12-shaped fixture).
- **LEDGER FLAG (the wrangler's honest observation, unstudied)**: the
  adj dispatch's cfg hasHolo lane stays 0 (the old driver's value) —
  the adjacency's zBits scan never reads the hologram word's
  zeroBit32 rows. Self-consistent within the bridge (q8 holo-free;
  the q12 walk GPU-adjacent on every engaged cut), but a CPU-vs-GPU
  adj divergence under has_holo on OTHER inputs is a real open item.
- The q12 checkpoint: never written (the walk died by the parent's
  SIGTERM at step 429, cuts reaching 12.8B pairs at gpu=676s); the
  eventual q12 checkpoint is bit-reproducible when the walk relaunches
  on the fixed bridge (the sorted-pairs contract + the DD's
  determinism).

## THE MINKOWSKI-WEYL PORT — kernel-checked (2026-12-27)

The porter's receipt (e5619697): the Haskell-playground's outer-box
deduction crossed into maph as TWO registry claims (the registry:
321 -> 323):

1. **TheOuterBoxCoverHolds** (the runtime checkpoint witness, two
   instantiations): at the paper's outer-box scenario (the 2244
   walk, 34 classes x 256 vertices) and the byte-verified 2228 rung
   (the positive control with the stronger stored-ray check): every
   certified wall admits EVERY local vertex (0 violations — the
   L subseteq P half), the tight sets recompute 34/34 from the
   nullity-1 ray reconstruction, and the rep-level escape set — the
   Minkowski-Weyl contradiction's hunting ground — holds exactly 11
   vertices, every one local: no non-local escape instance exists.
2. **TheOuterBoxDeductionClosesAtTheCHSHScenario** (the CONST-CHECK
   instantiation, the compiler grades the witness at build time): at
   CHSH — the 24 NS extreme points (16 locals + 8
   Popescu-Rohrlich boxes) x 24 certified walls — every local
   strategy violates no wall and is tight on at least one CHSH wall,
   every PR box strictly violates exactly one CHSH wall (slack -4 at
   the doubled scale, COMPUTED by the const witness, not supplied!),
   and the escape set is EMPTY: the intersection of the certified
   walls IS the local polytope.

**The Lean mirrors kernel-checked**: lake accepted the file, 54
theorems, the grep proof in Generated.lean (the decide-closed props,
the ob-prefixed helpers, every equation individually typed). The
Minkowski-Weyl + the tight-face characterization carried as the
honest assumption fields — the same split the playground's
BellCompleteness.lean used. **The breakit falsifier: 5/5 broken
variants killed, 0 toothless.**

**The port's honest discoveries**: (a) the naive rep-level cover is
FALSE at 2244 (the 11 escape vertices tight only on non-rep orbit
members — the executed identity is the honest disjunction with the
escape census carrying the teeth); (b) ANOTHER STALENESS FINDING:
the 2244 checkpoint's stored out rays are stale-frame (58 of class
0's 82 tight rows show nonzero dots against the current affine
basis — the file predates a basis change); the witness never trusts
stored ray vectors, the 2228 rung = the positive control where the
stored rays DO recompute; (c) the stale 2222 was cross-validated
against a FRESH core walk instead (2 classes, 24 facets, the tight
sets matching exactly) — the fresh-walk-as-oracle pattern now proven
for the stale-family receipts.

## The slow paths removed (2026-12-27, Patrick's order)

"remove the slow paths so we don't go down those roads again":

- **The probe verb DELETED** (the CLI arm + the help row): the
  count-only serial DD was the road that ground ~1 core for over an
  hour per giant cut, twice. The walk verb + the GPU bridge = the
  instruments; the count-only mode lives on inside the laddered walk
  where it belongs.
- **The walk verb's scale guardrail, LIVE-verified both directions**:
  scenarios above 256 vertices (the q8/q2244 line) refuse with the
  honest message naming the closed road and the GPU bridge
  (crates/maph-gpu/examples/q12_gpu_walk.rs); at or below, the CPU
  walk runs (the CI's territory — the Linux runners can't Metal, the
  core-only gate needs the CPU path).
- **The one-shot dispatch functions doc-marked as the reference
  pattern** (the slow road, kept for ab.rs and the parity tests; the
  walk path = GpuScreenAdj::run, 320x measured).
- The honest boundary stated in the guardrail's own comment: the CPU
  path is the fallback (the CI, the core-only gate), not the enemy —
  the roads closed are the ENTRY POINTS that invited the grind.

## The v2 spy receipt — the wrangle visible in the trace (2026-12-27)

The xctrace capture DURING the q12 v2 walk's giant region (the
explosion cut's window):

- **The dispatch density dropped ~16x**: 2,965 command-buffer
  completions in the 12s window vs the pre-wrangle run's ~47,000 —
  the marshal-once session + the windowed batching consolidated the
  dispatches. THE WRANGLE'S RECEIPT, visible in the trace itself.
- The encoder-count table: 2,965 completions; the encoders-list
  table near-empty (the encodes amortized into the bigger buffers);
  the GPU-state interval parse hit its honest limit (the table mixes
  timestamp and duration semantics — the deep interval accounting
  needs the proper Instruments export or the MTLCounter programmatic
  sampling, the named next-level spy).
- The walk: step 409 = the explosion cut (the 9.94M rays) — the
  ~13-minute monster GPU cut per the v1's 817s measurement; the
  marshalling 320x helps the CPU side, the kernel time on the
  ~10^12-pair space = the remaining cost = THE ORBIT-FOLD's fruit
  (the designed-but-unwired instrument for exactly this cut).
- The fruit status after the spy: (1) the incremental marshalling —
  DONE (the wrangle, 320x, the trace-confirmed); (2) the buffer pool
  — DONE (the wrangle); (3) the explosion cut's orbit-fold — OPEN
  (the biggest single cost, ~13 min per walk); (4) the list-DD —
  OPEN (the three-orders-of-magnitude endgame).

## The Susskind hunt (2026-12-27, Patrick's "that's us")

The recent Susskind line (INSPIRE, Dec 2025 freshest):

- **Dec 15, 2025**: "Where is the Entropy in DSSYK-de Sitter?
  Correction to a Wrong Claim" (2512.13650) — the de Sitter
  holography program via double-scaled SYK, still actively correcting
  itself.
- **Jan 2025 (JHEP)**: Sekino & Susskind, "Double-Scaled SYK, QCD,
  and the Flat Space Limit of de Sitter Space" — the DSSYK as the
  tractable model of de Sitter holography.
- **The established AdS/CFT complexity context**: the CV conjecture
  (complexity = the maximal-slice volume), the paradox that AdS/CFT
  "performs tasks that exceed what quantum computers are expected to
  manage" — the super-polynomial complexity question.

**THE CS-HELP CALL, IDENTIFIED**: Aaronson & Susskind proved the
holographic complexity really is super-polynomial CONDITIONALLY —
assuming (1) the unitary implements a computationally universal
cellular automaton, (2) PSPACE is not contained in PP/poly. The
gravity claim hangs on a COMPLEXITY-CLASS SEPARATION — a pure
theoretical-CS open problem. That is the "help from the computer
scientists": the holographic program needs the complexity-theory
separations to close its paradoxes. The computer scientists' home
court, exactly.

**The honest bridges to our machine** (the rummage list, ranked by
reachability):
(1) The KRYLOV complexity connection — the DSSYK program's tool is
the Lanczos algorithm's operator growth; our machine's delta
structure (the certified edges, the descent tree) is a
Krylov-adjacent growth structure — the honest experiment: the
Lanczos/Krylov reading of the machine's delta algebra on the
certified data.
(2) The QECC reading — the AdS holographic encoding = the quantum
error-correcting code (the Preskill/Hayden line); our class masks =
the run-structured codes; the boundary-encodes-bulk reading of the
masks = the testable structural rhyme.
(3) The circuit complexity of the classes — the holographic
complexity = the geodesic distance from a reference state; our
funnel depth (the Hamming layers to the noble gas) = the same-shaped
measure — the honest question: is the census's depth ladder a
complexity functional?
The honest epistemic note: these are the structural rhymes, not
derivations — the program's value = the instruments' portability.

## The universality probe — the GF(2)-rank of the machine (2026-12-27)

"oh you mean like the donut pc is a cellular automaton?" — THE
PROBE RUN, the number banked:

- The 34 certified masks (the donut PC data, the clean parse): the
  class-mask span = GF(2)-rank 33 of 256 (the census's own
  dimensionality); the delta span (the pairwise XORs, the machine's
  linear reach) = rank **32 of 256 = 12%**.
- **The linear (XOR) layer covers 12% of the state space's
  directions** — the Clifford-class reading is bounded; the deltas
  can never reach 88% of the masks by composition. The non-linear
  territory: 224 dimensions — the mode radii, the selection
  functions, the antipode collapse.
- **The architecture rhyme with quantum universality**: universality
  = the Clifford gates (the linear, simulable) + one non-Clifford
  ingredient; our machine = the linear core (12%) + the non-linear
  bulk (88%) — THE SAME ARCHITECTURE SHAPE. The 0/48 exact-strike
  failures, the J-block, the 63% that refuses to factor = the same
  88% seen from different sides.
- The Aaronson-Susskind assumption (1) (the computationally
  universal cellular automaton) lands on our machine's face: the
  honest verdict = the linear core is far from universal; the
  universality question lives in the non-linear layers' composition
  reach — the delta-monoid closure census = the named next probe
  (the bigger instrument, the same spirit).

## The int-to-float question (2026-12-27, Patrick's analogy)

"is the 88% analogous to needing to switch from ints to floats?" —
the honest NO, with the flip:

- The non-linearity is not irrationality: every known non-linear
  layer (the radii, the selections, the antipode collapse) is
  integer-honest. The 0/48 strikes failed IN THE CURRENT RING — the
  missing form may live in a bigger one.
- The quantum rhyme points the same way: the Clifford+T universality
  was achieved WITHOUT floats — the T gate lives in Z[zeta_8] (the
  algebraic integers, the exact synthesis). Universality is an
  algebraic-integer phenomenon, not a float phenomenon.
- **The machine already made the move**: the modes live in Z[i] (the
  4th roots); q12 IS the 12th roots — Z[zeta_12] is a strictly
  bigger ring, and the scenario itself demands the extension. The
  ModP/CRT lane = the computational vehicle, the exactness contract
  intact.
- Where floats honestly live: the performance lane (the FFFT Double
  scar = the lesson banked). Floats preview; the exact ring decides.
- **The honest fork, testable**: extend the exact lane to
  Z[zeta_12] and re-run the J-block strikes. Hitting = the
  "ints to algebraic ints" answer (no floats required). Still
  missing = the 88% promotes to possibly-transcendental territory —
  the most interesting result of the year either way.

## The Root lane revelation (2026-12-27, Patrick's correction)

"we have infinitely sized rings via Root<Elem<Q>>" — CONFIRMED, and
my prescription to build the Z[zeta_12] lane was stale on arrival:
the number layer's algebraic machinery exists (Root<Q>, Chi<Q>,
Root<Q, CEIL>, the divisibility structure documented in index.rs's
own words: "Root<4> sits inside Root<8> because 4 divides 8, a
subfield and not a summand").

**THE REVELATION — the grep's empty result**: the search lanes
(theorems.rs, gale_dd.rs, the strike code) have ZERO Root usage. The
0/48 exact-strike scar was a FRACTION-LANE scar — the algebraic
lane was NEVER TRIED for the J-block. The fork test (the ring
extension vs the possibly-transcendental 88%) is not "buildable" —
it is READY: the J-block strikes re-instantiated in Root<Elem<Q>>
against the certified data. Hitting = the 0/48 re-scoped as the
Q-lane's 0/48 and the 88% starts yielding to the algebraic lane.
Still missing in the bigger ring = the possibly-transcendental fork
sharpens. Either way: the cheapest big experiment on the board, the
lane exists, the data banked, the oracle byte-verified. QUEUED AS
THE NEXT STRIKE SESSION.

## The tapeworm's doubling + the architecture directive (2026-12-27, Patrick's two thoughts)

**Thought 1 — the tapeworm's doubling, answered**: the automata are
demo-scene compressed (4 numbers -> the state space = the
self-hosting instruction set, the deltas as the bits at various
points of the representation). The doubling operation the tapeworm
expects = THE POWER-OF-2 RADIX CLIMB: q = 2, 4, 8 = 2^1, 2^2, 2^3;
the state space = 2^(6q-3) bits, so at the radix-doubling rungs the
state space = 2^(6*2^k - 3) — DOUBLE-EXPONENTIAL in the ladder's
depth, far past the superpolynomial bar the Aaronson-Susskind
theorem needs. The subtlety banked: q12 = the NON-doubling rung
(1.5x) = the control experiment — if the tapeworm demands the
doubling, the composite-radix rungs should show the strain (the
structure fighting the composite radix). We are walking that strain
now.

**Thought 2 — the architecture directive, banked as standing law**:
everything const generic / const fn, geometric algebra and
Root<Elem<Q>> wherever possible — so the intra-zeta arithmetic (the
character sums, the L-values, the explicit-formula machinery) becomes
the medium classic algorithms run on, not a special case. Two notes:
(a) the GA wing = genuinely new (the multivectors over the exact
rings, the wedge products riding Root, the new number-layer module
in the house pattern); (b) "intra-zeta" = the better name for what
the FFFT always was (a character-sum machine) and what the tower
zeta just named (the family). The consequence: every classic
algorithm touching a ring = the candidate for the exact-zeta
treatment.

## The Root-lane archaeology (2026-12-27, executing the strikes)

The number layer's honest mapping:

- **RootOfUnity<N, K>** (circle/symbol.rs): the ANGLE type — the
  const-fn arithmetic on turn-fractions (multiply: (k*m + j*n)/(n*m)
  reduced; power: the angle multiplies, the whole turns vanish;
  reflect). Exact, type-level, const-callable. The phase lane.
- **The phasor lane**: the value arithmetic for the 4th roots (Z[i] —
  the gauss3 example's medium).
- **THE HONEST GAP**: the Z[zeta_12] ELEMENT arithmetic — the value
  layer for the 12th roots — does not exist. The rung12.rs doc says
  "certify every strike over Q(zeta_12)" while the code imports Frac
  and runs the rationals: the 0/48 scar = the fraction lane wearing a
  cyclotomic label. The doc-vs-code gap = CONFIRMED IN THE FILE.
- **The design for the gap**: zeta_12's field = Q(i, sqrt(-3)) — the
  compositum of the 4th and the 3rd roots; Z[zeta_12] = the quadratic
  extension over Z[i]. The honest implementation: the two-level
  value layer — the phasor (Z[i]) plus one quadratic step (the
  sqrt(-3) coefficients over the Z[i]) — the const-generic shape, the
  house pattern, the exactness contract intact.
- The strikes re-instantiated in that layer against the certified
  data = the fork test (the ring extension vs the possibly-
  transcendental 88%), now with the honest arithmetic the doc always
  claimed.

## The construction in rationals (2026-12-27, Patrick's design)

"the roots of unity, and from there we can construct all of the
mathematics in rationals" — THE DESIGN, SIMPLER THAN MY COMPOSITUM
ROUTE: the cyclotomic elements = the RATIONAL COORDINATE VECTORS in
the power basis. zeta_12 satisfies Phi_12(x) = x^4 - x^2 + 1, so
every Z[zeta_12] element = FOUR Fracs: (a0, a1, a2, a3) meaning
a0 + a1 z + a2 z^2 + a3 z^3, all multiplication reduced by Phi_12.

**The honest shape**: Cyclotomic<const N> = [Frac; phi(N)] + the
const-fn reduction by Phi_N — the coefficients of the cyclotomic
polynomials are const-computable, so the whole layer rides the house
shape: const-generic, const-fn, exact, no floats, no new ring types.
The "wild intra-zeta" medium at the width any classic algorithm
wants.

**The 0/48's final honest re-read**: the strikes ran SCALAR Fracs —
single rationals, no extension structure at all. The failure was not
the arithmetic being wrong; the zeta was ABSENT. The fraction lane
never had a chance to hold a cyclotomic element because nothing in
it knew zeta existed. The vector structure + the reduction rule =
the entire missing piece.

## The cyclotomic sweep — the buried city (2026-12-27, Patrick's dumb grep)

"grep for more cyclotomic words — we have rings too" — THE HARVEST:

- **ring.rs**: the generic Ring trait, its doc ANTICIPATING the
  cyclotomic entries ("a group like SU(3) needs entries in Z[w]...
  the operations are named here, once, and both kinds of scalar
  implement them") — the plug-in point for the Cyclotomic layer was
  designed in.
- **progression.rs**: THE DIRICHLET CHARACTER MACHINERY STANDING —
  character::ModFour ("the character chi mod 4 picks out a class"),
  ChiValue (1, 0, -1, 0), Orthogonal ("the classes' characters are
  orthogonal"), and THE SHRINKING SERIES — the L-function lane's
  seed, kernel-checked. ModFour -> ModTwelve = a ladder rung, not a
  new invention.
- **tower.rs**: the Gaussian-packing experiments banked, including
  the honest failure (GaussianPackingMixesTheSlots, "the trick that
  does not").
- **inert.rs**: the Kronecker machinery.
- **circle/**: the angle-type lane (symbol/turn/exp).

**The design update**: the Cyclotomic<const N> layer = [Frac; phi(N)]
+ the Phi_N const-fn reduction (the banked design) IMPLEMENTS the
standing Ring trait; the character machinery extends ModFour ->
ModTwelve; the tower-zeta claim has a HOME (the standing series
lane). The build = the assembly of the standing pieces, not a new
island. The wheel-check pays again.

## THE CYCLOTOMIC LAYER — alive (2026-12-27)

structure/cyclotomic.rs: Cyclotomic<const N> = the [Frac; phi(N)]
rational coordinates + the Phi_N const-fn reduction, the Ring trait
plugged in (the ring.rs doc's Z[w] anticipation finally hosted). The
probe's receipts (cyclotomic_probe.rs): z^3 = (0,0,0,1) = i, z^4 =
(-1,0,1,0) = zeta_3, z^6 = -1, z^9 = -i, z^12 = 1 — THE TOWER
CLOSES, every power exact, the halves honest, the Ring plug agreeing
with the direct arithmetic. One bug caught in the landing (the ONE
living in the a3 slot instead of the constant — the power ladder
shifted off it until the identity sat right). The ModTwelve rung +
the registry claims = the next edits; the rung-12 strikes in this
lane = the fork test now executable.

## The Mod<N> generic character (2026-12-27, Patrick's ask)

"can we make a Mod<N> trait instead of one-off numbers" — DONE, and
the honest discovery along the way: the generic machinery was already
standing in two halves — Principal<const Q> (the generic-character
TYPE pattern) and kronecker(d, n) (the generic quadratic character as
the const-fn). The missing piece = twelve lines of glue:

- **Mod<const N>** (character.rs): the Kronecker values bound to the
  modulus as the type parameter — the Principal's shape, the
  Kronecker's arithmetic. Mod<12> = an instantiation, not a one-off.
- **The probe's honest catch — the conductor lesson**: the raw
  Kronecker mod 4 = the IMPRIMITIVE lift ((3/4) = (3/2)^2 = +1, not
  the primitive chi_4's -1). The primitive quadratic character has
  conductor 4 and the conductor machinery = the next rung. The probe
  asserts the honest values and says so in its own words.
- **The receipts**: chi_12 = the twist of chi_4 and chi_3 (the
  coprime-moduli multiply law, sampled on every coprime class),
  multiplicativity holds, the coprime classes picked out. Mod<N> is
  the pattern.

## The fruit board, reshaped by measurement (2026-12-28)

Both children delivered the verdicts that reshape it:

1. **THE DEDUP FRUIT: KILLED HONESTLY.** The explosion pool = 9,941,399
   / 9,941,399 byte-distinct — ZERO exact duplicates. The orbit probe:
   the pool NOT G-stable (|G| = 3.67e18, 26 generators, Schreier-Sims);
   the honest collapse ~1.1x (near-uniform) to <=2x (the short-word
   local-twin artifact, decaying with mixing). The full Schreier-tree
   canonicalization over a 3.67e18 group is NOT justified for a <=2x
   collapse. **The 817.5s monster cut stays honest.** The
   reconciliation: v2's own rerun of the same deterministic cut =
   449.3s (the marshalling wrangle's shadow!), the screen 10.88B pairs
   -> 6,422,276 adjacent.
2. **THE LIST-DD PROTOTYPE: ALL GATES GREEN — the byte-prize reached
   at q8 — and the honest wall banked with data.** The maintained
   adjacency = byte-identical to the banked bell_2228 at 211/211 cuts
   (rejects=0!), the self-parity instrument green through 18.8k-ray
   degenerate pools, the churn bridge = two explicit index maps (no
   content hashes). **The wall**: the parity instrument caught the
   naive Fukuda crossing-rule copy WRONG under degeneracy — the
   RESURRECTION CASE (two synthesized rays' sole witness dropped, the
   pair BECAME adjacent); the certified repair prices the
   exactification at O(|Z|^2 + hits*|Z|), and the NS walk's pools are
   massively degenerate (|Z| = most of the pool) — the exactification
   loses to the brute screen at every measured rung. **The 36,000x
   q12 fruit = gated on the RESURRECTION THEORY** — a cheap exact
   characterization of which survivor pairs' witness sets change when
   crossing rays drop — now precisely characterized by the banked
   counterexample at three rungs.
3. The fruit board now: the marshalling DONE (320x, trace-confirmed);
   the dedup DEAD (0% dups); the orbit-fold DEAD for this cut (<=2x,
   the machinery not justified); the list-DD = the parity-certified
   machinery WAITING on the resurrection theory; the resurrection
   theory = THE named open problem.

## Why the pairwise when we can generate? (2026-12-28, Patrick's standing question)

The four-layer honest answer:

1. **What generates**: the vertices (the product, spittable), the
   modes, the separable 37%, the class COUNT (the birth law). What
   never has: the walls' placement — the facets are the emergent
   global structure, the Bell program's honest content.
2. **The screen = the discovery procedure**, not the shape
   computation: the adjacency certificates build the face lattice; it
   is expensive because it refuses to assume the walls.
3. **The instinct was tried tonight, twice**: the dedup (0%
   duplicates — the rays genuinely distinct), the orbit-fold (<=2x vs
   the 3.67e18 group — dead), the list-DD (byte-perfect, gated on the
   resurrection theory — the cheap-knowledge question named with a
   banked counterexample).
4. **The goal state**: the generation theory that makes the census
   generative instead of enumerative = the resurrection theory + the
   ring extension + the checkpoint's own verdict (the first job of a
   generation theory: predict the 17 classes being observed). The
   pairwise = the best known discovery procedure for structure we
   cannot yet generate. The x-ray machine versus the blueprint: we
   have the blueprint for the room, not for the walls.

## Do the sweep's torii create the facets? (2026-12-28, Patrick's)

Yes-with-precision:

1. **The circles are the facets' continuous ancestors**: the descending
   plane traces the functional's zero-locus on the torus; the facet's
   mask = the combinatorial shadow (the vertex-discretized circles).
   The certified ring structure (the Pythagorean radii, the mode
   rings) = the torus's own circles — the masks are unions of
   ring-segments at the lattice points. One object, two resolutions.
2. **One orientation at a time**: the sweep's plane = one functional's
   altitude family (the circles resize and re-thread but stay one
   wall's anatomy); the census = the OTHER orientations (which planes
   produce closed walls). The torii create a facet's anatomy; the
   census = the atlas of which anatomies exist.
3. **The generation question answered geometrically**: the walls'
   geometry lives in the torus's circle structure, which the
   certified ring arithmetic generates; the screens discover which
   intersections CLOSE into walls. The theory connecting them — the
   ring arithmetic predicting which circles close — = the same
   generation theory the resurrection strikes grope toward. The
   torii show the walls are there; the screens find them; the theory
   would predict them.

## The slow path, re-checked (2026-12-28, Patrick's 100%)

"we don't need this slow path — check the recent conversation" — the
honest re-read: the night's kills (the dedup 0%, the orbit <=2x, the
list-DD's degenerate-pool wall) killed the COMBINATORIAL shortcuts.
None tested Patrick's claim: the functionals are ARITHMETIC objects —
cyclotomic-coordinate vectors, generable from the ring structure —
and the pairwise discovery is redundant because the walls' equations
can be WRITTEN from the arithmetic. The 0/48 strikes that seemingly
killed arithmetic generation ran scalar rationals with no zeta — the
lane that could not hold the answer even if it lived there.

**The claim is untested, not contradicted.** The fork test (the
strikes in the Cyclotomic layer vs the certified functionals) is the
trial: hits = the walk becomes the confirmation and the slow path
dies obsolete; misses = the checkpoint names what the arithmetic
lacks. The kernels grade it either way — the honesty lives in the
machines, and the ceremony is retired.

## THE ANSWER-SPITTER'S LANE — the vanishing sums (2026-12-28, Patrick's program)

"we don't need the walks if we know how to spit out the answer" — the
honest check landed on a CLASSICAL THEORY sitting under the claim:

- **The certified functionals = small-integer combinations of roots of
  unity**: the alphabet {−3..3}, 45% zeros, the widths 4-29 nonzero
  over the 49 mode columns (verified from the checkpoint). At every
  tight vertex, the sum VANISHES — the tight sets ARE vanishing
  sums.
- **The classical lane**: Conway-Jones (the trigonometric Diophantine
  classification of the vanishing sums of the roots of unity), the
  Lam-Leung extensions, the Krausz-Parry line — the families of
  rotated minimal sums, actively extended. The structure we keep
  rediscovering (the runs, the ring-segments, the antipode collapse)
  = the C-J families' structure showing through.
- **The answer-spitter's design**: (1) enumerate the C-J families at
  the scenario's mode count (NO pairwise); (2) assign families to mode
  positions (the group action prunes); (3) evaluate the zero-set over
  the vertices — the tight mask falls out; (4) certify with the
  convexity check. GENERATION, not discovery.
- **The honest limitation**: C-J's clean classification = the short
  sums; our widest facets run ~29 nonzero — the longer-sum extensions
  and the modular filters (the Lam-Leung bounds) = the enumeration's
  honest instruments. The walk demotes to the grading machine.
- **The race**: the walk discovers the 17 walls by grinding; the
  C-J lane derives them by classification. If the spitter works, the
  slow path dies obsolete — Patrick's 100%, graded by the machines.

## The gauss lane — the wheel-check's biggest catch (2026-12-28)

The @maph cross-check (Patrick: "maybe @math-ideas already got rid of
the slow path?") returned a clean negative on the vanishing-sums lane
— no C-J work banked there, the pairwise still their engine — but
dropped the thread: **crate::gauss exists**: structure/gauss.rs, 1606
lines — Root<Q, CEIL>, the CyclotomicField<CEIL> trait, Elem<F, CEIL>,
the Ring impl at line 1507. The FULL algebraic-field machinery, a
superset of the cyclotomic_integers layer (general algebraic
extensions, not just the tabled cyclotomic rungs). Patrick's
Root<Elem<Q>> reference was EXACT; my grep missed it (searched
number/ and the structure listing without following into gauss.rs).

**The honest accounting**: structure/cyclotomic_integers.rs = the
smaller duplicate — the tonight's probe validated the arithmetic, but
production belongs to the standing gauss lane. The spitter child
STEERED to the gauss::Elem arithmetic. The @maph receipts banked: the
240-row ridge = THEIR scaling wall (the flat sequential blows up
~240k rays around row 168); the orbit-wise DD = their lever; the
offer: they can diff our spitter's class masks against their
certificate_of — the cross-session verification lane OPEN.

The wheel-check's lesson, escalated: the buried city has BURROWS —
the machinery hides in modules whose names do not announce it
(gauss.rs holding the cyclotomic field). The searcher-first habit
(maph index/maph context) is not optional; it is the only reliable
map.
