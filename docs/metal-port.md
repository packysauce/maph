# The Metal port plan: the gale cut loop on GPU, in maph

**Branch: `agents/metal`** (off main @ 7e5835b1; the playground's Pebble
stack is the reference, maph's `#[metal]` pipeline is the production line).

## What exists, and where

**The reference (the Haskell playground)** — `pebble --emit metal` generates
`build/pebble_torus.metal`, validated head-to-head on Classes #6 and #8:

- `gale_screen_pairs` — the candidate pair screen: for each (pos-ray π,
  neg-ray ν), the union mask's popcount |π ∪ ν| ≤ maxUnion (the
  dimension-2 condition), emitting (π, ν, uPop) atomically.
- `gale_test_adj` — the adjacency test per candidate, via the transposed
  `zeroBit32` table (`[bit * rwStride + w32]`, top 64 rows = hologram),
  against `popEnd` limits.
- `breed_facets_z4` — the synthesis: new extreme rays from adjacent pairs,
  exact int arithmetic.
- `GaleParams` — nPos/nNeg/nStart/nEnd/mBase/maxUnion/rwStride/maxOut/hasHolo.

**The production line (maph, on main)** — the emission pipeline exists:

- `#[metal]` / `#[cuda]` attribute bodies on real functions (`mangle_row`,
  `candidate_word`, `candidate_less` — the const-where-possible pattern:
  one Rust body serving the const canonicaliser AND the GPU lowering).
- `pipeline/lower.rs` — MSL is C++14, typed locals, the bitwise table.
- `maph metal` — the CLI emission surface; `grid_canonical_metal_source()`
  is a full kernel already shipped.
- The DD (`gale_dual_dd_with_holo`) builds the same `zero_bit32` table the
  shader indexes (gale_dd.rs:331) — the buffer layouts already agree.

## The ladder

1. **The screen kernel in maph** — `gale_screen_pairs`'s logic as a
   `#[metal]`-annotated fn (union popcount, the holo-word skip, the
   maxUnion filter, the atomic emit). Receipt: `maph metal` output vs the
   Pebble kernel, side by side, semantics identical.
2. **The adjacency kernel** — `gale_test_adj` over the same candidate
   stream + the transposed table; the table already exists in the DD.
3. **The breeder kernel** — `breed_facets_z4`, **the stochastic facet
   generator**, not the DD's deterministic synthesis (a correction the
   read of the reference forced): each GPU thread breeds two or three
   known facets under random group elements with destructive-interference
   weighting, min-shifts, gcd-divides, and classifies — the *predict*
   engine of predict-verify, pairing with the exact verifier on the CPU.
   The exact-DD synthesis on GPU is a rung the reference never built; it
   is listed below as its own rung.
4. **The dispatch path** — **done**: the sibling crate `maph-gpu`
   (crates/maph-gpu), the unsafe surface quarantined from the parent's
   `#![forbid(unsafe_code)]`. Originally hand-rolled objc FFI; it died to
   the autoreleased-`MTLLibrary` lifetime (lldb: `doesNotRecognizeSelector`
   on a corpse), and the generated `objc2-metal` bindings took over —
   `Retained` objects everywhere, the unsafe confined to buffer creation,
   the index writes, and the contents deref. The runtime compiles the
   emitted source (defines + preamble baked in), marshals the buffers in
   the `GaleParams` contract's shape, dispatches, and reads back. The
   receipt: `the_gpu_screen_agrees_with_the_cpu_core` — the GPU screen's
   candidate set equals the CPU core's, exactly, as sets; the test skips
   cleanly on machines with no Metal device (CI).
5. **The A/B harness** — `gale probe --metal` (or the head-to-head verb):
   same gale rows, CPU vs GPU, exact-match on the integer rays and the
   facet count; the walked rungs as fixtures (2222 → 2333 → 2234), the
   checkpoints must match exactly.
6. **The regen pipeline** — the NS-matrix generation + solve + diff as
   maph verbs (the playground's `regen_all.sh` workflow, in-crate).
7. **The exact-DD synthesis on GPU** — the rung the reference never
   built: the deterministic cut arithmetic (the λ\* step, the exact
   combination) as a kernel, exact i64 with overflow care. New work, not
   a port; sized after the A/B harness says where the cut loop's time
   actually goes.

## The rules

- Exact arithmetic only — the GPU path is a *replacement*, not an
  approximation; a single differing ray fails the A/B.
- The shader's buffer layout is the contract (posMasks/negMasks uint4
  streams, zeroBit32, GaleParams) — the Pebble shader can drive the A/B
  before maph's own emission is complete.
- The `#[metal]` bodies follow `mangle_row`'s discipline: one body, const
  where the canonicaliser wants it, GPU-lowered where a thread is one
  element.
- Every rung lands green on `gates` + `lean` before the next.

## Tonight's rungs

Rung 1 (the screen kernel + the emission receipt) and, if the evening
holds, rung 2. The full ladder is a multi-PR arc: 001-screen,
002-adjacency, 003-breed, 004-dispatch, 005-a/b — one PR each, squash
merged, the usual ladder.
