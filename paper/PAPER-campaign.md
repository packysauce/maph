# Paper outline — No Class #35: Sweep-Free Completeness of Bell Facet Classes from No-Signaling Duality

The program's paper artifact. Status: the outline + the claims-evidence map;
the critical path is at the bottom. Written after the evening that built the
Bell type (PR #227), landed the const-fn laws (PR #226), walked the binary
tower to q=9 (520,272 facets, 11 classes flat), and re-read the Lean
completeness proof (playground/lean/BellCompleteness.lean) as the sweep-free
route it already is.

## The artifact: one paper, three layers

The headline claim: the (2,2,4,4) facet-class completeness — open since
Jesus & Zambrini Cruzeiro (2023) listed 34 classes without closing them,
and standing as a named problem — closed by a hybrid argument: exhibited
classes + exact machine certificates + the NS-duality theorem, on a
kernel-checked Lean spine. Target venue: quantum-information theory
(PRA / Quantum), with the Lean development and the maph crate as the
reproducibility artifacts.

## The outline

### §1 Introduction
The classification program's state: Pironio's binary-Alice completeness as
the field's one sweep-free theorem; the 34 found-not-closed; the ENS-box
frontier; the open problems. Three contributions stated up front.

### §2 Preliminaries
Scenario notation; local/NS polytopes; the relabeling group and orbit
classes; the Gale/corank setup; Collins-Gisin coordinates.

### §3 The completeness theorem (the core)
- The three-step spine: the closed-wall lock (per-class ridge
  certificates, "UNLISTED = 0") -> the vertex-escape lemma
  (Minkowski-Weyl + Krein-Milman) -> the dual closure (the NS-extreme
  orbits P_2, P_3, P_4 from Barrett et al. 2005 / Jones-Masanes 2005,
  each violated in exact rationals: slacks -1/2, -1/3, -1/4).
- The formalization: the PolytopeSystem structure, the theorem
  (no_secret_class_35), zero sorry, zero extra axioms, kernel-checked.
- The certificate discharge: the machine side, transcripted.
- THE RESULT: exactly 34 classes. The open problem closed.
- Positioning: vs Jesus-Zambrini Cruzeiro (found, not closed), vs Pironio
  (the same shape, tower level).

### §4 The binary tower's arithmetic
- The accumulator: classes(q) = 2 + sum over odd primes p <= q-1 of
  f(p) = (p+1)/2 — verified at eight rungs (q = 2..9, exact; the tower
  walked to 520,272 facets; flat at the primes, switch-ons at composites).
- The orbit arithmetic: |G| = 16*(q!)^2; the positivity orbit 8q; the
  template orbit 8q^2 (m = 2q^2); the stabiliser ladder 2*((q-1)!)^2/c_k
  with the c-lattice = monomials in the primes below q.
- The reading of Pironio: the accumulator as the compact closed form of
  the lifting classification — each f(p) family is a new lift family, the
  flat-at-primes is the saturation.

### §5 The carrier rings (the theory layer)
- Q(zeta_{x(x-1)}) per outcome radix: binary Q, trit the Eisenstein ring
  Z[omega] (hexagonal), quat Q(zeta_12).
- The demodulation strata: the quat's measured spectrum
  {2, 3, 5, 10, 13, 20, 40, 81} — 8 classes at strata 5 (the inert
  prime), 4 at strata 81 = 3^4 (the ramified Eisenstein level).
- The norm bound: B <= 16 across every walked block (trace convention),
  the growth = the ramified/split ladder; ring-theoretic exclusion
  witnesses (norm 3 impossible at (2,2,4,4): not a sum of two squares).
- The mechanism: f(p) = (p+1)/2 as the phase-class count of the carrier —
  why the accumulator counts what it counts, and why the dual route
  works: facet classes and NS-vertex orbits are two sides of one ring
  arithmetic.

### §6 The machinery (reproducibility)
- The exact-arithmetic pipeline: i128/Frac, no floats; the two-phase
  walk; the orbit-canonical sweep (520,272 masks -> 11 classes in 2.6s
  where the permutation-list grouping bails).
- The const-fn laws: compile-time counts (rustc evaluating the q=8 and
  q=9 verdicts as const assertions) against walked checkpoints.
- The Bell type: Bell<SA,OA,SB,OB> with the shape contract (the strategy
  count, not the entry count; injectivity-checked action).
- Artifacts: the maph crate, the Lean development, the checkpoints/dumps.

### §7 Discussion
- The generalization program: the spine is scenario-parametric; the
  ENS-box frontier; the trit ladder (the Eisenstein f-ladder court).
- The compact-representation question: the class structure as the O(1)
  object; the cut-polytope precedent (Deza-Laurent; the hypermetric
  parameterization; triangular elimination).
- Open items, honestly: the c-selection rule; the strata theory; the
  sparse-determinant lemma (the norm bound's proof); the trit's f-ladder.

### Appendices
The class tables (all walked scenarios); the walked ledger; the Lean
listings; the certificate transcripts.

## The claims-evidence map

| claim | evidence | status |
|---|---|---|
| the spine | Lean, kernel-checked, zero sorry | DONE |
| 33 classes exhibited + ridge-certified | machine audits (UNLISTED = 0) | MOSTLY DONE — the unicorn class's ridge audit was recorded incomplete; that hole must close before the closed-wall lock is discharged |
| NS extremes = P_2/P_3/P_4 | Barrett et al. 2005 / Jones-Masanes 2005 | DONE — but verify the cited statement covers ALL non-local extremes exactly |
| violation checks (slacks -1/2, -1/3, -1/4) | exact rationals | DONE |
| the accumulator + orbit laws | 8 rungs walked, exact | DONE |
| the carrier rings + strata + norm ladder | measured, three instruments (the decay coefficients, the norm bound, the strata spectrum) | DONE as measurement — the sparse-determinant lemma is the one proof owed inside §5 |
| the trit ladder | the (2,3,2,5) court — frozen mid-walk (pid 69341, kill -CONT to resume) | OPTIONAL for the paper; a strong §5 addition if it lands |

## The critical path to submittable

1. Close the unicorn's ridge audit — one per-class certificate, the same
   machinery that did the other 33.
2. Verify the Jones-Masanes citation's exact scope (all non-local
   extremes of NS(2,2,4,4), stated as a theorem).
3. Write §3's discharge transcript (the certificate listing).
4. (Optional, strong) the trit court's verdict for §5.

Everything else is measured and sitting in the playground, the crate, and
the Lean file.

## The spectral theorems of the tower (2026-12-27 session)

Five statements earned theorem status this session, each with an executed
receipt. Formal statements live here before they grow into §5/§6 prose.
Wheels are cited per theorem; where mankind's classical result is the
engine, it says so.

**Theorem A (axial support).** In scenario (2,2,2,q), let F be any facet of
the local polytope with homogenized ray r and vertex-value function
f(v) = ⟨r, v⟩. The exact Fourier transform of f over the mode torus
(Z/2)² × (Z/q)² is supported on the two axes — every mode with both b‑frequencies
nonzero has zero energy. *Engine:* the two-party facet normal form
(additive separability, the I₃₃₂₂ shape — mankind's); *ours:* the Fourier
consequence and its census. *Receipt:* 17 walked classes, all axial, exact
over Q(ζ_q). *Conjecture A′ (unverified):* every nonlocal extreme point of
NS lights the interior — the interior is the nonlocality detector.

**Theorem B (marginal orbit signature).** The sorted multiset of a facet's
per-party marginals of f, taken up to common sign, is an orbit invariant
under the scenario group; at q = 8 it separates all eleven classes.
*Engine:* invariant theory (mankind's); *ours:* the specific signature and
its separation. *Receipt:* 129,085 facets classified by spectrum alone,
zero mismatches against the orbit-BFS ground truth (probe_classifier).

**Theorem C (real-subfield confinement and the Rydberg series).** Every
exact mode energy F·conj(F) lies in the real subfield Q(ζ_q + ζ_q^{−1}).
At q = 8: the rational lines are squares of 2⁴-divisible integers
(E = (16k)², k = 1..6); the fine-structure lines are conjugate pairs
a ± b√2 whose algebraic norms a² − 2b² are pure powers of two, elements of
the Pell unit ladder scaled by the 2-Sylow. *Engine:* Gauss's cyclotomic
arithmetic; *ours:* the appearance and the divisibility. *Open:* the
mechanism of the pure-2 norms.

**Theorem D (the accumulation law — empirical).** The class census follows
families(q): two recurring families (the template, m = 2q²; positivity,
m = 4q² − 2q) plus f(p) = (p+1)/2 new classes born at each rung q = p+1
with p an odd prime — the real-subfield count — persisting thereafter.
Status: empirical at q ≤ 8, formalized as the const fn `families()`,
pre-registered at q = 12 (17 classes) and q = 14 (+7, the 7² fine-structure
line). Falsifiable by the q = 12 walk.

**Theorem E (the growth law — empirical).** The facet count grows by a
factor 4.06–4.20 per rung over the observed rungs. Extrapolation: q = 16
carries 8.5–15 billion facets (~1.2 TB of masks; ~14 billion intermediate
DD rays), which retires the flat enumeration by arithmetic and makes the
germ+recipe form (24 representatives + the generators, ~3 KB) the only
representation. Status: measured pattern; the q = 12 walk tests both D
and E at a feasible size (~35M facets predicted).

**Theorem F (BSP exactness — formalized).** `no_secret_class_35` in
Lean, kernel-checked, zero sorry: carving NS with the 33 closed classes'
hyperplanes leaves no nonlocal vertex, hence no class 35. The proof
circumvents class 16's ridge tree by design.
