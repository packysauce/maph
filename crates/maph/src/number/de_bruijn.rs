//! The de Bruijn graph and the shift register: the tapeworm's window on the tape.
//!
//! The balanced Bell scenario `(s_a, q, s_b, q)` has `q^(s_a + s_b)` deterministic behaviours: a behaviour is a
//! vector of `s_a + s_b` answers, each in `Z/q` — the answer function, one outcome per setting. For `(2, 4, 2, 4)`
//! that is `4^4 = 256` words over a four-letter alphabet, the vertex set of the de Bruijn graph `B(4, 4)`.
//!
//! A length-`N` word is exactly a window of `N` consecutive tape letters; the tapeworm advances by dropping the
//! oldest (most significant) digit and appending a new one as the newest (least significant) digit:
//!
//! ```text
//!   successor(w, c) = (w mod K^(N-1)) * K + c          K = the alphabet size, N = the window length
//!   B(K, N):  K^N vertices, K^(N+1) edges, every vertex out-degree K and in-degree K
//! ```
//!
//! In the crate's vertex index `v = fa * q^(s_b) + fb` with `fa = a_0 + q a_1 + ...` and `fb = b_0 + q b_1 + ...`
//! (setting 0 is the least significant digit of each party's index), the base-`q` digits of `v` read most
//! significant first as `(a_{s_a-1}, ..., a_0, b_{s_b-1}, ..., b_0)` — the answer vector in reverse setting order.
//! For `(2, 4, 2, 4)` the 8-bit index is the four-letter word `a1 a0 b1 b0` over `Z/4`, and the successor is a
//! two-bit cyclic shift of the bits: `successor(w, c) = ((w << 2) | c) & 0xFF`.
//!
//! # The read operator
//!
//! For a function `f : Z/q^N -> Z` (a mask is the case `f in {0, 1}`) the one-letter read is
//!
//! ```text
//!   (A f)(w) = sum over c < K of f(successor(w, c))     the number of lit one-letter continuations of w
//! ```
//!
//! `A f` ignores the oldest digit of `w`; `A^m f` ignores the oldest `m` digits; and `A^N f = (sum f) * 1` is the
//! constant function — the adjacency matrix `A` of `B(K, N)` satisfies `A^N = J`, the all-ones matrix. The spectrum
//! is therefore one eigenvalue `K` (on the constant functions) and `K^N - 1` zeros. The window is forgotten in `N`
//! reads: every step is a marginal, the whole chain is the reading-frame hierarchy.
//!
//! Search terms: de Bruijn graph, shift register, sliding window, tapeworm, answer function, Bell scenario,
//! marginal, read operator, Eulerian cycle, BEST theorem.
//!
//! ```
//! use maph::de_bruijn::{digit, successor, vertices};
//!
//! // B(4, 4): 256 four-letter words, the (2,4,2,4) behaviour space.
//! assert_eq!(vertices::<4, 4>(), 256);
//! // word 0b0100_0000 = digits a0=1, a1=0, b0=0, b1=0 (newest digit first: digit 0 is b1 = 0)
//! let w = 0b0100_0000usize;
//! assert_eq!((digit::<4>(w, 0), digit::<4>(w, 3)), (0, 1));
//! // drop the oldest digit (1) and append letter 2: 0000_0010
//! assert_eq!(successor::<4, 4>(w, 2), 0b0000_0010);
//! ```
//!
//! ```
//! use maph::de_bruijn::{read_step, successor};
//!
//! // B(2, 2): four 2-bit words. f = 1 exactly on word 0 and word 1.
//! let f = [1u32, 1, 0, 0];
//! let mut a = [0u32; 4];
//! read_step::<2, 2>(&f, &mut a);
//! // (A f)(w) = f(successor(w, 0)) + f(successor(w, 1)): only the suffix (newest bit) matters.
//! assert_eq!(a[0], 2); // suffix 0 -> successors 0 and 1, both lit
//! assert_eq!(a[1], 0); // suffix 1 -> successors 2 and 3, neither lit
//! let mut b = [0u32; 4];
//! read_step::<2, 2>(&a, &mut b);
//! assert_eq!(b, [2, 2, 2, 2]); // A^2 f = sum(f) * 1 in N = 2 reads
//! ```
//!
//! ```
//! use maph::de_bruijn::TheDeBruijnReadForgetsTheWindow;
//!
//! let _ = TheDeBruijnReadForgetsTheWindow::witness();
//! ```

