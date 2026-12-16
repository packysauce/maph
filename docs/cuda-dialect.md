# The CUDA dialect — why, what exists, what it takes

Notes from the session that enumerated the (2,4,2,4) Bell polytope and found the one step worth
moving to a GPU. Written to be picked up cold.

## Where the search got to

Target: lefttosolve.com's *"Complete list of facet classes of the two-setting, four-outcome bipartite
Bell polytope"* — `(2,2,4,4)`, 256 deterministic behaviours, dim 48, |G| = 2,654,208, N = number of
G-classes of facets. Jesus & Zambrini Cruzeiro list 34 classes (11,665,992 facets) without a
completeness claim; Staufenbiel recovers 34 by sampling.

Our class walk (`search/pivot.rs::class_walk_from`, seeded from the smallest sampled neighbour's
facet) drained its queue: **34 classes, 5 unresolved at the DD cap** in 324 s on puter. Closing the
5 holes gives the adjacency-closed certificate the site's contract asks for.

Speed work on the way there:

- `memory/facets.rs`: `Mask<const W: usize>([u64; W])` by value; `apply` is a `const fn`.
- The symmetry group on the Alice-by-Bob grid (`fibres_a × fibres_b`, `v = fa*fibres_b + fb`):
  each element is a row permutation times a column permutation (a setting permutation and one outcome
  permutation per setting, the wreath action on base-`o` digits), plus a transpose when the scenario
  is symmetric. `grid_group` lists them (1152 × 1152 at the target).
- `canonical_mask_grid` / `canonical_mask` (hybrid: orbit walk while ≤ 20 000 elements, grid form
  beyond): the canonical form equals `orbit_of_mask(..)[0]`. 2 s → **36 ms** per target mask
  (75 ms with `Vec<u64>`, 36 ms after `Mask<W>`).
- `canonical_grid_const::<W, R, C>(mask, rows, cols, swap)` runs in `const`; a test bakes the
  positivity canonical form of (2,2,2,2) and (2,2,3,2) at compile time and checks it against the
  orbit walk and the runtime form. (2,3,2,4)'s const form exceeds the const-eval budget.)
- `PIVOT_CHECKPOINT=<path>` writes the walk state after every class to `<path>.<sa><oa><sb><ob>`
  (per scenario) and resumes from it.
- Benchmarks (same HEAD): M4 Max 14 cores native — grid canonical 34.3 ms/mask, 2324 walk 3.15 s;
  Ryzen 9 5950X 32 threads — 45.8 ms, 5.07 s; 5950X native is no better (50.5 ms, 5.06 s).

## The one CUDA-shaped step

The canonicaliser is "min over (row perm × col perm) of a packed 256-bit word array": 1.33 M
independent candidates per mask, each a few 16-bit shift/mask/permute ops, no data dependence, 32
bytes in / 32 bytes out. One thread per candidate and a block reduction is the kernel. The walk is
~268 s of canonicalising out of 324 s.

NOT GPU-shaped: orbit BFS (hash set, pointer chase), `sweep` (DD is row-sequential with a growing
ray list), `neighbour` (RREF/null_basis over Frac).

## What the lowering stack has, and where the copying is

- `pipeline/lower.rs`: `Dialect { name, spell }` (Glsl, Blender, Wgsl, Wesl) + `Spellings{scalar,
  vec2, vec4}` + `emit_graph<D: Dialect>` (gpu_header flag, definitions fn) + `Emit` trait, refusal
  kinds Empty/Cyclic/Uncovered/Unsupported/Nullary/UnboundParameter.
- `operators.rs`: `OpSpec{algebra,name,inputs,output,witness}`; `OperationTargets{glsl,wgsl,blender}`
  resolved by signature via `targets_of`; ~40 rows; const claim `the_two_columns_are_filled_together`.
- `ir.rs`: `GlslFn/ShaderNode`, `WgslFn/WgslNode`, `ToShaderNode/ToWgslNode`, inventory collection.
- `gl/mod.rs`: Rust stand-ins (V2..V4, sqrt); `with_dependencies` / `wgsl_with_dependencies`; 52
  `#[glsl]`/`#[wgsl]` bodies; CLI verbs `maph glsl`, `maph wgsl`.
- **The macro side has no dialect abstraction**: `maph-macros/src/glsl.rs` (928 L) and `wgsl.rs`
  (623 L) each carry their own `struct Body` walker; WGSL imports only `calls_marked`, `field_row`,
  `pascal_case`, `signature_row` from GLSL. `ast.rs` (`AstGraph`) is shared but used only by
  `calls_marked`.

## Plan

1. **Dialect-parameterise the macro walker** (`maph-macros/src/shader.rs`): a `Spelling` trait
   (NAME, HAS_WHILE, DEFAULT_CEILING, ty/binop/unop/literal, call rename, local decl, for header,
   signature) with one `Body<S: Spelling>`; Glsl and Wgsl become tables (~60–120 L each), refusal
   messages come from `S::NAME`. Gate: snapshot the emitted text of the 52 bodies before/after —
   must be byte-identical; the refusal tests stay.
2. **Then `#[cuda]` is a `Spelling` impl**, not a copy: type table (`u64 → unsigned long long`...),
   bitwise binops, `__popcll`/`__ffsll`/`__clzll` renames, `__device__` in signature.
