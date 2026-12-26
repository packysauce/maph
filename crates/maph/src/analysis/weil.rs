//! The Connes–Consani prime-only Weil positivity cone — the measured
//! window, f64 with a domain attached.
//!
//! ZERO zeta(s) anywhere: the Weil quadratic form `W_L` is built purely
//! from (1) the pole's rank-1 term `2 v_pole v_pole^T`, (2) the prime-power
//! sum `-sum (2 log p / sqrt(p^k)) F_ab(k log p)`, (3) the singularity-free
//! archimedean integral (the exact `psi(1/4)` identity + the atanh+atan
//! tail). The explicit formula says `W_L` sits inside the PSD cone exactly
//! when RH holds; the measured receipt: every eigenvalue >= 0 at the
//! knife-edge, and the LOWEST eigenvector's Fourier transform lights the
//! actual Riemann zeros — from the 13 prime powers <= 23 alone.
//!
//! The beano tower, applied: the matrix's *formulas* are exact
//! mathematics; their *evaluation* is f64 quadrature (midpoint, 180
//! points) and a Jacobi eigensolver to 1e-12 — measured, not proved. The
//! const upgrade is named and waiting: `number/phasor.rs` owns const
//! Machin-pi, ln and sin/cos with computed disc bounds, the geometric
//! algebra's rotors own the circle, and gauss.rs's bracket-array pattern
//! (`[i64; CEIL]` with the ceiling asserted in the const block) is the
//! shape a fixed-point `W_L` would take — a table whose bound exceeds its
//! target fails to build. This module is the f64 window that receipt
//! upgrades, not a substitute for it.
//!
//! Engine: Connes–Consani (the Weil explicit formula); ours: the port and
//! the receipt at Pebble's own parameters (l = 1.6, m_dim = 24).

pub const EULER_GAMMA: f64 = std::f64::consts::EULER_GAMMA;

/// `psi(1/4) = -gamma - pi/2 - 3 log 2`, the exact digamma identity.
pub const PSI_QUARTER: f64 =
    -EULER_GAMMA - std::f64::consts::FRAC_PI_2 - 3.0 * std::f64::consts::LN_2;

/// The basis frequencies on `[0, L]`: half-odd, `(m + 1/2) pi / L`.
pub fn omega_m(l: f64, m: usize) -> f64 {
    (m as f64 + 0.5) * std::f64::consts::PI / l
}

/// The basis bump's Fourier transform at real `t`, with the removable
/// singularity pinned at the limit value `l`.
pub fn g_hat(l: f64, m: usize, t: f64) -> f64 {
    let w = omega_m(l, m);
    let d1 = w - t;
    let d2 = w + t;
    let t1 = if d1.abs() < 1.0e-10 {
        l
    } else {
        (d1 * l).sin() / d1
    };
    let t2 = if d2.abs() < 1.0e-10 {
        l
    } else {
        (d2 * l).sin() / d2
    };
    (t1 + t2) / l.sqrt()
}

/// The bump's transform at `t = i/2` — the pole's imaginary shift: the
/// rank-1 term's building block, `2 w cosh(L/2) (-1)^m / (w^2 + 1/4) / sqrt L`.
pub fn g_hat_i_half(l: f64, m: usize) -> f64 {
    let w = omega_m(l, m);
    let sgn = if m % 2 == 0 { 1.0 } else { -1.0 };
    2.0 * w * (0.5 * l).cosh() * sgn / (w * w + 0.25) / l.sqrt()
}

/// The exact two-cosine integral over `[-L, L - u]`.
fn f_cos_exact(l: f64, m: usize, n: usize, u: f64) -> f64 {
    let wa = omega_m(l, m);
    let wb = omega_m(l, n);
    let x0 = -l;
    let x1 = l - u;
    let int_cos = |k: f64, phi: f64| -> f64 {
        if k.abs() < 1.0e-12 {
            (x1 - x0) * phi.cos()
        } else {
            ((k * x1 + phi).sin() - (k * x0 + phi).sin()) / k
        }
    };
    0.5 * (int_cos(wa - wb, -wb * u) + int_cos(wa + wb, wb * u)) / l
}

/// The symmetrized two-cosine integral.
pub fn f_cos_sym(l: f64, m: usize, n: usize, u: f64) -> f64 {
    0.5 * (f_cos_exact(l, m, n, u) + f_cos_exact(l, n, m, u))
}

/// The exact archimedean tail: `atanh y + 2 atan y` at `y = e^{-u0/2}`.
pub fn arch_tail_exact(u0: f64) -> f64 {
    let y = (-0.5 * u0).exp();
    ((1.0 + y) / (1.0 - y)).ln() + 2.0 * y.atan()
}