use maph_macros::maph;

// the no_std build has no prelude Vec; the crate's shrink-to-core rule is
// what the `core only` gate enforces (main has been red on this since #255)
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// Small integer power, `base^exp`.
pub const fn power(base: usize, exp: usize) -> usize {
    let mut out = 1usize;
    let mut i = 0usize;
    while i < exp {
        out *= base;
        i += 1;
    }
    out
}

/// The de Bruijn graph's vertex count `K^N`: the words of length `N` over a `K`-letter alphabet.
pub const fn vertices<const K: usize, const N: usize>() -> usize {
    power(K, N)
}

/// The `i`-th base-`K` digit of a word, counting from the newest (least significant) digit at `i = 0`.
///
/// ```
/// use maph::de_bruijn::digit;
///
/// // 255 is the word with every base-4 digit equal to 3
/// assert_eq!(digit::<4>(255, 0), 3);
/// assert_eq!(digit::<4>(255, 3), 3);
/// // 6 = 1*4 + 2: newest digit 2, next digit 1
/// assert_eq!((digit::<4>(6, 0), digit::<4>(6, 1)), (2, 1));
/// ```
pub const fn digit<const K: usize>(word: usize, i: usize) -> usize {
    let mut w = word;
    let mut k = 0usize;
    while k < i {
        w /= K;
        k += 1;
    }
    w % K
}

/// Build a base-`K` word from its digits, newest first (`digits[0]` is the least significant).
///
/// ```
/// use maph::de_bruijn::word_of_digits;
///
/// // newest-first digits (2, 1) give 2 + 1*4 = 6
/// assert_eq!(word_of_digits::<4, 2>(&[2, 1]), 6);
/// ```
pub const fn word_of_digits<const K: usize, const N: usize>(digits: &[usize; N]) -> usize {
    let mut w = 0usize;
    let mut i = N;
    while i > 0 {
        i -= 1;
        w = w * K + digits[i];
    }
    w
}

/// The suffix kept by one shift: the word with its oldest (most significant) digit dropped.
///
/// ```
/// use maph::de_bruijn::suffix;
///
/// // B(4, 4): keep the three newest base-4 digits, so the value is w mod 4^3 = 64
/// assert_eq!(suffix::<4, 4>(0b0100_0001), 0b00_0001);
/// ```
pub const fn suffix<const K: usize, const N: usize>(word: usize) -> usize {
    word % power(K, N - 1)
}

/// The de Bruijn successor: drop the oldest digit and append `letter` as the newest.
///
/// ```
/// use maph::de_bruijn::successor;
///
/// let w = 0b01_01_10_11; // base-4 word 1 1 2 3
/// assert_eq!(successor::<4, 4>(w, 0), 0b01_10_11_00); // 1 2 3 0
/// ```
pub const fn successor<const K: usize, const N: usize>(word: usize, letter: usize) -> usize {
    assert!(letter < K, "the appended letter is out of the alphabet");
    assert!(word < power(K, N), "the word index is out of range");
    suffix::<K, N>(word) * K + letter
}

/// A predecessor of `word`: the word formed by putting `letter` before the word's oldest digit and dropping its
/// newest digit.
///
/// ```
/// use maph::de_bruijn::{predecessor, successor};
///
/// let w = 6usize; // newest-first digits (2, 1): 1 is the older digit
/// let p = predecessor::<4, 2>(w, 3);
/// assert_eq!(p, 13); // digits newest-first (1, 3): 3 is oldest, 1 is newest
/// assert_eq!(successor::<4, 2>(p, 2), w);
/// ```
pub const fn predecessor<const K: usize, const N: usize>(word: usize, letter: usize) -> usize {
    assert!(letter < K, "the prepended letter is out of the alphabet");
    letter * power(K, N - 1) + word / K
}

