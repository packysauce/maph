# The DD on the GPU — the `_OK` lines still to earn

`tools/metal/run_checks.sh <path-to-maph>` is the harness. The lines that print today are **OK**; this file is
the map of the lines that do not exist yet. Each entry: the line a check should print, what it proves, and
where the piece lives.

## Green today (for reference)

| line | proves |
|---|---|
| `LIMBS_OK` | `dot_sign` emitted MSL = exact sign, 65536 dots of dim 49 (7.9 ns/dot) |
| `ROW_SIGNS_OK` | `row_signs` = exact signs of one row against 128 beano-addressed rays (1.99 ns/dot) |
| `COMBINE_OK` | `combine_rays` = i_a(p ∧ q) = (a·p) q − (a·q) p, 4096 contractions (62.6 ns/contraction) |
| `GCD_OK` | `gcd128` = Stein binary gcd of two two-limb values, 4096 GPU pairs |
| `DIVIDE_OK` | `divide_ray` = signed two-limb division by the gcd, 1024 threads × 49 entries |
| `METAL_GRID_OK` | the grid canonicaliser (bit mangler) on the walk's masks, 130 masks |

## The lines still missing (the map)

1. **`ROW_DOTS_OK`** (done: `tools/metal/row_dots_check.swift` prints it) — `row_dots` on the device = the exact two-limb dot *values* for 128 beano-addressed rays
   (so far only `tests/limbs.rs` checks it on the CPU). Needs: `tools/metal/row_dots_check.swift`. No new
   kernel code — just the check.
2. **`NORMALISE_OK`** (done: `oracle_check.swift` → `ORACLE_OK`: gcd, divide, normalise all match the oracle values) (kernel emitted: `normalise_ray`; oracle written, check crashes — see 2026-12-16 note) — gcd + divide together on the device: for a fresh ray, `gcd128` over its 49 entries,
   then `divide_ray`, and the result has gcd 1 and equals the CPU `i128` normalisation. Needs a chained
   emitted function (`gcd` over an array + divide) — small addition to `number/limbs.rs`.
3. **`PAIR_OK`** (done: `tools/metal/pair_check.swift` vs `pair_oracle.txt` → `PAIR_OK`) — one adjacent pair on the device through all four kernels in sequence:
   `row_dots` → `combine_rays` → `gcd128` → `divide_ray` produces the fresh ray that
   `sweep_state` produces for the same pair. Needs the per-pair kernel emitted from Rust (the first new
   kernel after the arithmetic pieces).
4. **`SMALL_STEP_OK`** (done: `step_check.swift` vs `step_oracle.txt` → `STEP_OK`, one row of (2,2,2,2) on the GPU equals `sweep_state`) — one DD row step (partition rays by sign of `row · ray`, pair the opposite sides,
   emit + normalise the fresh rays, dedupe) on the GPU = the CPU `sweep_state` step for a small rung
   (e.g. (2,2,2,2)). Needs the pair kernel + adjacency (see 5) + a dedupe check.
5. **`ADJACENCY_OK`** (done: `tools/metal/adj_check.swift` + `adj_oracle.txt` → `ADJACENCY_OK`, 200 pairs) — the witness scan (posting list, popdesc order, early exit) on the GPU = the CPU
   adjacency verdicts for the same pairs on a rung. Currently the adjacency test is CPU-only (`sweep_state`).
6. **`SWEEP_RUNG_OK`** (done: `sweep_check.swift` vs `sweep_oracle.txt` → `SWEEP_OK`: all 7 pending rows of (2,2,2,2), final 24 rays = `sweep_state`, every intermediate state compared) — the whole ridge DD for a small rung on the GPU = CPU `sweep_state` ray list and
   counts (bit-for-bit same rays, since the arithmetic is exact).