/// All `(p^k, p, k)` with `p^k <= lim` and `p` prime, sorted by `p^k`.
/// The primes are sieved first; the powers are raised second — a composite
/// base is a lie about the pole structure, not a shorthand.
pub fn prime_powers_up_to(lim: usize) -> Vec<(usize, usize, usize)> {
    let mut is_p = vec![true; lim + 1];
    let mut out = Vec::new();
    for p in 2..=lim {
        if is_p[p] {
            let mut m = p * p;
            while m <= lim {
                is_p[m] = false;
                m += p;
            }
            let mut pk = p;
            let mut k = 1usize;
            while pk <= lim {
                out.push((pk, p, k));
                pk *= p;
                k += 1;
            }
        }
    }
    out.sort();
    out
}

/// The M x M prime-only Weil matrix `W_L`, symmetric, plus the prime
/// powers it was built from.
pub fn build_weil_matrix(l: f64, m_dim: usize) -> (Vec<Vec<f64>>, Vec<(usize, usize, usize)>) {
    let max_pk = (2.0 * l).exp().floor() as usize;
    let pks = prime_powers_up_to(max_pk);
    let vp: Vec<f64> = (0..m_dim).map(|m| g_hat_i_half(l, m)).collect();
    // singularity-free archimedean quadrature on [0, 2L]: midpoint, 180 pts
    let nq = 180usize;
    let du = (2.0 * l) / nq as f64;
    let quad: Vec<(f64, f64)> = (0..nq)
        .map(|iq| {
            let u = (iq as f64 + 0.5) * du;
            let ku = 2.0 * (-0.5 * u).exp() / (1.0 - (-2.0 * u).exp()) * du;
            (u, ku)
        })
        .collect();
    let diag_const = PSI_QUARTER + arch_tail_exact(2.0 * l) - std::f64::consts::PI.ln();
    let entry = |m: usize, n: usize| -> f64 {
        let pole = 2.0 * vp[m] * vp[n];
        let diag = if m == n { diag_const } else { 0.0 };
        let p_sum: f64 = pks
            .iter()
            .map(|&(pk, p, k)| {
                (2.0 * (p as f64).ln() / (pk as f64).sqrt())
                    * f_cos_sym(l, m, n, k as f64 * (p as f64).ln())
            })
            .sum();
        let a_sum: f64 = quad
            .iter()
            .map(|&(u, ku)| {
                let fmn = f_cos_sym(l, m, n, u);
                let delta = if m == n { 1.0 } else { 0.0 } - fmn;
                delta * ku
            })
            .sum();
        pole + diag - p_sum + a_sum
    };
    let mut mat = vec![vec![0.0f64; m_dim]; m_dim];
    for m in 0..m_dim {
        for n in m..m_dim {
            mat[m][n] = entry(m, n);
        }
    }
    for m in 0..m_dim {
        for n in 0..m {
            mat[m][n] = mat[n][m];
        }
    }
    (mat, pks)
}

/// The max-pivot symmetric Jacobi eigensolver: rotations to a 1e-12
/// off-diagonal floor, at most `n^2 * 40` sweeps; eigenpairs sorted
/// ascending by eigenvalue.
pub fn jacobi_eigen(mat: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = mat.len();
    let mut a = mat.to_vec();
    let mut v: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    for _ in 0..(n * n * 40) {
        let (mut p, mut q) = (0usize, 1usize);
        let mut max_off = 0.0f64;
        for i in 0..n {
            for j in (i + 1)..n {
                if a[i][j].abs() > max_off {
                    max_off = a[i][j].abs();
                    p = i;
                    q = j;
                }
            }
        }
        if max_off < 1.0e-12 {
            break;
        }
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        let theta = (aqq - app) / (2.0 * apq);
        let t = (1.0f64).copysign(theta) / (theta.abs() + (theta * theta + 1.0).sqrt());
        let c = 1.0 / (t * t + 1.0).sqrt();
        let s = t * c;
        for k in 0..n {
            let akp = a[k][p];
            let akq = a[k][q];
            a[k][p] = c * akp - s * akq;
            a[p][k] = a[k][p];
            a[k][q] = s * akp + c * akq;
            a[q][k] = a[k][q];
        }
        a[p][p] = app * c * c - 2.0 * apq * c * s + aqq * s * s;
        a[q][q] = app * s * s + 2.0 * apq * c * s + aqq * c * c;
        a[p][q] = 0.0;
        a[q][p] = 0.0;
        for r in 0..n {
            let vrp = v[r][p];
            let vrq = v[r][q];
            v[r][p] = c * vrp - s * vrq;
            v[r][q] = s * vrp + c * vrq;
        }
    }
    let eigs: Vec<f64> = (0..n).map(|i| a[i][i]).collect();
    let cols: Vec<Vec<f64>> = (0..n).map(|c| (0..n).map(|r| v[r][c]).collect()).collect();
    let mut pairs: Vec<(f64, Vec<f64>)> = eigs.into_iter().zip(cols).collect();
    pairs.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    (
        pairs.iter().map(|p| p.0).collect(),
        pairs.into_iter().map(|p| p.1).collect(),
    )
}