/// The one-letter read operator `(A f)(w) = sum over letters c of f(successor(w, c))` on vertex functions.
///
/// `f` and `out` are functions on the `K^N` words (a `0/1` mask is the arithmetic case). `out[w]` counts the lit
/// one-letter continuations of `w`, so it depends only on the last `N - 1` digits of `w`.
///
/// ```
/// use maph::de_bruijn::read_step;
///
/// let f = [0u32, 0, 1, 1, 1, 0, 0, 0]; // B(2, 3), eight 3-bit words
/// let mut a = [0u32; 8];
/// read_step::<2, 3>(&f, &mut a);
/// // A f(w) sums f over w's two successors: w's oldest bit is forgotten.
/// assert_eq!(a[0], f[0] + f[1]);
/// assert_eq!(a[0], a[4]); // 000 and 100 share the suffix 00
/// let mut b = [0u32; 8];
/// let mut c = [0u32; 8];
/// read_step::<2, 3>(&a, &mut b);
/// read_step::<2, 3>(&b, &mut c);
/// assert_eq!(c, [3; 8]); // A^3 f = (sum f) * 1: the window is gone in N = 3 reads
/// ```
pub fn read_step<const K: usize, const N: usize>(f: &[u32], out: &mut [u32]) {
    let v = power(K, N);
    assert!(
        f.len() == v && out.len() == v,
        "the function lives on B(K, N)"
    );
    let keep = power(K, N - 1);
    for (w, slot) in out.iter_mut().enumerate() {
        let base = (w % keep) * K;
        let mut total = 0u32;
        let mut c = 0usize;
        while c < K {
            total += f[base + c];
            c += 1;
        }
        *slot = total;
    }
}

/// Apply the one-letter read `steps` times to a function on `B(K, N)`, writing the result into `out`.
///
/// ```
/// use maph::de_bruijn::read_iterated;
///
/// let f = [1u32, 0, 0, 1]; // B(2, 2), sum 2
/// let mut out = [0u32; 4];
/// read_iterated::<2, 2>(&f, 2, &mut out);
/// assert_eq!(out, [2; 4]); // two reads forget both digits
/// ```
pub fn read_iterated<const K: usize, const N: usize>(f: &[u32], steps: usize, out: &mut [u32]) {
    let v = power(K, N);
    assert!(
        v <= MAX_VERTICES,
        "the fixed stack buffer is too small for B(K, N)"
    );
    assert!(
        f.len() == v && out.len() == v,
        "the function lives on B(K, N)"
    );
    let mut a = [0u32; MAX_VERTICES];
    let mut b = [0u32; MAX_VERTICES];
    a[..v].copy_from_slice(f);
    let mut in_a = true;
    for _ in 0..steps {
        if in_a {
            read_step::<K, N>(&a[..v], &mut b[..v]);
        } else {
            read_step::<K, N>(&b[..v], &mut a[..v]);
        }
        in_a = !in_a;
    }
    if in_a {
        out.copy_from_slice(&a[..v]);
    } else {
        out.copy_from_slice(&b[..v]);
    }
}

/// A fixed buffer bound for [`read_iterated`]'s stack workspace: `B(4, 4)` is 256 words, `B(5, 4)` is 625.
pub const MAX_VERTICES: usize = 1024;

/// The tape: the `K^N` length-`N` words in cyclic shift order.
///
/// This is the de Bruijn sequence of order `N` over `Z/K`, read as words
/// instead of letters: position `i` holds one word, every word appears
/// exactly once, and consecutive positions are shift-related — word `i+1`
/// drops word `i`'s oldest digit and appends one new letter, so the two
/// share `N - 1` letters and the cycle closes (`N - 1` letters also shared
/// between the last word and the first). Computed as an Eulerian circuit
/// of `B(K, N - 1)` — its edges *are* the length-`N` words — by
/// Hierholzer's algorithm from word 0, always taking the smallest untried
/// letter, so the order is deterministic.
///
/// ```rust
/// use maph::de_bruijn::de_bruijn_sequence;
///
/// // B(4, 4): the (2,4,2,4) behaviour space as a tape — 256 four-letter
/// // words, each once, consecutive words sharing three letters.
/// let tape = de_bruijn_sequence::<4, 4>();
/// assert_eq!(tape.len(), 256);
/// let mut seen = [false; 256];
/// for &w in &tape {
///     seen[w as usize] = true;
/// }
/// assert!(seen.iter().all(|&s| s), "every word appears exactly once");
/// for pair in tape.windows(2) {
///     // the shift law: drop the oldest two bits, append a new letter
///     assert_eq!(pair[1] >> 2, pair[0] & 0x3f);
/// }
/// // the cycle closes on the same law
/// assert_eq!(tape[0] >> 2, tape[255] & 0x3f);
///
/// // B(2, 1): two one-letter words, the trivial tape.
/// assert_eq!(de_bruijn_sequence::<2, 1>(), vec![0, 1]);
/// ```
pub fn de_bruijn_sequence<const K: usize, const N: usize>() -> Vec<u16> {
    assert!(N >= 1, "a tape window holds at least one letter");
    if N == 1 {
        return (0..K as u16).collect();
    }
    circuit_words(K, N - 1)
}

