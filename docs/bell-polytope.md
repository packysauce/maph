# The Bell polytope campaign — the one map

The consolidated index of the Bell-scenario facet campaign: what the object is, what is
measured, what each law says and where it lives in this crate, which artifacts are banked
where, and which predictions are still open courts. The living half — the run queue, the
frozen processes, the machine state — is `SNAPSHOT.md` in the playground; this file is the
durable half that rides with the code.

Every claim below carries its provenance: **measured** (a walk or a census produced it),
**registered** (a prediction written down before the run that will judge it), or **refuted**
(a prediction the measurement killed — kept, because a refuted law is also a result).

## The object

A Bell scenario with Alice at `sa` settings and `oa` outcomes each and Bob at `sb` and `ob`
has a *local polytope*: the closure of the attainable joint probabilities. The campaign's
counting object is its facet classes under the relabeling group G. The route is the Gale
dual: behaviours → the Collins–Gisin lift → an exact integer nullspace → double
description over the rows → tight masks → classes under G.

**The label trap.** The polytope label orders `(sa, sb, oa, ob)`; the CLI takes `sa,oa,sb,ob`.
The polytope `(2,2,3,3)` is the CLI string `2,3,2,3`, and `(2,2,4,4)` is `2,4,2,4`. The
checkpoint files carry their own `scenario sa oa sb ob` header — that line, not the
filename, is the authority.

## The measured surface (walked, exact)

| scenario | vertices | facets | classes |
|---|---|---|---|
| (2,2,2,2) | 16 | 24 | 2 |
| (2,2,2,3) | 36 | 96 | 2 |
| (2,2,3,3) | 81 | 1,116 | 4 |
| (2,2,2,4) | 64 | 424 | 4 |
| (2,2,2,5) | 100 | 1,840 | 4 |
| (2,2,3,4) | 144 | 19,128 | 9 |
| (2,2,2,6) | 144 | 7,736 | 7 |
| (2,2,2,7) | 196 | 31,808 | 7 |
| (2,2,2,8) | 256 | 129,096 | 11 |
| (2,2,4,4) | 256 | 11,665,992 | 34 |

Degenerate seeds: `(2,2,1,1)` refuses (a point has no facets); `(2,2,1,2)` and `(2,2,1,3)`
carry one class each. On the binary row the facet count grows ×4.0–4.3 per outcome width
(geometric, clean); the class count grows by the accumulator below.

## The laws, and where each one lives

Every landed law is a `const fn` — a calculation — asserted by the laws battery
(`crates/maph/tests/laws.rs`) against walks that run live inside the test, or against the
banked checkpoints (`LAWS_CERT_DIR`, defaulting to the playground's `cert/`; the test skips
where the file is absent).