/// The lowest eigenvector's Fourier trace at real `t`.
pub fn eval_hat_vec(l: f64, vec: &[f64], t: f64) -> f64 {
    vec.iter()
        .enumerate()
        .map(|(m, c)| c * g_hat(l, m, t))
        .sum()
}

/// The Fourier trace's zeros in `[t_min, t_max]`: a 4800-sample sweep with
/// 18-step sign-change bisection.
pub fn find_zeros_in(l: f64, vec: &[f64], t_min: f64, t_max: f64) -> Vec<f64> {
    let n_steps = 4800usize;
    let dt = (t_max - t_min) / n_steps as f64;
    let mut zeros = Vec::new();
    let mut prev = (t_min, eval_hat_vec(l, vec, t_min));
    for i in 1..=n_steps {
        let t = t_min + i as f64 * dt;
        let f = eval_hat_vec(l, vec, t);
        if prev.1 * f <= 0.0 {
            let (mut lo, mut hi, mut flo) = (prev.0, t, prev.1);
            for _ in 0..18 {
                let mid = 0.5 * (lo + hi);
                let fm = eval_hat_vec(l, vec, mid);
                if flo * fm <= 0.0 {
                    hi = mid;
                } else {
                    lo = mid;
                    flo = fm;
                }
            }
            zeros.push(0.5 * (lo + hi));
        }
        prev = (t, f);
    }
    zeros
}

/// The first eight Riemann zeros on the critical line, the referee's table.
pub const KNOWN_FIRST_EIGHT_ZEROS: [f64; 8] = [
    14.1347251417,
    21.0220396388,
    25.0108575801,
    30.4248761259,
    32.9350615877,
    37.5861781588,
    40.9187190121,
    43.3270732809,
];

/// The whole receipt: build, diagonalize, PSD-check, and match the
/// lowest eigenvector's Fourier zeros against the known table.
pub struct WeilResult {
    pub l: f64,
    pub dim: usize,
    pub prime_powers: Vec<(usize, usize, usize)>,
    pub eigenvalues: Vec<f64>,
    pub lowest_vec: Vec<f64>,
    pub zeros: Vec<f64>,
    pub matched: Vec<(f64, f64, f64)>,
}

pub fn run_weil_prime_cone(l: f64, m_dim: usize) -> WeilResult {
    let (w_mat, pks) = build_weil_matrix(l, m_dim);
    let (eigs, vecs) = jacobi_eigen(&w_mat);
    let v0 = vecs.first().cloned().unwrap_or_default();
    let zs = find_zeros_in(l, &v0, 1.0, 48.0);
    let matched: Vec<(f64, f64, f64)> = KNOWN_FIRST_EIGHT_ZEROS
        .iter()
        .map(|&tz| {
            let nz = zs
                .iter()
                .copied()
                .min_by(|a, b| (a - tz).abs().partial_cmp(&(b - tz).abs()).unwrap())
                .unwrap_or(0.0);
            (tz, nz, (nz - tz).abs())
        })
        .collect();
    WeilResult {
        l,
        dim: m_dim,
        prime_powers: pks,
        eigenvalues: eigs,
        lowest_vec: v0,
        zeros: zs,
        matched,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thirteen_prime_powers_of_the_receipt() {
        let pks = prime_powers_up_to(24);
        let named: Vec<usize> = pks.iter().map(|&(pk, _, _)| pk).collect();
        assert_eq!(
            named,
            vec![2, 3, 4, 5, 7, 8, 9, 11, 13, 16, 17, 19, 23],
            "the 13 prime powers <= 23, e^(2L) at L = 1.6"
        );
    }

    #[test]
    fn the_psd_knife_edge_and_the_zeta_zeros() {
        let wr = run_weil_prime_cone(1.6, 24);
        let min_eig = wr.eigenvalues.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            min_eig > -1.0e-6,
            "the Weil matrix left the PSD cone: lambda_min = {min_eig}"
        );
        for (tz, nz, err) in wr.matched.iter().take(4) {
            assert!(*err < 0.05, "the zero at {tz} drifted to {nz} (err {err})");
        }
    }
}
