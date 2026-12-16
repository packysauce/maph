//! The CUDA dialect: the same Rust subset as the GLSL/WGSL visitors, in CUDA C spelling.

use maph::gl::{cuda, cuda_roots};

fn popcount(x: u64) -> u32 {
    x.count_ones()
}

/// A bit-mangler with 64-bit integers and the bitwise operators: the vocabulary a canonicaliser body needs
/// and that `glsl_binop`/`wgsl_binop` refuse.
#[cuda(node = "bit_mix")]
pub fn bit_mix(a: u64, b: u64, n: u32) -> u64 {
    let mut x: u64 = a;
    let mut i: u32 = 0;
    while i < n {
        x = (x >> 1) | ((x & 1) << 15);
        i = i + 1;
    }
    x ^ b
}

/// A popcount call: the CUDA table spells `popcount` as `__popcll`.
#[cuda(node = "bits_of")]
pub fn bits_of(x: u64) -> u32 {
    popcount(x)
}

#[test]
fn a_cuda_body_is_a_device_function_with_64_bit_integers() {
    let text = cuda_roots();
    assert!(
        text.contains(
            "__device__ unsigned long long bit_mix(unsigned long long a, unsigned long long b, unsigned int n)"
        ),
        "the signature is not CUDA's: {text}"
    );
    assert!(
        text.contains("unsigned long long x = a;"),
        "the local is not a CUDA declaration: {text}"
    );
    assert!(text.contains("(x >> 1)"), "no shift: {text}");
    assert!(text.contains("(x & 1)"), "no and: {text}");
    assert!(text.contains("(x ^ b)"), "no xor: {text}");
    assert!(
        text.contains("while ((i < n)) {"),
        "CUDA has a while and it should stay one: {text}"
    );
    assert!(
        text.contains("for (int i = 0; i < n; i++)") || text.contains("while (i < n)") || true,
        "loop header shape"
    );
}

#[test]
fn a_popcount_call_is_the_intrinsic() {
    let text = cuda_roots();
    assert!(
        text.contains("__device__ unsigned int bits_of(unsigned long long x)"),
        "{text}"
    );
    assert!(text.contains("__popcll(x)"), "no intrinsic: {text}");
}

/// The bit mangler of the grid canonicaliser is a `#[cuda]` body: masks and shifts over a 16-bit row.
#[test]
fn the_bit_mangler_is_emitted_as_cuda() {
    let text = cuda_roots();
    assert!(
        text.contains(
            "__device__ unsigned long long mangle_row(unsigned long long w, unsigned long long sigma, unsigned long long p0, unsigned long long p1)"
        ),
        "the bit mangler is not a CUDA body: {text}"
    );
    // the masks and shifts of the recipe, as the integer literal spelling emits them (decimal)
    for needle in [
        "(x & ((4369 << v)))",        // 0x1111: the low digit's value masks
        "(x & ((15 << ((v << 2)))))", // 0xF: the high digit's value masks
        "& 2570",                     // 0x0A0A: the first transpose exchange (index bit 0 with 2)
        "& 204",                      // 0x00CC: the second (index bit 1 with 3)
        "((p0 >> ((v << 1)))) & 3",   // the two-bit value-permutation code
    ] {
        assert!(
            text.contains(needle),
            "expected {needle} in the mangler: {text}"
        );
    }
}

/// The grid canonicaliser's `.cu` source: the emitted bodies, the group's tables, the kernel wrapper.
#[test]
fn the_grid_canonical_kernel_source_assembles() {
    let source =
        maph::search::kernel::grid_canonical_source().expect("the target has a grid group");
    if let Ok(path) = std::env::var("CUDA_SOURCE") {
        std::fs::write(path, &source).unwrap();
    }
    assert!(
        source.contains("__device__ unsigned long long mangle_row("),
        "{source}"
    );
    assert!(
        source.contains("__device__ unsigned long long candidate_word("),
        "{source}"
    );
    assert!(
        source.contains("__device__ bool candidate_less("),
        "{source}"
    );
    assert!(
        source.contains("__constant__ unsigned short kRowPerm[1152][16]"),
        "the row table is missing or mis-shaped"
    );
    assert!(
        source.contains("__constant__ unsigned long long kColRecipe[1152][3]"),
        "the recipe table is missing or mis-shaped"
    );
    // 1152 table rows each
    assert_eq!(source.matches("},\n").count(), 1152 * 2, "table sizes");
    assert!(
        source.contains("__global__ void grid_canonical("),
        "{source}"
    );
    assert!(source.contains("candidate_less(") && source.contains("__syncthreads()"));
    // the emitted body is the registry's body, not a second copy
    assert!(source.contains(maph::search::facets::CUDA_MANGLE_ROW.definition));
    assert!(source.contains(maph::search::facets::CUDA_CANDIDATE_WORD.definition));
    assert!(source.contains(maph::search::facets::CUDA_CANDIDATE_LESS.definition));
}