3. `ir.rs` CudaFn/CudaNode/ToCudaNode + inventory; `OperationTargets.cuda` column (fill from the
   glsl spelling where they coincide; extend the const claim to three columns); `lower.rs`
   `struct Cuda` Dialect + `impl Emit for Cuda` (CUDA is C-like → the GLSL branch, `Spellings{scalar
   "float", vec2 "float2", vec4 "float4"}`) + `cuda_with_dependencies`; `gl/mod.rs` re-exports and
   helpers; CLI verb `maph cuda --node`.

## Gaps the shader subset has today (independent of the dialect refactor)

- **No bitwise operators**: both `glsl_binop` and `wgsl_binop` accept only `+ - * / % && || == != <
  <= > >=`. No `& | ^ << >>`. The canonicaliser is nothing but those. (Adds to GLSL/WGSL too.)
- **64-bit integers map to `int`**: `glsl_ty` sends `u64/i64/usize/isize` to `int` (32-bit in GLSL).
  CUDA needs `unsigned long long` / `long long` plus popcount / trailing-zeros / leading-zeros
  intrinsic rows.
- **Threads, pointers, reduction**: the stack emits one scalar function ("deliberately a function,
  not a complete shader: the entry point, uniforms and wrapper belong to the host"). A kernel wants
  pointer parameters, `threadIdx.x`-indexed loops, and `__shfl_xor_sync`-style reduction. Keep the
  reduction in a hand-written `__global__` wrapper, as the repo does for entry points.

## Landed (2026-12-16)

- `3fb00452` — the `Spelling` refactor: `maph-macros/src/shader.rs` holds one `Body<S: Spelling>` walker and
  `definition::<S>`; `Glsl` and `Wgsl` are table impls in `glsl.rs` / `wgsl.rs` (928+623 L → 377 shared +
  659 + 373 incl. row plumbing); `tests/shader_snapshot.rs` writes `shader_roots()` + `wgsl_roots()` and the
  before/after diff is byte-identical.
- `#[cuda]` — `maph-macros/src/cuda.rs`: adjusted spelling (u64 → `unsigned long long`, i64 → `long long`,
  u32 → `unsigned int`, V2..V4 → `float2..4`), the **bitwise operators added** (`& | ^ << >>` — only in the
  CUDA table so far), `popcount`/`leading_zeros` renamed to `__popcll`/`__clzll` (and filtered out of the
  dependency list), `atan` → `atan2`, `__device__` on the signature, C-style locals and `for (int …)`.
- `ir.rs`: `CudaFn`/`CudaNode`/`ToCudaNode` + `inventory::collect!(CudaNode)` + `cuda_nodes()`.
- `gl/mod.rs`: re-exports `cuda`, `CudaFn`, `CudaNode`, `ToCudaNode`, `cuda_nodes`; `cuda_with_dependencies`,
  `cuda_roots`; `CudaFn::with_dependencies`.
- `pipeline/lower.rs`: `struct Cuda` impl `Dialect` (spells `targets.cuda`) and `impl Emit for Cuda`
  (`Spellings{scalar "float", vec2 "float2", vec4 "float4"}`, C-like declarations, `cuda_definitions`).
- `operators.rs`: `OperationTargets.cuda: Option<&'static str>` (default `None` in `of`/`spelling`,
  `with_cuda` to fill by hand).
- `tests/cuda.rs`: a `#[cuda]` bit-mangler body (`u64` args, `& | ^ << >>`, `while`) emits
  `__device__ unsigned long long bit_mix(...)`, and a `popcount` call emits `__popcll(x)`.

## Still to do

- Fill `OperationTargets.cuda` per row (or add `#[cuda]` bodies alongside the `#[glsl]`/`#[wgsl]` pairs) so
  `Emit for Cuda` covers the operator table; add a CI/const claim for the third column.
- CLI verb `maph cuda --node` (copy of `maph wgsl --node`).
- `stub`-out the missing CUDA constructs when wanted: pointer/array types, `threadIdx.x`, and a reduction
  helper — for now the kernel wrapper is hand-written around the emitted `__device__` functions.
- add the bitwise operators to the GLSL/WGSL tables as well if desired (snapshot shows nothing uses them).

## The bit mangler is real now (2026-12-16)

`search/facets.rs::mangle_row(w: u64, sigma: u64, p0: u64, p1: u64) -> u64` is the grid canonicaliser's
per-element row move as **masks and shifts only**, marked `#[cuda]` and `const fn`:

- index of a row bit is `value + 4*setting` (two settings of four outcomes, a 16-bit row);
- a value permutation is an 8-bit code per setting (`p >> 2v & 3` is the image of `v`) applied as four masked
  shifts: value `v` occupies positions `{v + 4k}` (low digit) or `{4v + k}` (high digit), moving to `t` is a
  shift by `t - v` or `4(t - v)` (left or right chosen at run time, since `t - v` can be negative);
- the setting swap is the transpose of the 4x4 bit grid: swap index bit 0 with bit 2 and bit 1 with bit 3,
  two masked shift exchanges (`& 0x0A0A`, `d = 3`, then `& 0x00CC`, `d = 6`), derived and checked against the
  table over all 65,536 rows;
- `fibre_permutations` now returns the recipe for every element (`(sigma, p0, p1)`) alongside the 16-entry
  table, and `GridGroup` carries `row_recipes` / `col_recipes`; `canonical_mask_grid` uses the mangler when
  they are there (the (2,4) fibre) and the table bit-walk otherwise.
- Gates: unit tests `search::facets::mangler::the_bit_mangler_agrees_with_the_table` (all 1152 column
  elements x 8 random rows against the table) and `..._is_a_permutation` (weight preserved); the integration
  test `the_grid_canonical_form_agrees_with_the_orbit_walk` still agrees; `tests/cuda.rs` checks the emitted
  `__device__ unsigned long long mangle_row(...)` text.
- Measured (Apple Silicon, plain release): grid canonical over 20 random masks **29.3 ms mean / 30.1 ms max**
  (was 34.3 ms native with the table walk); class walk at (2,3,2,4) **3.11 s** (was 3.57 s).

Next: the `__global__` wrapper (one thread per (row_perm, col_perm) pair, 1.33 M at the target, a
`__shfl_xor_sync` word-wise min-reduction), and making `canonical_grid_const` take the recipes too.

## The kernel source is assembled (2026-12-16, later)

- `search/kernel.rs::grid_canonical_source()` builds the whole `.cu` text: the emitted `#[cuda]` bodies
  (`mangle_row`, `candidate_word`, `candidate_less`) via `gl::cuda_with_dependencies`, the group's tables as
  `__constant__ unsigned short kRowPerm[1152][16]` and `__constant__ unsigned long long kColRecipe[1152][3]`,
  and `__global__ void grid_canonical(const unsigned long long* masks, unsigned long long* out, int count)` —
  one block per mask, one thread per (row permutation, column permutation) pair (1,327,104; twice with the
  transpose pass), the least candidate reduced word by word in `__shared__` memory with `candidate_less`.
  The text passes `clang++ -std=c++17 -fsyntax-only` with CUDA keywords stubbed (`__global__`, `__device__`,
  `__constant__`, `__shared__`, `threadIdx`, `blockIdx`, `blockDim`, `__syncthreads`); there is no GPU or nvcc
  on this machine or on puter, so that is a syntax gate, not a run.
- The two comparison/assembly bodies are `#[cuda]` nodes in `search/facets.rs`:
  `candidate_word<const FIBRE: usize>` (four rows packed at shifts `0, FIBRE, 2*FIBRE, 3*FIBRE`) and
  `candidate_less` (the lexicographic order on four words).
- **Const generics in the shader macro**: a `#[cuda(NAME = 16)]` attribute folds a const generic parameter to
  that literal in the emitted text (`(r1 << 16)`, `(16 << 1)`, `(16 * 3)`); `shader.rs::definition` refuses
  type/lifetime parameters as before and now refuses a const parameter without its value. GLSL/WGSL pass no
  values, so their text is unchanged (snapshot identical). `candidate_less`'s arity is the word count, so
  making IT const-generic wants array types in the subset (`[u64; W]`) — not there yet.
- CLI: `maph cuda [--node NAME] [--report] [--kernel]` (`--kernel` prints the grid kernel source).
- puter: the cap-200,000 walk finished with **34 classes, 1 unresolved** (was 5 at 20k), 488.9 s; the remaining
  hole is the 240-tight-vertex facet of class 2 whose ridge DD passes 200k rays in every order tried
  (`~/maph_walk3.log`). A fresh walk at `PIVOT_CAP=1000000` is running as `~/maph_walk4.log`.

## Metal, and the first GPU run that verified (2026-12-16)

The same walker, a fifth table: `maph-macros/src/metal.rs` (`#[metal]`), MSL spelling — `u64 → ulong`,
`u32 → uint`, `f64` refused (no double in MSL), the bitwise operators, `popcount`/`clz`, plain
`static`-less functions. Rows: `MetalFn`/`MetalNode`/`ToMetalNode` + inventory; `gl::metal_with_dependencies`,
`gl::metal_roots`; `lower::Metal` `Dialect` + `Emit`; `OperationTargets.metal`; CLI `maph metal [--node]
[--report] [--kernel]`. The three grid bodies carry both `#[cuda]` and `#[metal]` (`#[metal(FIBRE = 16)]`).

`search/kernel.rs::grid_canonical_metal_source()` emits `grid.metal`: the emitted bodies, `constant ushort
kRowPerm[1152][16]`, `constant ulong kColRecipe[1152][3]`, and

```metal
kernel void grid_canonical(device const ulong* masks [[buffer(0)]], device ulong* out [[buffer(1)]],
                           constant uint& count [[buffer(2)]],
                           uint mask_index [[threadgroup_position_in_grid]],
                           uint tid [[thread_position_in_threadgroup]],
                           uint tg_size [[threads_per_threadgroup]])
```
one threadgroup per mask, one thread per pair, `threadgroup ulong shared[4][256]` reduction with
`threadgroup_barrier(mem_flags::mem_threadgroup)`.

**Verification** (this Mac, Apple M4 Max, macOS 27.2.1): no Metal toolchain is installed (`xcrun metal` fails),
so MSL is compiled at runtime with `MTLDevice.newLibrary(source:)`; `tools/metal/grid_check.swift` loads
`grid.metal` + `input.bin`, dispatches 96 masks, and compares with the CPU reference. The Rust test
`tests/metal.rs::write_the_metal_check_inputs` (run with `METAL_CHECK_DIR=<dir>`) writes both files from
`canonical_mask_by_grid(2,4,2,4, ..)`:

```
$ swiftc -O tools/metal/grid_check.swift -o grid_check && ./grid_check <dir>
METAL_GRID_OK: 96 masks, GPU and CPU agree
```

One bug found on the way, in the wrapper (both `.cu` and `.metal`): the transpose loop stepped `k < 4` over the
row bits instead of all 16 (`for b in 0..MAPH_FIBRES`) — rows that lost bits made the kernel's answers look
"smaller" than any real candidate. `mangle_row` itself was checked independently on the GPU against a Python
re-derivation (64 random `(w, sigma, p0, p1)`): all 64 agree.

Still open: puter's RTX 3090 + CUDA is unavailable right now, so the `.cu` text has only the clang syntax
check; the CUDA runtime path is untested until that machine is back.

## The Metal kernel against the walk's own masks (2026-12-16)

`METAL_CHECK_MASKS=<file>` makes `write_the_metal_check_inputs` append masks to the check: one per line, four
hex words. Fed the 34 class masks from the walk's checkpoint (`maph_walk3.ckpt.2424`, the `seen` section):

```
METAL_GRID_OK: 130 masks, GPU and CPU agree      (96 random + 34 class masks)
```

and all 34 of them are canonical fixed points (`canonical == mask` on CPU and on GPU), as they must be — the
walk writes representatives.

Throughput (16384 masks, M4 Max, dispatch-only, 3 runs): threadgroup 64 → 1.03 ms/mask (16.8 s), 128 → 1.03,
256 → 1.05, 512 → 1.12 — linear in the count, ~155 GOPS of integer work, so ~8 s for the walk's 7,662 swing
masks against ~224 s on CPU (29.3 ms each).

Not done yet: the walk still canonicalises on the CPU; a `PIVOT_GPU` hook (batch the swing masks, one
dispatch, read back) is the piece that would make this pay in the enumeration itself.

## The GPU in the walk: `METAL_GRID_RUNNER` (2026-12-16)

The batch protocol is `search/kernel.rs`: `encode_masks`/`decode_masks` (a `u32` count then `count` x 4 `u64`
little-endian) and `canonical_masks_metal(masks)`, which writes the request, runs the external runner named by
`METAL_GRID_RUNNER` (arguments: the `.metal` source path, the request, the response), and reads the answers
back — `None` when no runner is named or it fails, so the CPU path is always the fallback. The runner is
`tools/metal/grid_batch.swift` (`swiftc -O grid_batch.swift -o grid_batch`), the same kernel as
`grid_check.swift` without the comparison.

`class_walk_from` batches a class's swings: the neighbours are computed first (CPU), their tight masks
collected, and every canonical form obtained in one dispatch when the scenario is the target's square grid
(2,4,2,4) and a runner is named; otherwise `canonical_mask_slice` per mask as before. GPU and CPU canonical
forms are the same value (both are the least mask over the group), so the checkpoint keys do not change.

Test: `tests/metal.rs::the_metal_batch_runner_agrees_with_the_cpu` (runs when `METAL_GRID_RUNNER` is set;
40 random masks against `canonical_mask_by_grid`).

Measured, same Mac, same test (`class_walk_from_sampled_small_facet`, release, `PIVOT_CAP=20000`):

| run | (2,4,2,4) walk |
|---|---|
| CPU (`canonical_mask_slice` per mask) | 34 classes in **247.0 s** |
| GPU (`METAL_GRID_RUNNER=grid_batch`) | 34 classes in **82.4 s** |

Same 34 classes, same keys. The GPU removed ~165 s (the canonicalisation, ~7,700 swing masks at ~21-29 ms each
on the CPU → 1.03 ms each in batches); the rest of the walk is `tight_mask`/`neighbour`/the DD, which stayed
where it was. Launch overhead is ~0.3 s of MSL compile per class batch.

## The graph's leaves, and the first whole graphs to write (2026-12-16)

`Step` (a graph with named inputs: `cells.rule90`, `heat.diffuse`, `em.advance`) now has `Step::cuda()` and
`Step::metal()` next to `wgsl()`/`glsl()`. The only thing missing for them was the `Graph` vocabulary's
operator spellings in `OperationTargets` (`+`, `*`, `-`), now filled with `with_cuda`/`with_metal` — the leaves
(`var`, `zero`, `one`) were already dialect-free (arguments and literals).

`maph metal --steps` / `maph cuda --steps` walks the step registry, emits each graph for the target, and prints
`ok` or the leaf it refused on, then lists the operator rows with no spelling at all:

```
  cells.rule90       ok      float emitted(float left, float right) {
  heat.diffuse       ok      float emitted(float u, float left, float right, float k) {
  em.advance         ok      float emitted(float here, float next, float previous, float courant) {
metal: 3 step(s) written, 0 with a missing leaf
metal: 29 of 39 operator row(s) with no spelling: compose, act, reverse, norm, normalize, inverse, exp, log,
inner, wedge, sin, powr, gamma, zeta_series, chi, zeta, zeta_prime, compose, act, reverse, norm, normalize,
inverse, gproduct, inner, turn, mul_matrix, mul_vector, scale
```

That list is the work queue: each of those rows is one of the `#[glsl]`/`#[wgsl]` bodies in `crates/maph/src/gl/`
that needs `#[cuda]`/`#[metal]` twins (the same function, the shared walker), then `OperationTargets::of::<O>()`
can carry their `cuda`/`metal` columns instead of hand-filled strings. Tests:
`pipeline::step::tests::a_step_emits_cuda_and_metal` and `every_registered_step_writes_cuda_and_metal`.

## All shader bodies carry four rows; 5 leaves with no spelling (2026-12-16)

Sweep: every `#[glsl(...)]`/`#[wgsl(...)]` body in `crates/maph/src/gl/*.rs` now also carries
`#[cuda(...)]`/`#[metal(...)]` (same args, same body — one walker, one AST). `OperationTargets::of::<O>()` gained
the `ToCudaNode + ToMetalNode` bounds and fills the `cuda`/`metal` columns from the markers; the hand-written
`ToCudaNode`/`ToMetalNode` impls for the hand-marked rows (Complex2/Quaternion families in zeta.rs, quaternion.rs,
projective.rs) were added mirroring the WGSL impls (`root: &CUDA_X`/`&METAL_X`); the imports of `CUDA_*`/`METAL_*`
rows in `gl/bonnet.rs` were filled to match the existing `GLSL_*`/`WGSL_*` lists; and the hand-spelled rows that
share a spelling (`cmul`, `cdiv`, `length`, `normalize`, `dot`, `qconj`, `qmul`) got `with_cuda`/`with_metal` of the
same string. `crates/maph/src/gl/*` rows: **51 MSL bodies, 12 bound to a function** (`maph metal --report`).

`maph metal --steps | cuda --steps`: all three registered steps write for both targets, and the operator table's
bare rows fell from 29 to **5: `wedge`, `turn`, `mul_matrix`, `mul_vector`, `scale`** — those are `None` in every
target (no spelling anywhere yet).

The `glsl`/`wgsl` text is unchanged by the sweep: `tests/shader_snapshot.rs` diff is byte-identical.
Tests: `tests/metal.rs::the_complex_rows_are_leaves_for_cuda_and_metal` (every Complex2/Quaternion row has both
columns; `cgamma`, `zeta_series`, `cmul`, `cdiv`, `clog` present in both modules).

Fixed: `OperationTargets::of::<O>()` spelled `NODE.name` (the node name, `"gamma"`) while the emitted body is
`cgamma` and `_definitions` matches `root.name` — a graph calling a renamed body emitted a call with no definition.
The spelling is now `NODE.root.name` for all four targets; a graph calling gamma emits `cgamma(z)` *and* its
definition (`float2 cgamma(float2 z) …`; test `a_renamed_body_emits_its_own_definition`).

## The sweep code as Metal: the error trail (2026-12-16)

Annotating `sweep_state` / `dot_integers` / `set_bit` in `search/facets.rs` with `#[metal]` + `#[cuda]` — purely a
probe, the annotations are not kept — the walker refuses in this order (each refusal names the construct):

1. **Types.** `i128` (the rays), `&[i128]` (slice params), `&mut [u64; WORDS]`, `&[Vec<Frac>]` — none are in the
   `Spelling::ty` tables (`MSL has no type for this; use f32, i32, u32, i64, u64, bool, V2, V3 or V4`).
2. **Untyped locals.** `let mut total = 0i128;` — `a MSL local needs a type annotation`; the sweep relies on Rust
   inference everywhere (`let dots: Vec<i128> = …` is typed, but `let mut total = 0i128` is not).
3. **Indexing and compound assignment.** `mask[index / 64] |= 1u64 << (index % 64);` — `cannot render this
   expression`; the walker has no `Expr::Index` and no assign-operators (`|=`, `&=`, `+=`).
4. **Iterators and closures.** `for (x, y) in a.iter().zip(b.iter())`, `.chunks_exact(dim).map(|r| …)`,
   `.collect()` — `a MSL loop must be over 0..n` / method calls / closures are all outside the subset.
5. **Exact arithmetic.** `checked_add` / `checked_mul` / `.expect(...)` are methods; and MSL has no 128-bit
   integer at all, so the ray's i128 needs a two-limb emulation or modular residues — a type-table decision, not a
   spelling one (`i128 -> long` would silently truncate; that lie was used only to reach step 2 in the probe).
6. Host-side verbs in `sweep_state` (`Instant::now()`, `std::env`, `assert!`, `Vec` growth) are not kernel code by
   construction; the kernel-shaped part is the pair loop (`dot_integers` + the sign partition + the combine).

So the next real step for a GPU DD is a sub-walker-type decision first (rays as `[u64; 2]` limbs or `u32` residues
mod primes; a `sample` of a fixed-cap ray array with a length argument, the shape the const DD already proposed),
then the small subset additions (index, compound assign, `for i in 0..n` over a counter with an array), and only
then the three kernels.

## Arrays, indexing, compound assignment (2026-12-16)

The walker learned the constructs the const-fn algorithms use: fixed-size array parameters (`[T; N]` and the
folded const parameter form `[T; SIZE]`), array locals as repeats (`[0u64; N]`), indexing in expressions and on
the left of `=`, compound assignment (`+=  -=  *=  /=  %=  &=  |=  ^=  <<=  >>=`), and untyped locals when the
initialiser is a suffixed literal (`let mut total = 0i64` → `long total = 0`). `Spelling` gained `parameter`
(`ty name` vs WGSL's `name: ty`), `array_parameter`, `local_array`, and `signature` now takes ready parameter
declarations.

Validated by a real existing const fn, `analysis/moment.rs::second_moment<const SIZE>` (`#[metal(SIZE = 3)]`,
`#[cuda(SIZE = 3)]`) and `total`:

```metal
long second_moment(long family[3]) {
    long total = 0;
    ulong index = 0;
    while ((index < 3)) {
        total += (family[index] * family[index]);
        index += 1;
    }
    return total;
}
```

ran on the M4 Max GPU: `second_moment(1,2,3) = 14`, `total = 6`. Test:
`tests/metal.rs::a_const_fn_over_an_array_emits_for_metal_and_cuda`. GLSL/WGSL snapshot byte-identical;
478 lib tests pass.

Still refused, in the sweep's way: `assert!` in a body (`count_at_least` was left unannotated for that),
`i128` (no 128-bit integer in MSL — the type-table decision), slices (`&[i128]`, `&mut [u64; N]`), iterators
(`.iter().zip`, `.chunks_exact`), closures, and method intrinsics (`checked_mul`, `.expect`).

## i128 on the GPU: both representations, benchmarked (2026-12-16)

The choice the sweep forces: exact 128-bit integers on a GPU that has none.

- **two-limb**: an i128 as `(u64 lo, u64 hi)` two's complement; a product is `lo = a.lo*b.lo`,
  `hi = mulhi64(a.lo,b.lo) + a.lo*b.hi + a.hi*b.lo` with `mulhi64` built from four 32-bit multiplies;
  accumulate with a carry check. One thread per (row, ray): 49 products, sign returned directly.
- **residues mod primes**: four 31-bit primes (2^31−1 and neighbours) so a product < 2^62 fits a `u64`;
  each 128-bit entry reduces via `hi·2^64 + lo` (two u64 muls), with the two's-complement correction
  `−2^128 mod p` when `hi` has the top bit set; the dot accumulates per prime.

`tools/metal/imul_bench.metal` + `imul_bench.swift` (run `swiftc -O imul_bench.swift -o imul_bench && ./imul_bench <dir>`):
65536 dots of dim 49 over random `|x| ≤ 10^6` entries, both verified against a Swift Int64 reference
(signs and all four residues) for 64 dots:

| representation | time | per dot | entry throughput |
|---|---|---|---|
| two-limb i128 | 0.284 ms | 4.33 ns | 11.3 G entries/s |
| 4 primes (31-bit) | 1.815 ms | 27.7 ns | 1.8 G entries/s |

The limb form is **6.4× faster** and gives the exact sign with no reconstruction; matrix (c) — the residues
only say what the value is mod each prime, and deciding the *sign* of a dot from residues needs CRT, i.e. a
128-bit reconstruction, which is the limb form again. So: **limbs**. (The residue form keeps a place only if a
kernel needs modular arithmetic anyway — the normalise/dedupe step could hash mod primes.)

## The dot/sign kernel from Rust on the GPU (2026-12-16)

`crates/maph/src/number/limbs.rs`: `mul_hi(a, b)` (high half of a 64×64 product, four 32-bit multiplies) and
`dot_sign<const DIM: usize>(row_lo, row_hi, ray_lo, ray_hi) -> i32` — both plain Rust const fns carrying
`#[cuda]` / `#[metal]` (`#[cuda(DIM = 49)]  #[metal(DIM = 49)]` folds the ray length into the emitted text).
The walker emitted both **with no refusals**: no new type-table entries were needed, because the limb form *is*
u64 arithmetic, not a new type. Emitted MSL (48 lines including `mul_hi`):

```metal
int dot_sign(ulong row_lo[49], ulong row_hi[49], ulong ray_lo[49], ulong ray_hi[49]) {
    ulong sum_lo = 0;
    ulong sum_hi = 0;
    ulong i = 0;
    while ((i < 49)) { … sum_hi += p_hi; sum_lo = next; i += 1; }
    if ((((sum_hi >> 63)) != 0)) { return (-1); }
    …
}
```

`tools/metal/limbs_check.swift <path-to-maph>` runs the *emitted* text (prepending the includes and a 6-line
dispatch wrapper; the wrapper passes pointers into the ray buffer, no copy):

- `LIMBS_OK` — signs on the GPU match the exact `i64` reference for 64 random dots.
- **GPU 7.55 ns per 49-dim dot** (65536 dots, one thread each) vs **CPU 48.9 ns** for the same Rust const fn
  (`tests/limbs.rs::the_cpu_limb_dot_is_the_baseline`) — **6.5×**. (The hand-written version from the
  representation benchmark was 4.3–5.7 ns; the gap is the emitted loop's four indexed array parameters.)
  With the wrapper copying into local arrays per thread instead of passing pointers it was 14.0 ns.

`tests/limbs.rs`: `mul_hi` is the high half over 250 random u64 pairs (+ the `u64::MAX` case), `dot_sign` is
the exact sign over 500 random rows/rays (plus the zero ray), the CUDA/MSL signatures are as above.
Still to do for the DD: slice parameters (`&mut [u64; N]`) and the pair-combine kernel; the sign partition
(`dot_sign` on every row) is the piece now on the GPU.

## The partition step: `row_signs` — one thread per row (2026-12-16)

`number/limbs.rs::row_signs<const DIM, const RAYS>(row_lo: &[u64; DIM], row_hi, ray_lo: &[u64], ray_hi,
out: &mut [i64])`: the DD's sign partition for one row against a whole ridge set of `RAYS` rays stored flat
(ray `j` occupies `[j·DIM, (j+1)·DIM)`), `#[metal(DIM = 49, RAYS = 128)]`.

The flat buffers are **slices**, not `[u64; RAYS * DIM]`: stable Rust forbids a const expression on generic
parameters in a signature (`generic_const_exprs` is nightly), and the emitted C does not need the product —
an array parameter decays to a pointer, so the length in its brackets is decoration. Slices emit as pointers
and the loop bounds use the folded `DIM` and `RAYS`; only a *local* array needs a real number, and those are
fixed literal sizes. (Shape-typing the product in Rust — a `Mul<RAYS, DIM>` wrapper unpacked by the emitter —
would buy nothing for parameters and cannot store the data itself on stable Rust either.) The walker learned
a reference-to-array parameter (`&[T; N]`), a slice parameter (`&[T]` → `T* name`), and folded arithmetic
array lengths. Emitted:

```metal
void row_signs(ulong row_lo[49], ulong row_hi[49], ulong* ray_lo, ulong* ray_hi, long* out) {
    ulong j = 0;
    while ((j < 128)) { … ulong b_lo = ray_lo[((j * 49) + i)]; … out[j] = 1; … j += 1; }
}
```

`tools/metal/row_signs_check.swift <path-to-maph>` runs it as a kernel (one thread per row, `out + t·128`):
**`ROW_SIGNS_OK`** (first 8 rows × 128 rays vs the exact CPU sign), and with 8192 rows:

**2.065 ms for 8192 rows × 128 rays = 1,048,576 dots → 1.97 ns per dot** (CPU 48.9 ns → **25×**). With only
512 rows it was 25 ns/dot because 512 threads do not fill the GPU — the shape matters more than the code.

## The beano shape: rays at `(j << 6) | i` — no product anywhere (2026-12-16)

A ray set is not a `[u64; RAYS * DIM]`; it is the bit-join of its two shapes. Ray `j`, entry `i` lives at
`(j << LOG) | i` (`LOG = 6`, 64 slots per ray, `DIM = 49` ≤ 64), so 128 rays occupy `128 << 6 = 8192` slots and
nothing multiplies two lengths — the index is a shift and an or, in Rust and in the emitted MSL alike:

```metal
void row_signs(ulong row_lo[49], ulong row_hi[49], ulong* ray_lo, ulong* ray_hi, long* out) {
    …
    ulong b_lo = ray_lo[(((j << 6)) | i)];
```

Why the tower rather than a product: it is the only route that works in *both* places. On the Rust side,
stable forbids a generic const expression in an array length even through the type-level tower — probed:
const parameters in `<Mul<A, B> as Count>::N` are refused (`generic parameters may not be used in const
operations`), and type-level numbers (`Nat` trait with `Twice`/`TwicePlusOne` markers, `Product<A, B>` with
`const N = A::N * B::N`) are refused the same way (`type parameters may not be used in const
expressions`) — that wall is why the parameter is a slice. The beano needs no length in a type at all: the
shape is the pair of bit widths, and the buffer's size is `1 << (ray_bits + dim_bits)`.

Cost, measured (`/tmp/beano_bench.swift`, both variants on the same 8192 rows × 128 rays):
`j * 49 + i` 1.72 ns/dot (6272 slots) vs `(j << 6) | i` 1.73 ns/dot (8192 slots) — the address arithmetic is
not the bottleneck, so the beano form is free and buys a 30 % padding in exchange for alignment. That padding
is likely what the GPU wants anyway: power-of-two strides keep the rows aligned to sector boundaries (the
same reason Morton/Z-order and shared-memory padding keep showing up). Verified on the GPU with the beano
layout: `ROW_SIGNS_OK`, 1.84 ns/dot at 8192 × 128 (`tools/metal/row_signs_check.swift`).

## The combine: the contraction `i_a(p ∧ q)` on the GPU (2026-12-16)

The DD's combine is exterior algebra: `(a·p) q − (a·q) p = i_a(p ∧ q)`, the contraction of the bivector `p ∧ q`
with the row `a`. Emitted from Rust in `number/limbs.rs`, no new type or table entry:

- `row_dots<DIM, RAYS, LOG>(row_lo, row_hi: &[u64; DIM], ray_lo, ray_hi: &[u64], out_lo, out_hi: &mut [u64])`
  — the same beano-indexed loop as `row_signs`, writing the **limb pairs of the dot values** (the magnitudes
  the combine needs, not just the signs).
- `combine_rays<DIM>(dp_lo, dp_hi, q_lo, q_hi: &[u64; DIM], dq_lo, dq_hi, p_lo, p_hi: &[u64; DIM], out_lo,
  out_hi: &mut [u64; DIM])` — per entry: `left = dp·q[k]`, `right = dq·p[k]` (low 128 bits of a 128×128
  product: `lo = a·b`, `hi = mul_hi(a, b) + a·b_hi + a_hi·b`), then the two's-complement difference with the
  borrow out of the low limb (`if left_lo < right_lo { hi -= 1 }`).

```metal
void combine_rays(ulong dp_lo, ulong dp_hi, ulong q_lo[49], ulong q_hi[49], ulong dq_lo, ulong dq_hi,
                  ulong p_lo[49], ulong p_hi[49], ulong out_lo[49], ulong out_hi[49])
```

Verified: `tests/limbs.rs::combine_rays_is_the_contraction` (64 random `(p, q, dp, dq)` vs exact `i128`,
both signs of the difference, so the borrow path is taken), `row_dots_are_the_exact_two_limb_dots` (128 rays
against exact `i128` dots), and on the M4 Max: `tools/metal/combine_check.swift <path-to-maph>` →
**`COMBINE_OK`** (4096 contractions of dim 49 vs Swift integer arithmetic) at **57.6 ns per contraction**
(4096 threads, one per contraction). Still to add for the DD kernel proper: the gcd normalisation of the fresh
ray and the adjacency/pair enumeration itself (the witnesses).

## The gcd of the fresh ray, in limbs (2026-12-16)

`number/limbs.rs` gained the normalisation step's arithmetic: `less128` (two-limb compare), `gcd128(a_lo,
a_hi, b_lo, b_hi, out: &mut [u64; 2])` — Stein's binary gcd over the limbs (strip the twos the two *share*
into a shift count, strip twos from the difference uncounted, subtract the smaller, shift the count back at
the end). Two bugs on the way: counting every stripped two (the result came out ×2^69) and subtracting after
the twos had made the two equal (the difference went to zero and the strip loop spun forever — `x <= y` must
be checked *after* the strip, not only at the top of the loop).

Emitted as `void gcd128(ulong a_lo, ulong a_hi, ulong b_lo, ulong b_hi, ulong out[2])` (the out param is a
`&mut [u64; 2]` pointer), verified:
- `tests/limbs.rs::gcd128_is_the_gcd_of_two_limb_values` — 200 random two-limb pairs against Euclid over
  `u128`, plus zeros, equal values and powers of two (the shift path);
- `tools/metal/gcd_check.swift <path-to-maph>` — `GCD_OK` on 4096 GPU pairs.

Still to write: the per-entry division by the gcd (long division of a 128-bit entry by the two-limb gcd) and
wiring `row_signs` / `row_dots` / `combine_rays` / `gcd128` into one per-pair kernel for the walk.

## The divide: 128 ÷ 128 in limbs (2026-12-16)

The last piece of "gcd normalise": `number/limbs.rs` gained `divide128(n_lo, n_hi, d_lo, d_hi, out: &mut [u64; 2])`
— long division one bit at a time (shift the remainder left, bring down bit `k` of `n`, subtract the
divisor when it fits) — and `divide_ray<DIM>(d_lo, d_hi, lo: &mut [u64; DIM], hi: &mut [u64; DIM])`, which
divides all 49 signed entries in place: take off the sign, `divide128` on the magnitude, put the sign back.
The long division is written inline in `divide_ray` because a local array cannot be passed by `&mut` in the
walker subset (that's the same refusal `&mut q` hit).

Emitted: `void divide128(ulong n_lo, ulong n_hi, ulong d_lo, ulong d_hi, ulong out[2])`,
`void divide_ray(ulong d_lo, ulong d_hi, ulong lo[49], ulong hi[49])`.

Verified: `tests/limbs.rs::divide128_is_the_unsigned_quotient` (200 random two-limb pairs + zeros, powers
of two, divisor > dividend, `u128::MAX/3`), `divide_ray_is_the_signed_division` (20 random rays × gcd =
exact `i128` division), plus the emitted signatures. 14 limb tests pass.

Now all five arithmetic pieces of the DD exist as emitted kernels: `row_signs`, `row_dots`, `combine_rays`,
`gcd128`, `divide128`/`divide_ray`. Remaining: the per-pair kernel that chains them and the wiring of
`sweep_state` to call it (plus the adjacency/dedupe pass), and a GPU-side check of divide/gcd together.

## One command for the emitted Metal checks (2026-12-16)

`tools/metal/run_checks.sh <path-to-maph>` builds and runs every on-device check of the emitted arithmetic:
`limbs_check` (dot_sign), `row_signs_check`, `combine_check`, `gcd_check`, `divide_check` (new: `divide_ray`
on 1024 threads × 49 entries vs Swift division). Prints one line per kernel; all five green:
LIMBS_OK · ROW_SIGNS_OK · COMBINE_OK · GCD_OK · DIVIDE_OK.
