//! The cyclotomic carrier: Q(ζ_N) over exact rationals — T12 phase B2.
//!
//! The elements are the degree-<φ(N) polynomials in ζ with exact `Frac`
//! coefficients, reduced modulo the N-th cyclotomic polynomial Φ_N. The
//! generator ζ is the Fourier root, so `check_root(N, ζ)` executes the two
//! Fourier laws through this module's own arithmetic — the defining relation
//! verified by the machine, not assumed.
//!
//! Scope, honestly: N up to the tower and the quat radices (N ≤ 12; φ ≤ 4,
//! the padded width `MAX_PHI = 8` is comfortable). Wider N needs a bigger
//! pad — the guard asserts it.
//!
//! The wheels: Gauss's cyclotomic polynomials (Disquisitiones 1801); the
//! reduction is plain exact polynomial division.

use crate::number::Frac;
use crate::number::ring::Ring;

/// The padded coefficient width: φ(N) ≤ 8 for every supported N (N ≤ 30-ish;
/// the tower and quat radices sit at φ ≤ 4).
pub const MAX_PHI: usize = 8;

/// Euler's totient, by trial division — const, small N.
pub const fn euler_phi(n: usize) -> usize {
    if n <= 1 {
        return if n == 1 { 1 } else { 0 };
    }
    let mut count = 0usize;
    let mut k = 1usize;
    while k <= n {
        // gcd(k, n) == 1?
        let mut a = k;
        let mut b = n;
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        if a == 1 {
            count += 1;
        }
        k += 1;
    }
    count
}

/// The N-th cyclotomic polynomial's coefficients, lowest degree first:
/// Φ₁ = x − 1, and Φ_n = (xⁿ − 1) / Π_{d | n, d < n} Φ_d — exact division,
/// monic, integer coefficients (Gauss 1801).
pub fn cyclotomic_poly(n: usize) -> Vec<i64> {
    assert!(n >= 1, "Φ_0 is not a thing");
    // the divisors of n below n, ascending
    let mut divisors: Vec<usize> = Vec::new();
    for d in 1..n {
        if n % d == 0 {
            divisors.push(d);
        }
    }
    // the product Π Φ_d as a rational-coefficient polynomial, exact
    let mut product: Vec<Frac> = vec![Frac::new(1, 1)];
    for &d in &divisors {
        let phi_d = cyclotomic_poly(d);
        product = poly_mul_frac(
            &product,
            &phi_d
                .iter()
                .map(|&c| Frac::new(c.into(), 1))
                .collect::<Vec<_>>(),
        );
    }
    // xⁿ − 1
    let mut xpn1 = vec![Frac::new(0, 1); n + 1];
    xpn1[0] = Frac::new(-1, 1);
    xpn1[n] = Frac::new(1, 1);
    // the exact division (xⁿ − 1) / product — monic, integral result
    poly_div_frac(&xpn1, &product)
}

/// The polynomial product over Frac.
fn poly_mul_frac(a: &[Frac], b: &[Frac]) -> Vec<Frac> {
    if a.is_empty() || b.is_empty() {
        return vec![Frac::ZERO];
    }
    let mut out = vec![Frac::ZERO; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = out[i + j].plus(x.times(y));
        }
    }
    out
}

/// The exact polynomial division: `a = b·q` with `b` monic, the remainder
/// asserted zero, the quotient's coefficients extracted back to integers
/// (the cyclotomic construction's quotients are integral).
fn poly_div_frac(a: &[Frac], b: &[Frac]) -> Vec<i64> {
    let mut rem = a.to_vec();
    let b_deg = b
        .iter()
        .rposition(|c| !c.is_zero())
        .expect("a zero divisor");
    let b_lead = b[b_deg];
    assert!(b_lead == Frac::ONE, "the divisor must be monic");
    let q_len = rem.len() - b_deg;
    let mut q = vec![Frac::ZERO; q_len];
    for d in (0..q_len).rev() {
        let top = rem[d + b_deg];
        if top.is_zero() {
            continue;
        }
        q[d] = top;
        for i in 0..=b_deg {
            rem[d + i] = rem[d + i].minus(top.times(b[i]));
        }
    }
    assert!(
        rem.iter().all(|c| c.is_zero()),
        "the division left a remainder — the divisor does not divide"
    );
    // the integral extraction: the quotient's coefficients are small integers
    q.iter()
        .map(|c| {
            for k in -(n_max() as i64)..=(n_max() as i64) {
                if *c == Frac::new(k.into(), 1) {
                    return k;
                }
            }
            panic!("the quotient coefficient is not a small integer");
        })
        .collect()
}