7. **`WALK_GPU_OK`** (done: `SWEEP_RUNNER` hook + `tools/metal/sweep_runner.swift`; class walk at (2,3,2,4): CPU and GPU-sweep runs give identical canonical class keys, 9 classes) — the class walk with the GPU DD *and* the GPU canonicaliser = the CPU walk's keys and
   class count at (2,3,2,4) (the rung both finish on). Today only the canonicaliser is on the GPU; the walk
   is `METAL_GRID_RUNNER=grid_batch`, 82.4 s vs 247.0 s.
8. **`TARGET_WALK_OK`** — the (2,4,2,4) class walk with no unresolved classes. This is the *answer* line, not
   a kernel line: it needs the 240-tight-vertex seed's ridge DD to get past its degeneration (Abandoned at
   the cap in every row order; a different adjacency route, or an orbit-wise step, or a different seed —
   not more speed).
9. **`CERT_OK`** (partly done: `certificate` now emits per-class ridge counts and `across [class indices]` plus a final `closed under adjacency: yes/no`; verified for (2,2,2,2) and (2,3,2,4) — 9 classes, closed, no unlisted, 103 s. Still open: (2,4,2,4) needs a non-degenerate seed, and a CLI verb) — the certificate the lefttosolve answer would be: N classes closed under adjacency, one
   facet inequality per class, its tight vertices, every ridge adjacency mapped to a listed class, no
   unresolved entries. Needs 8 plus a writer.

## Order the lines go green in

`ROW_DOTS_OK` → `NORMALISE_OK` → `PAIR_OK` → `SMALL_STEP_OK` → `ADJACENCY_OK` → `SWEEP_RUNG_OK` →
`WALK_GPU_OK` → `TARGET_WALK_OK` → `CERT_OK`.

Lines 1–7 are engineering (each is an emitted Rust body + a Swift check on the model of the five that print
today). 8 is the open problem; 9 is the deliverable that only exists once 8 is closed.

## 2026-12-16 progress

- `ROW_DOTS_OK` green (`tools/metal/row_dots_check.swift`).
- `normalise_ray<DIM>` emitted (gcd over all entries via `gcd128`, then `divide_ray`): metal `void
  normalise_ray(ulong lo[49], ulong hi[49])`. Walker learned `&x`/`&mut x` expressions (array args already
  decay to pointers), so `divide_ray` now calls `divide128` with `&mut q` — no second copy of the division.