/// The tape's edge walk at runtime dimensions: an Eulerian circuit of
/// `B(K, M)` (the length-`M` words), read as the length-`M + 1` edge words
/// — the de Bruijn sequence of order `M + 1`. Hierholzer's algorithm from
/// word 0, always the smallest untried letter, so the order is
/// deterministic.
///
/// Public so the perfect-map constructors can reach the runtime engine:
/// stable Rust takes bare const parameters as generic const args but
/// rejects expressions like `1 << N`, while runtime arguments take any
/// expression the shape traits carry.
pub fn circuit_words(k: usize, m: usize) -> Vec<u16> {
    assert!(m >= 1, "the circuit's words hold at least one letter");
    let circuit_words = power(k, m);
    assert!(
        circuit_words <= MAX_VERTICES,
        "the fixed stack buffer is too small for B({k}, {m})"
    );
    let shift_out = power(k, m - 1); // the digits the successor keeps
    let mut next_letter = [0u8; MAX_VERTICES];
    let mut stack: Vec<u16> = Vec::with_capacity(circuit_words * k + 1);
    let mut circuit: Vec<u16> = Vec::with_capacity(circuit_words + 1);
    stack.push(0u16);
    while let Some(&w) = stack.last() {
        let w = w as usize;
        let letter = next_letter[w];
        if (letter as usize) < k {
            next_letter[w] = letter + 1;
            stack.push(((w % shift_out) * k + letter as usize) as u16);
        } else {
            circuit.push(stack.pop().expect("the walk's stack is not empty"));
        }
    }
    circuit.reverse();
    debug_assert!(
        circuit.len() == circuit_words * k + 1 && circuit.first() == circuit.last(),
        "the Eulerian circuit closes on its starting word"
    );
    // The edges, in circuit order: the edge out of `u` that arrives at `v`
    // appends `v`'s newest letter, so the edge's word is `u * k + v % k` —
    // the length-`M + 1` window that begins with `u`'s letters.
    circuit
        .windows(2)
        .map(|pair| (pair[0] as usize * k + pair[1] as usize % k) as u16)
        .collect()
}

/// **The de Bruijn read forgets the window in `N` steps.**
///
/// On `B(K, N)`, applying the one-letter read `A` to any function `f : Z/K^N -> Z`:
///
/// * after `m` reads (`1 <= m <= N`) the result depends only on the last `N - m` base-`K` digits of the word
///   (the `m` oldest digits are gone), and
/// * after `N` reads the result is the constant function `f -> sum(f)` — the adjacency matrix satisfies `A^N = J`,
///   the all-ones matrix, so the spectrum is `{K}` once and `0` with multiplicity `N - 1` on `B(K, N)`.
///
/// Checked here by full enumeration on `B(2, 3)` and `B(3, 2)` for several integer-valued functions: at every step
/// `m` each value agrees with its value at the word truncated to the surviving `N - m` digits.
#[maph(subject = crate::subject::Numbers, const_check = true)]
pub struct TheDeBruijnReadForgetsTheWindow;

/// Run `steps` const reads of a fixed-length function on `B(K, N)` and check the marginal property at every step.
const fn forgets_case<const K: usize, const N: usize, const V: usize>(f: [u32; V]) -> bool {
    if V != power(K, N) {
        return false;
    }
    let mut total = 0u32;
    let mut i = 0usize;
    while i < V {
        total += f[i];
        i += 1;
    }
    let mut cur = f;
    let mut step = 0usize;
    while step < N {
        let keep = power(K, N - 1);
        let mut next = [0u32; V];
        let mut w = 0usize;
        while w < V {
            let base = (w % keep) * K;
            let mut acc = 0u32;
            let mut c = 0usize;
            while c < K {
                acc += cur[base + c];
                c += 1;
            }
            next[w] = acc;
            w += 1;
        }
        // the m = step+1 read (1-indexed) depends only on the surviving last N - m digits
        let survive = power(K, N - (step + 1));
        let mut w = 0usize;
        while w < V {
            if next[w] != next[w % survive] {
                return false;
            }
            w += 1;
        }
        cur = next;
        step += 1;
    }
    let mut w = 0usize;
    while w < V {
        if cur[w] != total {
            return false;
        }
        w += 1;
    }
    true
}