fn n_max() -> usize {
    64 // the coefficient scan bound: |Φ_n's coefficients| ≤ n for n ≤ 64
}

/// The Q(ζ_N) element: the degree-<φ(N) representative, zero-padded to
/// [`MAX_PHI`], exact rational coefficients.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cyclo<const N: usize> {
    pub coeffs: [Frac; MAX_PHI],
}

const fn one_padded() -> [Frac; MAX_PHI] {
    let mut a = [Frac::ZERO; MAX_PHI];
    a[0] = Frac::ONE;
    a
}

impl<const N: usize> Cyclo<N> {
    /// φ(N), the representative's degree bound.
    pub fn phi() -> usize {
        euler_phi(N)
    }

    /// The generator ζ — the Fourier root, the polynomial x reduced mod Φ_N.
    /// For N = 2 the reduction is x ≡ −1 (Φ₂ = x + 1), and φ(2) = 1 leaves
    /// no room for a degree-1 representative.
    pub fn root() -> Self {
        let mut c = [Frac::ZERO; MAX_PHI];
        if N == 2 {
            c[0] = Frac::new(-1, 1);
        } else {
            c[1] = Frac::ONE;
        }
        Cyclo { coeffs: c }
    }

    /// From an exact rational (the constant polynomial).
    pub fn from_frac(f: Frac) -> Self {
        let mut c = [Frac::ZERO; MAX_PHI];
        c[0] = f;
        Cyclo { coeffs: c }
    }

    fn phi_poly() -> Vec<Frac> {
        cyclotomic_poly(N)
            .into_iter()
            .map(|c| Frac::new(c.into(), 1))
            .collect()
    }
}

impl<const N: usize> Ring for Cyclo<N> {
    const ZERO: Self = Cyclo {
        coeffs: [Frac::ZERO; MAX_PHI],
    };
    const ONE: Self = Cyclo {
        coeffs: one_padded(),
    };

    fn plus(self, other: Self) -> Self {
        let mut c = [Frac::ZERO; MAX_PHI];
        for i in 0..MAX_PHI {
            c[i] = self.coeffs[i].plus(other.coeffs[i]);
        }
        Cyclo { coeffs: c }
    }

    fn minus(self, other: Self) -> Self {
        let mut c = [Frac::ZERO; MAX_PHI];
        for i in 0..MAX_PHI {
            c[i] = self.coeffs[i].minus(other.coeffs[i]);
        }
        Cyclo { coeffs: c }
    }

    fn times(self, other: Self) -> Self {
        let phi = euler_phi(N);
        let phi_poly: Vec<Frac> = Self::phi_poly();
        // the convolution of the padded representatives, truncated to the
        // support the degrees actually reach (≤ 2φ − 2)
        let deg = 2 * phi - 1;
        let mut prod = vec![Frac::ZERO; deg + 1];
        for i in 0..phi {
            for j in 0..phi {
                prod[i + j] = prod[i + j].plus(self.coeffs[i].times(other.coeffs[j]));
            }
        }
        // the reduction: x^φ ≡ −(Φ_N − x^φ), walked down from the top
        for m in (phi..=deg).rev() {
            let lead = prod[m];
            if lead.is_zero() {
                continue;
            }
            for i in 0..phi {
                prod[m - phi + i] = prod[m - phi + i].minus(lead.times(phi_poly[i]));
            }
            prod[m] = Frac::ZERO;
        }
        let mut c = [Frac::ZERO; MAX_PHI];
        c[..phi].copy_from_slice(&prod[..phi]);
        Cyclo { coeffs: c }
    }

    fn is_zero(self) -> bool {
        self.coeffs.iter().all(|c| c.is_zero())
    }
}