- Oracle approach (user's steer): values that check the GPU does the right thing come from an oracle, not
  from a second implementation of the algorithm. `tools/metal/make_oracle.py` writes `oracle.txt` (gcd,
  divide, normalise inputs + expected from Python big integers); `oracle_check.swift` runs the emitted
  kernels and compares. **Status: oracle_check crashes (SIGTRAP, no message yet) — not green.**
- `ROW_DOTS_OK` and the five old checks still pass; 14 limb tests pass.

## 2026-12-16 later

- `oracle_check` runs and prints its breakdown: **gcd 48/48 ✓, divide 48/48 ✓, normalise 0/4 ✗ (ORACLE_BAD 196)**.
- Bug found and fixed on the way: `1 << b` in `divide128` emitted as C `int` shift → high quotient bits lost on the
  GPU for b ≥ 32. Replaced with a mask built by doubling (`top` via 63 shifts, halved with `>>`), no typed
  literal needed. Rust tests still pass; the oracle confirms the divide is right on device now.
- `normalise_ray` emitted MSL reads correctly (gcd loop over entries, `gcd128(g[0], g[1], a_lo, a_hi, next)`,
  `if ((g[0] | g[1]) != 0) { return divide_ray(g[0], g[1], lo, hi); }`) but on device the entries come back
  unchanged — the gcd path inside `normalise_ray` is suspect (the emitted `divide_ray`/`divide128` are fine by
  the oracle). Next: print `g[0], g[1]` from the kernel or run one entry through it.

## 2026-12-16 metal debugging notes (normalise_ray)

How to see inside an emitted MSL body without a debugger: take the text from `maph metal --node X`, add a
`device ulong* dbg [[buffer(2)]]` parameter to the function, write `dbg[0] = g[0]; dbg[1] = g[1];` at the
line of interest, wrap it in a kernel that copies the buffers in/out of thread-local arrays, run ONE thread
and print the buffer. That is `/tmp/norm_probe.swift`.

What it shows:
- Input `[240, 360, 0, …]` (all positive, two non-zero): `g = 120, out = [2, 3]` — the emitted
  `normalise_ray` is **correct** for that case.
- Input = the first real oracle line (49 entries, mixed signs, magnitudes ~1e16): `g = 1, out = (75495551853997920,
  hi = 1)` — gcd collapsed to 1 and the high limb came out 1. So the fault is in the emitted gcd/divide path
  for mixed-sign large entries, not the Swift harness (harness copy-in/out already matches the probe).
Next suspect: `gcd128` when called with a two-limb value whose `hi` is `UInt64.max` after the abs step
(`!a_hi` on a negative whose `a_lo != 0` → `a_hi = 0`, fine; but `a_lo == 0` case gives `!max + 1 = 0`), or
`divide128` with `d_hi = 0, d_lo = 1`. One thread + dbg prints settles it in a minute.

## 2026-12-16 fixed: `!` on an integer is logical NOT in the dialects

Per-iteration dbg dump: `a_lo = 1` after the abs step. Cause: the walker emits Rust `!x` verbatim, and in
C/MSL `!x` on an integer is *logical* negation (`!lo + 1` = 1), not bitwise. `~` is the bitwise operator.
Fix in `number/limbs.rs` today: `ones64()` (built by 63 shifts, no literal) and `ones64() - x` wherever the
body would write `!x`; bools still use `!` and that is correct. **Walker hazard**: until the walker learns to
emit `~` for integer operands, bodies must not use `!` on integers (also affects the old `leading_zeros`
bit trick, now written the same way).

`ORACLE_OK`: gcd 48/48, divide 48/48, normalise 4/4 against `tools/metal/oracle.txt` on the M4 Max.
`run_checks.sh` now runs `row_dots_check` and `oracle_check` too.

## 2026-12-16 `PAIR_OK`

`number/limbs.rs::pair_ray<DIM, LOG>(row_lo, row_hi, ray_lo, ray_hi, p, q, out_lo, out_hi)` — the whole DD
pair step in one emitted function: dot the row with ray p and ray q at their beano slots `(j << LOG) | i`,
`combine_rays` (dp·q − dq·p), then `normalise_ray`. Emitted MSL:
`void pair_ray(ulong row_lo[49], ulong row_hi[49], ulong* ray_lo, ulong* ray_hi, ulong p, ulong q, ulong out_lo[49], ulong out_hi[49])`.

Oracle: the Rust test writes `tools/metal/pair_oracle.txt` (row, p, q, want — from the trusted i128 path) when
`PAIR_ORACLE=<path>`; `pair_check.swift` runs one GPU thread and compares → `PAIR_OK`. 15 limb tests pass.

## `SMALL_STEP_OK` / `ADJACENCY_OK` — what the CPU step does (read from `sweep_state`, 2026-12-16)

One row step, in `search/facets.rs::sweep_state`:

1. `dots[t] = a · ray_t` (i128) for every live ray → split into `positive`, `negative`, `zero`.
2. Rays on the positive and zero side go into `next` **unchanged** (zero gets bit `i` set in its mask).
3. Positive × negative pairs: **adjacency test** first — a pair is adjacent iff no live ray has zero on every
   row of their common zero set. Implemented as a witness scan over `posting[b]` (the rays whose mask has
   bit b), walking the shortest of the common-zero rows' lists from its end (`FACETS_ORDER=popdesc`: sorted
   by mask popcount desc). If a witness exists the pair is dead; else `fresh = (a·p)q − (a·q)p`, gcd-normalised
   → `pair_ray` — and the fresh ray's new mask is the intersection of p's and q's masks (plus nothing: the
   fresh ray is on the new hyperplane automatically).
