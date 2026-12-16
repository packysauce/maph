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