| law | statement | code |
|---|---|---|
| corank = affine dim | `m − k = sa·sb(oa−1)(ob−1) + sa(oa−1) + sb(ob−1)`; ladder 8, 14, 24, 34, 48 | `gale_dd::cg_affine_dim` |
| the nesting accumulator | `classes(q) = 2 + Σ_{p ≤ q−1, p odd prime} (p+1)/2`; the binary row reads 2, 2, 4, 4, 7, 7, 11 — flat at the primes, switching on at the composite widths `q = p+1`; the q=8 verdict is a compile-time `const` assert | `gale_dd::nesting_class_count` |
| the templates | the CHSH-family classes sit at `m = 2q²`; the positivity class at `m = 4q² − 2q` (q = 2..8) | `tests/laws.rs` |
| the threshold law | a family anchored on a p-cycle switches on when `p + 1 ≤ q` — odd primes, even thresholds; the (2,2,4,4)'s 30-family cascade is the same event on both wheels at once | census receipts |
| orbit × stabiliser | `stab · orbit = |G|` exactly; on the binary row `|G| = 16·(q!)²` (five points, q = 2 special); every stabiliser is `2^a·3^b` — the 16×5 wheel lattice | `tests/laws.rs`, `maph gale census` |
| the mid-solve decay | `step(x, q) = x(x−1)(xq − (x−1))` — unified across the outcome width x; ten measured points over x = 2, 3, 4; the binary's `4q − 2` is the x = 2 disguise | `gale_dd::mid_decay_step`, `binary_mid_decay_step` |
| the third-order species | `x(x−1)(x−2)(q−1)²`; four measured points; the quat (4,4) value 216 is registered, untested | `gale_dd::third_order_decay_step` |
| the early descent | the live set falls by exactly 2 per cut from the cut-1 size, itself `pos(row₀) + neg(row₀)` | `gale_dd::early_live_set` |
| the Sylow hologram | the (2,2,2,8)'s 129,096 masks canonicalise under the 2-Sylow to eleven digests — each class is one 2-Sylow orbit (the stabilisers contain the whole 3-part); an 11,736× collapse | spike 004 + the two-phase walk |
| the NS-vertex count | `|V(NS(2,2,2,q))| = (2q)² + 8·T²_{q−1}` — the support-4 family is the squares, the support-8 family is 8× triangulars squared; exact at q = 2..6. The rhyme: the facet side accumulates over primes, the vertex side over all integers | measured; the const fn and the orbit refinement are the open court |
| the rank-2 recurrence | **refuted**: it predicted (2,2,2,6) = 8 classes; the walk returned 7. The eigenvalue is not in the counts — volume is dynamical, the signature list combinatorial | kept as the refuted ledger |

The carrier mechanism behind `f(p)` (the court, not yet a landed law): `f(p) = 1 +` the
conjugation pairs — the real cyclotomic subfield `Q(ζ_p)^+`'s generators, with the Gauss sum
as the norm. Each outcome-width x's carrier is `Q(ζ_{x(x−1)})`: the binary's Q, the trit's
`Z[ω]` (Eisenstein, hexagonal), the quat's `Q(ζ_12)`. The falling factorial `x(x−1)` in
front of every decay constant is the carrier's unit-group order. The trit ladder splits
three ways — split `p ≡ 1 mod 3`, inert `p ≡ 2 mod 3` with residue field `F_{p²}`, ramified
`p = 3` — which is why it is a court and not a formula.

The stabiliser–subgroup correspondence (arithmetic, exact hits so far): the q=8 positivity
stabiliser is `|G(2,2,2,7)|`; the youngest q=8 class's stabiliser (orbit 9800) is
`|G(2,2,4,4)| = 8·(4!)⁴ = 2,654,208`; at q=9 the 5184-class is the square of the rung's own
positivity orbit and points at `G(2,2,2,7)`. Registered: the full table, one script over
the banked orbit tables, no walks.

## The verbs (`maph gale …`)

- `walk --scenario sa,oa,sb,ob [--out ckpt]` — the exact classes in one verb: behaviours →
  DD → masks → grouping → checkpoint.
- `probe --scenario … [--ray-cap N] [--dump-masks]` — the count-only feasibility probe;
  phase one of the two-phase walk.
- `group --scenario …` — phase two: read the dumped masks, complement them into tight
  masks, group under G, reconstruct the representative rays.
- `census --checkpoint <path>` — containment, covers, trits, the phase alphabet, and the
  laws verified live against the stabiliser census.
- `ns`, `solve`, `stab`, `dump`, `audit`, `adm` — the supporting cast.

The two-phase discipline is not an optimisation. The (2,2,2,8) walk OOM'd the laptop when
the DD's ray pool — tens of gigabytes, retained by the allocator even after the result
drops — shared a process with the grouping. Phase one dies with the pool; phase two peaks
under 1GB.

## The artifacts (banked where)

- `playground cert/` — the class checkpoints. On disk: `bell_2222`, `bell_2223`,
  `bell_2333` (scenario 2,3,2,3), `bell_2334` (scenario 2,3,2,4), `bell_2227`,
  `bell_2228`, `bell_2244_34classes`, plus the 528-pair audit, `regen_all.sh`, and the
  verify scripts. `bell_2224/2225/2226` are not banked: each is a `maph gale walk` of
  seconds to minutes (`--scenario 2,2,2,4 --out …`); the expensive rungs are the ones
  worth a file.