4. Dedupe fresh rays (hash bucket + slice compare), unioning masks for coinciding rays.

So the next emitted kernel is the **witness scan**: given the common-zero row set V(p,q) (a bitmask of rows),
decide whether any live ray r has `V(p,q) ⊆ zeros(r)`; the GPU version is `pair_ray` + this predicate per
candidate pair. Plan for the slice:

- `adjacent<ROWS>` emitted fn: args = pair masks (`&[u64]` words), the flat mask table of live rays
  (`&[u64]` word per ray per word), ray count → bool (scans words with `&` and `!= 0` early exit).
- Swift/oracle check: take a small rung's (2,2,2,2) live state from Rust (masks + ray pairs, oracle file),
  run the emitted predicate on every positive×negative pair on the GPU, compare with the CPU adjacency
  verdicts → **`ADJACENCY_OK`**.
- Then wire `pair_ray` behind the predicate and one whole row step can be compared to `sweep_state` →
  **`SMALL_STEP_OK`**.

## 2026-12-16 `ADJACENCY_OK`

`number/limbs.rs::adjacent_pair<WORDS>(masks, live, p, q, min_shared)` — emitted MSL
`int adjacent_pair(ulong* masks, ulong live, ulong p, ulong q, ulong min_shared)`: `inter = mask[p] & mask[q]`,
popcount by `bits &= bits - 1` (no intrinsic needed), `shared < min_shared` → 0, else 0 iff some third live
ray contains `inter`. Note: the emitted `ulong*` parameter is a generic pointer, so a harness kernel must copy
device buffers into a thread-local array before calling it (device pointer does not bind to the default
address space).

Oracle: `tools/metal/make_adj_oracle.py` → `adj_oracle.txt` (200 random mask tables, the verdict from the
definition), `adj_check.swift` → `ADJACENCY_OK`. Rust test `adjacent_pair_is_the_witness_predicate`.
9 checks in `run_checks.sh`; map #4 (SMALL_STEP) is now the only pre-sweep kernel left.

## 2026-12-17 starting from the end: `certificate` (CERT_OK writer)

`crates/maph/src/search/certificate.rs::certificate(sa, oa, sb, ob)` -> text: header (`maph facet certificate
(sa,oa,sb,ob)`, vertex count, dimension, class count) then one block per class `class i: inequality [c...]
tight [v...]` from `gift_wrap_classes` + `tight_mask`. Test `tests/certificate.rs` on (2,2,2,2): 16 vertices,
2 classes, every line well formed. Not yet: ridges per class mapped to classes (adjacency closure line), a
seed parameter for the (2,4,2,4) walk (positivity seed degenerates), and a CLI verb.

## 2026-12-17 SMALL_STEP in pieces: `pair_if_adjacent` and turbofish in the walker

- `number/limbs.rs::pair_if_adjacent<DIM, LOG, WORDS>`: calls `adjacent_pair`, and on 1 calls `pair_ray` into
  the out arrays and returns 1; on 0 returns 0 and writes nothing. Emitted:
  `int pair_if_adjacent(ulong row_lo[49], ulong row_hi[49], ulong* ray_lo, ulong* ray_hi, ulong* masks, ulong live, ulong p, ulong q, ulong min_shared, ulong out_lo[49], ulong out_hi[49])`.
  Rust test `pair_if_adjacent_gates_pair_ray_on_adjacency` (17 limb tests).
- Walker: `f::<N>(…)` (turbofish) now emits as the bare call `f(…)` — previously `CUDA can only call a bare
  function name`. Const args on calls are not carried into the emitted text, so the callee instantiation comes
  from *its own* attribute (`adjacent_pair` is `WORDS = 4`); `pair_if_adjacent` therefore also declares
  `WORDS = 4` for now.
- Still open for SMALL_STEP_OK: the host loop over a row (signs via row_signs → positive×negative pairs →
  pair_if_adjacent per pair → dedupe + mask union) hooked to a GPU runner and compared against `sweep_state` on
  (2,2,2,2); masks on GPU would be `WORDS = 4` (256 rows) for the target.