impl TheDeBruijnReadForgetsTheWindow {
    /// Does the read forget one digit per step on `B(2, 3)` and `B(3, 2)` for the test functions?
    pub const fn forgets() -> bool {
        // B(2, 3): eight 3-bit words
        if !forgets_case::<2, 3, 8>([1, 0, 1, 1, 0, 0, 1, 0]) {
            return false;
        }
        if !forgets_case::<2, 3, 8>([3, 0, 0, 2, 0, 1, 0, 0]) {
            return false;
        }
        // B(3, 2): nine 2-digit words over three letters
        if !forgets_case::<3, 2, 9>([0, 2, 1, 0, 1, 1, 0, 2, 1]) {
            return false;
        }
        if !forgets_case::<3, 2, 9>([1, 0, 0, 0, 0, 0, 0, 0, 0]) {
            return false;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::forgets(),
            "the read did not forget the window in N steps"
        );
        Self
    }
}

/// The number of distinct block counts a bipartition of the output alphabet with cell sizes `a` and `q - a` can
/// produce: the possible lit counts of a `q`-bit block constant on the two cells are the subset sums
/// `{0, a, q - a, q}`.
///
/// ```
/// use maph::de_bruijn::bipartition_count_values;
///
/// assert_eq!(bipartition_count_values(4, 1), 4); // {0, 1, 3, 4}
/// assert_eq!(bipartition_count_values(4, 2), 3); // {0, 2, 4}
/// assert_eq!(bipartition_count_values(3, 1), 4); // {0, 1, 2, 3} = all q + 1 counts: the q = 3 exception
/// ```
pub const fn bipartition_count_values(q: usize, a: usize) -> usize {
    let vals = [0usize, a, q - a, q];
    let mut distinct = 0usize;
    let mut i = 0usize;
    while i < 4 {
        let mut j = 0usize;
        let mut seen = false;
        while j < i {
            if vals[j] == vals[i] {
                seen = true;
            }
            j += 1;
        }
        if !seen {
            distinct += 1;
        }
        i += 1;
    }
    distinct
}

/// **A block that factors through a bipartition takes at most four counts.**
///
/// If every block pattern of a mask on `B(q, N)` (its `q`-bit blocks over the newest digit) is constant on the
/// two cells of a bipartition of `Z/q` with cell sizes `a` and `q - a`, then each block's lit count lies in the
/// subset-sum set `{0, a, q - a, q}` — at most four values. So the one-letter read's distinct-value count `d1`
/// is at most 4 when such a bipartition exists — strictly below `q + 1` for every `q >= 4`, hence a class with
/// `d1 = q + 1` (every count `0..q` present) can factor through no bipartition. `q = 3` is the exception: the
/// `(1, 2)` split realizes all four counts `{0, 1, 2, 3}` (`= 4 = q + 1`), and `q = 2`'s discrete split
/// `(1, 1)` has `{0, 1, 2}` but a class need not realize all three.
///
/// The check is exhaustive in `q = 2..=16` over every unordered bipartition `a = 1..q-1`.
#[maph(subject = crate::subject::Numbers, const_check = true)]
pub struct TheBipartitionBlockHasAtMostFourCounts;

impl TheBipartitionBlockHasAtMostFourCounts {
    /// Does every bipartition have at most four block counts, and strictly fewer than `q + 1` for `q >= 4`?
    pub const fn holds() -> bool {
        let mut q = 2usize;
        while q <= 16 {
            let mut a = 1usize;
            while a < q {
                let dv = bipartition_count_values(q, a);
                if dv > 4 {
                    return false;
                }
                if q >= 4 && dv >= q + 1 {
                    return false;
                }
                a += 1;
            }
            q += 1;
        }
        // the q = 3 exception is real: the (1, 2) split realizes all q + 1 = 4 counts
        bipartition_count_values(3, 1) == 4 && bipartition_count_values(3, 2) == 4
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::holds(),
            "a bipartition realized more than four block counts, or reached q + 1 for q >= 4"
        );
        Self
    }
}