- `playground scratch/` — `masks_2228.txt` and `masks_2229.txt` (the q=9 phase one:
  520,272 facets, 324 vertices, growth ×4.03 held; the class count awaits phase two),
  `regen_full.txt` (the seven-scenario cut curves behind the decay laws),
  `stab_ledger.txt` (the eight-walk stabiliser ledger), `species_curves.txt`, and the
  5.17GB class-3 ADM memo.
- `playground spikes/` — 001 the Bell-ISA, 002 the pivot-instruction, 003 the
  unrepresentable-pivot, 004 the Sylow hologram, 005 the IPv6-polytope and the
  ridge-from-structure, 006 the norm-bound, 007 the radix-ISA (the carrier's affine
  digit action: full at x = 2, 3, proper at x = 4).
- `playground lean/` — `BellCompleteness.lean`, the proof shape: closed walls (UNLISTED =
  0, enumerated) plus every non-local NS extreme point violated (analytical) gives
  `P_known = L`; the class list rides in as hypotheses, so completeness is
  analytical-on-top-of-enumerated. The repo's `lean/` is the checked lake environment;
  the campaign skeletons are not yet in it.
- `playground paper/PAPER.md` — the paper outline ("No Class #35"), the claims–evidence
  map, and the critical path.

## The open courts (registered, not yet measured)

1. **(2,2,2,9) → 11 classes, flat.** The accumulator banks nothing at q = 9 — the next
   switch is p = 11 at q = 12. Phase one is banked; phase two needs the orbit-canonical
   grouping.
2. **(2,3,2,5) ∈ {13, 14} against 12.** The Eisenstein inert-p court: `f(5)` is 4 (the
   `(25−1)/6` unit-orbit count) or 5 (the `±ω` refinement); the dyadic control reading
   `f(5) = 3 → 12` is the registered refutation candidate.
3. **The quat third-order 216** — `third_order_decay_step(4, 4)`.
4. **(2,2,5,5)** — the diagonal's fifth term. Killed locally at 1h35m; the honest road is
   the walk on the big machine, probe first, cap 20M.
5. **The class-3 big-boy relaunch** — 136 orbits / 87,359 ridges against the preserved
   5.17GB memo.
6. **The stabiliser correspondence table** — one script, no walks.
7. **The vertex-orbit refinement** — the orbit sweep on the NS dumps: does the orbit count
   within each vertex family follow its own closed form?

## The machine discipline

- Nothing heavy on the laptop. The wide walks and probes go to the big machine (x86_64,
  32 threads, more RAM); the laptop stays interactive. ALWAYS probe before walking a new
  width.
- Each maph process spawns a full rayon pool — serialize the heavy runs or cap
  `RAYON_NUM_THREADS`.
- CI: never dispatch `gates.yml` while a `pull_request` run is live — the rust-cache race
  tears the cache (the SIGILL flake).

## The ladder (what is upstream)

Merged: #208 bilinear schemes · #209 the ridge walk · #210 grid canonical form + the CUDA
dialect · #211 `Pow2Mask<W>` · #213 the gale tooling · #214 recursive ADM · #215 the
rewrite boundary · #216 wave-parallel BFS · #218 integer rows · #219 the integer pivot +
closure memo · #220 the collatz two-bit state · #221 the walk, the census, the probe ·
#222 native codegen · #223 the count-only probe, the laws as self-verifying proofs, the
masks-only walk · #225 the walk honors `--checkpoint` · #226 the P-side as const fns.

Open as of 2026-12-25: #224 (the parallel grouping — 4–8× the walk, plus the latent
hologram-width fix) and #227 (the Bell machine as a type: the scenario compiled, the laws
as consts, the orbit-canonical grouping as a method). The Metal dispatch port — the
`maph-gpu` crate, the objc2-metal quarantine, rungs one through six — lives on
`agents/metal`. `gh pr list` is the live truth; this section is a snapshot.