## 2026-12-17 SMALL_STEP: blocked on a seam in `sweep_state`

Trying to write the step oracle hit this: `sweep_state(rows, stop_after, cap)` breaks only *after* it has
processed a row and pushed it to `done`, and `done` starts with the chosen basis rows. At (2,2,2,2) that is
dim = 9 (affine dim 8): `stop_after = 9, 10, 11` all return the same state (10 rays, `done` = 9 chosen + row 3).
So the state *before* row 3 cannot be read out of `sweep_state` at all — every call already has one row applied.
Needed seam: either expose the initial rays/masks construction, or have `sweep_state` check `stop_after` before
the row (so `stop_after = dim` returns the initial basis state, 9 rays). With that, the step oracle is: before =
stop_after dim, after = stop_after dim+1, and the row is the one in `done_after \ done_before`.
`facets::integer_ray` is now `pub` (the test needs it).

## 2026-12-17 `SMALL_STEP_OK`

`sweep_state` now checks `stop_after` *before* processing a row (`stop_after = dim + 1` returns the basis state,
`+2` one row later); `tests/step_oracle.rs` (`STEP_ORACLE=<path>`) writes the row, the rays+masks before
(9 rays) and after (10 rays) at (2,2,2,2), padded to DIM 49. `step_check.swift` runs signs with the emitted
`dot_sign` (thread per live ray) and fresh rays with the emitted `pair_if_adjacent` (thread per positive×negative
pair), carries positives/zeros, unions masks on duplicates, and compares the (ray, mask) sets → **`STEP_OK`**
(2 pairs, 2 fresh, 10 rays). The walker's emitted `ulong*` params are generic, so each kernel copies its
inputs into thread-local arrays; the two emissions (dot_sign, pair_if_adjacent) are separate libraries to avoid
duplicate dependency symbols. `run_checks.sh` now runs 10 checks.

## 2026-12-17 `SWEEP_RUNG_OK`

`tests/sweep_oracle.rs` (`SWEEP_ORACLE=<path>`) writes for (2,2,2,2): the rows in processing order with their
indices, the basis state (9 rays), the final state (24 rays) and every intermediate state `state m` after m rows.
`sweep_check.swift` runs each row as in `step_check` (dot_sign + pair_if_adjacent, host dedupe/mask union) and
compares the tables after every row → **`SWEEP_OK`** (7 rows, 24 rays).
Two bugs found by that comparison, both harness-only: the kernel copied only 8 beano slots (`8 * 64`) into its
local flat arrays, so rays at slots ≥ 8 read as zero (fixed to `live * 64`); and a debug write into `out_lo[t*49+40]`
showed up as a 4-ray mismatch at state 4 (removed). `run_checks.sh` now runs 11 checks.

## Next: `WALK_GPU_OK` — wiring the GPU sweep into the walk

`class_walk_from` calls `sweep_state`. Hook it the way the canonicaliser is hooked (`METAL_GRID_RUNNER`):
env `SWEEP_RUNNER=<path to sweep binary>`; `sweep_state` writes the request in the oracle format (rows in
order, basis state) to a temp file, runs the runner, reads back the final rays+masks. A generic
`sweep_runner.swift` is `sweep_check.swift` without the oracle comparison.
Blocker to size first: `pair_ray`/`adjacent_pair` are pinned at `LOG = 6` (64-wide beano slots, 128 rays max) and
the harness kernels keep `fl[8192]`. At (2,3,2,4) live rays run into the thousands, so the emitted pair kernel
needs a larger `LOG` (e.g. 12 -> 4096 slots) or a tiled layout; the kernel's local flat array grows with it
(thread-local memory limit). `row_signs` is pinned at RAYS = 128 for the same reason.

## 2026-12-17 Metal slice parameters are `device` pointers

`Metal::slice_parameter` now spells `device ulong* name` (fixed-size array parameters stay generic, so local
arrays still flow through them and `&mut` outputs work). Harness kernels no longer copy the flat ray / mask
buffers into thread-local arrays: `pair_ray`, `pair_if_adjacent`, `adjacent_pair`, `row_signs`, `row_dots`
take device buffers directly. Only the small [49]-entry row and out arrays are still local copies.
No ray-count ceiling from thread-local memory any more — the limit is device memory (~1.06 KB/ray).
11 checks green; 17 limb tests; metal tests 7; snapshot OK.

## 2026-12-17 adjacency coding bench: the witness scan wins, the bitset AND loses

`tests/adj_bench.rs` (env `ADJ_BENCH_SCENARIO`) runs both adjacency tests over the same sampled pairs
(≤ 20 000) at a mid-sweep state and asserts identical verdicts:

| rung | live rays | pairs passing popcount | scan | transposed-bitset AND |
|---|---|---|---|---|
| (2,2,3,2) | 49 | 120 | 53 ns/pass (1028 steps) | 48 ns/pass (1326 word-ops) |
| (2,3,2,3) | 665 | 4874 | 80 ns/pass (109 385 steps) | 142 ns/pass (1 354 056 word-ops) |
| (2,3,2,4) | 4375 | 7285 | 145 ns/pass (218 299 steps) | 1265 ns/pass (18 471 162 word-ops) |

Verdicts agreed everywhere. The scan wins 8.7× at (2,3,2,4) because a witness against adjacency usually
turns up within ~30 candidate steps (posting lists walked from the popcount-sorted end), while the bitset
AND pays |inter| × N/64 word-ops for every pair with no early exit. So: no coding change to the masks;
the witness scan stays, on GPU too.
What that did surface: the emitted `adjacent_pair` scanned **all** live rays even after a witness was found
(no early exit). Added: on finding a containing ray it sets `t = live` (loop ends next step). GPU checks
re-run: 11 green, 17 limb tests.

## 2026-12-17 `WALK_GPU_OK`

- `search/facets.rs::sweep_state` has a GPU path: when `SWEEP_RUNNER=<path>` is set, it spawns the runner once
  per process (stdin/stdout line protocol) and sends the pending rows + basis state; the runner returns the
  final rays and masks. Falls back to the CPU loop if the runner is absent or fails. `SWEEP_RUNNER_TRACE=1`
  prints one line per GPU sweep.
- `tools/metal/sweep_runner.swift`: persistent runner — compiles the emitted `dot_sign` and `pair_if_adjacent`
  libraries once, then loops: read `begin …`/`row …`/`initial …`/`ray … | …`/`end`, run the rows on the GPU
  (same step as `sweep_check`), write `final <n>`, rays+masks, `done`. `MAPH_BIN` names the maph binary
  (default `/Users/packy/src/maph/target/release/maph`).
- `tests/walk_gpu.rs` (`WALK_KEYS_OUT=<path>`, `WALK_SCENARIO` default `2,3,2,4`) writes the sorted canonical
  class masks of the class walk (`gift_wrap_classes` + `canonical_mask_hybrid` of each rep's tight set).
  CPU run vs `SWEEP_RUNNER=/tmp/sweep_runner` run: **WALK_KEYS_MATCH**, `classes 9`.
- Facets tests (4) pass with the runner on; 11 Metal checks unaffected.

Remaining on the map: #8 `TARGET_WALK_OK` (the 240-tight seed's ridge DD — open math) and #9 `CERT_OK`
(ridge-closure lines in `certificate` + seed + CLI verb).

Correction to the `WALK_GPU_OK` entry above: the first walk comparison matched for the wrong reason — the
runner was dying on the first request (its Swift `flatLo` was sized `128 * 64`, too small once a state has
more than 128 rays, so the process crashed and `sweep_state` silently fell back to the CPU; `SWEEP_RUNNER_TRACE`
showed 0 GPU sweeps). Fixed: `flatLo` is `live * 64` in `sweep_check.swift` and `sweep_runner.swift`, and
`min_shared` is now `dim - 3` (affine dim − 2; `sweep_state`'s `dim` is rows[0].len() = affine dim + 1).
Re-run: 9 GPU sweeps engaged, **WALK_KEYS_MATCH** (`classes 9`), facets 4/4 with the runner, 11 checks green.

## 2026-12-18 certificate closure

`search/certificate.rs::certificate(sa,oa,sb,ob)` now lists, per class, `ridges N across [j …]` — every ridge's
other facet is found with `pivot::neighbour` (made `pub(crate)`) and its class looked up by canonical mask key
(`canonical_mask_hybrid` of the tight set) — and ends with `closed under adjacency: yes|no`. Tests:
`tests/certificate.rs` (2,2,2,2) passes fast; `the_certificate_of_the_second_rung_closes` (ignored, explicit)
on (2,3,2,4): **facet classes 9, closed under adjacency: yes, no unlisted**, 103 s, text at
`/tmp/certificate_2324.txt`. Remaining for the target: a non-degenerate seed for (2,4,2,4) and a CLI verb.

## 2026-12-18 the target wall, as math

Seed (positivity) facet at (2,4,2,4): 240 tight vertices in dim 47. Its stabiliser K = stab_G(F) acts on those
240 vertices in **two orbits, 144 + 96** (`seed_stabiliser_orbits`; test `stab_probe`). At (2,3,2,4): three
orbits 72 + 36 + 24.
Known: row-order shuffles do NOT cure the ridge DD blow-up (seed_ridge_probe), so it is not bad ordering;
the intermediate cones genuinely have >10^6 extreme rays before the last rows cut them down.
The symmetry handle: an order that adds whole K-orbits keeps the intermediate cone K-invariant, so its extreme
rays come in K-orbits and one representative per orbit suffices (compression ~|K|/|stab(ray)|). Adding a
partial orbit breaks invariance — so the orbit-wise update must add an orbit as one layer, not one row at a
time. Alternative to price: the ridge polytope of the seed facet is the polar-ish object of the 144+96 orbit
split; its rays (= ridges of F) may be enumerated as the extreme rays of the quotient cone (fundamental
domain under K), which is SymPol's ADM-style symmetry handling.

The home for this ladder and its reading is now `docs/facet-enumeration.md` ("the 2-part and the 3-part").

## 2026-12-18 stabiliser orbit ladder (seed / positivity facet)

seed_stabiliser_orbits(sa,oa,sb,ob), largest first:

| rung | orbits | total | shape |
|---|---|---|---|
| (2,2,2,2) | 8, 4 | 12 | 2:1 |
| (2,2,3,2) | 8, 8, 8 | 24 | 1:1:1 |
| (2,3,2,2) | 12, 12, 6 | 30 | 2:2:1 |
| (2,4,2,2) | 24, 24, 8 | 56 | 3:3:1 |
| (2,2,3,3) | 36, 36, 18 | 90 | 2:2:1 |
| (2,3,2,3) | 36, 36 | 72 | 1:1 |
| (2,2,4,3) | 108, 108, 54 | 270 | 2:2:1 |
| (2,3,2,4) | 72, 36, 24 | 132 | 6:3:2 |
| (2,4,2,4) | 144, 96 | 240 | 3:2 |

Always 2–3 orbits: K never fixes or splits into many pieces — small orbit count, large orbits → good compression.

Bit reading of the orbit ladder: every orbit size is **2^b · 3^a** (b = 1..5, a = 0..3):
4=2², 6=2·3, 8=2³, 12=2²·3, 18=2·3², 24=2³·3, 36=2²·3², 54=2·3³, 72=2³·3², 96=2⁵·3, 108=2²·3³, 144=2⁴·3².
In binary that is the word for a power of 3 (1, 11, 1001, 11011) shifted left by b — popcount 1, 2 or 4.
Odd factors other than 3^a (5, 7, 15, 21, 45, 135) occur only in the rung sums (30, 56, 90, 270).

## 2026-12-18 the wall falls: the seed's complement is one digit block

The positivity facet's tight set is 256 minus the 16-vertex lattice Z = {a0 = 0, b0 = 0, a1/b1 free};
Z is a *digit block* (fix one base-4 digit per party) and G's orbit of Z has only (sa*oa)*(sb*ob) = 64 blocks,
not 2.65M. So "facet F adjacent to the pest" is `rank(T_F \ B) == dim - 1` over the 64 blocks —
`classes * blocks = 2176` exact rank tests instead of a 90M sweep or a ridge DD.

`pivot::seed_block_ridge_hits` (exact `facets::rank` over `Frac`) on the 34 checkpoint class masks of
(2,4,2,4): **34 of 34 classes have a witness block with rank 47, in 0.2 s** (test
`k_sweep::the_positivity_facets_ridge_closure_covers_every_class`, ignored, run explicitly). The witness
block is usually b0 = 1 — i.e. adjacency to the positivity facet is an outcome relabelling away. This
supplies the class-1 ray-closure "across" list the DD wall was blocking: class 1's neighbours are all 34
classes. Remaining plumbing for CERT_OK at the target: give `certificate` a precomputed class list (from a
checkpoint) and let the positivity class take its across list from the block table.

All-hits closure run: `seed_block_ridge_hits` now returns every rank-47 (class, block) pair (no early exit) —
**1,628 witnesses** over the 34 classes, and `seed_across_classes` (exact `pivot::neighbour` + canonical mask)
finds **unlisted 0**: every across-facet of every witness ridge lands on one of the 34 listed classes.
`cargo test --release --test k_sweep -- --ignored the_positivity`: both tests pass in 8.5 s
(per-class witness counts [49,47,58,53,45,64,59,53,45,44,36,44,44,44,34,63,55,48,45,50,50,40,56,60,46,36,47,48,44,36,43,41,47,54]).
Caveat: this closes class 1 (positivity facet) at class level — any facet adjacent to it is a G-image of a
listed class. Completeness for the other 33 classes still rests on their ridge DDs from the walk.

## 2026-12-17: the stateless dispatcher (sweep_runner retired)

The old `sweep_runner.swift` reimplemented the row state machine in Swift (rays as `[[Int128]]`, a
`Dictionary<[Int128],[UInt64]>` dedupe, pair enumeration). That duplicate implementation died on the target's
big i128 values (an `Int64($0)!` trap) and then on memory (the Swift dictionary + pair buffers reached tens
of GB at ~25k rays). Replaced by:

- `tools/metal/metal_dispatch.swift` — **stateless**: compiles `dot_sign`+`sk` and `pair_if_adjacent`+`pk`
  once and answers two line requests on stdin: `signs <live>` (row + rays -> `signs <ints>`) and
  `pairs <live> <min_shared>` (row + rays|masks + `pos`/`neg` index lists -> `n <hits>` then
  `v p q <49 lo hi>` lines). No sweep state.
- `facets::sweep_on_gpu` now drives the row loop in Rust: per pending row, signs request -> pos/neg/zero in
  Rust, pairs request -> hits, merge carried + zero (row bit) + fresh through the same `found`/`seen`
  bucketed dedupe as the CPU path, masks kept in Rust. `SWEEP_RUNNER` now names `/tmp/metal_dispatch`.

Two bugs found on the way: (1) dispatched threadgroups rounded up to 64 threads, so threads `t >= count`
ran `pk` and wrote past `out_lo/out_hi`, corrupting high limbs (`-1` came back as `2^64-1`); fixed with
`dispatchThreads` (exact count). (2) `sweep_on_gpu` silently returned `None` on a dead runner; it now
traces the reason when `SWEEP_RUNNER_TRACE` is set.

The target certificate now runs row by row without a cap (row 143 at ~27k rays in 40 s) instead of dying.
