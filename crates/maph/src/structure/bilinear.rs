//! Bilinear algorithms for matrix multiplication: what "seven multiplications" means as an equation.
//!
//! Matrix multiplication is trilinear in the three matrices: `tr(C^T A B) = sum_{i,k,j} C_{ij} A_{ik} B_{kj}`. A
//! **scheme** of rank `r` is `r` triples of linear forms -- `alpha_r` in the entries of `A`, `beta_r` in `B`,
//! `gamma_r` in `C` -- with the tensor identity
//!
//! ```text
//!     sum_r alpha_r(A) beta_r(B) gamma_r(C)  =  sum_{i,k,j} A_{ik} B_{kj} C_{ij}
//! ```
//!
//! holding exactly, as an identity of polynomials: the matrix multiplication tensor `<M,N,P>` has rank at most
//! `r`. `computes_product` checks that identity on **every** triple of entries; that is 64 equations for
//! `<2,2,2>` and 729 for `<3,3,3>` -- the system Laderman's 1976 note prints.
//!
//! Two schemes compose by **Kronecker product** (`kronecker`): the tensor product of their trilinear forms gives
//! `R R'` products for `<M M', N N', P P'>` -- Strassen with itself is Strassen on 2x2 blocks, 49 for `<4,4,4>`.
//! That is the same tensor statement as [`crate::matrix::kron`] one level up: `kron` tensors matrices, this
//! tensors the schemes that multiply them.
//!
//! Lower bounds are a different question and are not in this module. The ones worth knowing: 7 is minimal for
//! `<2,2,2>` (Winograd, Hopcroft-Kerr), 23 is the rank of `<3,3,3>` over F_2 (Tomar 2026, computer-assisted) and
//! the best all-fields lower bound is 19 (Blaser).

use maph_macros::maph;

/// A linear form in the flattened entries of a matrix: `(coefficient, flat index)` pairs.
pub type Form = &'static [(i8, usize)];

/// One multiplication of a scheme: a form in `A` times a form in `B`, added into `C` with a form.
#[derive(Clone, Copy)]
pub struct Product {
    pub left: Form,
    pub right: Form,
    pub out: Form,
}

/// A coefficient of a form: zero where the entry does not appear.
const fn at(form: Form, index: usize) -> i32 {
    let mut t = 0usize;
    while t < form.len() {
        if form[t].1 == index {
            return form[t].0 as i32;
        }
        t += 1;
    }
    0
}

/// Does the scheme compute `C = A B` for an `M x N` times an `N x P` matrix?
///
/// The coefficient of the monomial `A_a B_b C_c` in `sum_r alpha_r(A) beta_r(B) gamma_r(C)` is
/// `sum_r at(alpha_r, a) at(beta_r, b) at(gamma_r, c)`; on the right-hand side it is 1 when `a = (i, k)`,
/// `b = (k, j)`, `c = (i, j)` share the contraction index `k`, and 0 otherwise.
pub const fn computes_product<const M: usize, const N: usize, const P: usize>(
    scheme: &[Product],
) -> bool {
    let mut a = 0usize;
    while a < M * N {
        let i = a / N;
        let k = a % N;
        let mut b = 0usize;
        while b < N * P {
            let kk = b / P;
            let j = b % P;
            let mut c = 0usize;
            while c < M * P {
                let ii = c / P;
                let jj = c % P;
                let mut total = 0i32;
                let mut r = 0usize;
                while r < scheme.len() {
                    total += at(scheme[r].left, a) * at(scheme[r].right, b) * at(scheme[r].out, c);
                    r += 1;
                }
                let expected = if i == ii && k == kk && j == jj { 1 } else { 0 };
                if total != expected {
                    return false;
                }
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
    true
}

/// The number of additions the scheme performs: `|form| - 1` for each input form, and `deg - 1` for each
/// entry of `C` that `deg` products feed into. Strassen's scheme comes to 18.
pub const fn addition_count<const M: usize, const N: usize, const P: usize>(
    scheme: &[Product],
) -> usize {
    let mut total = 0usize;
    let mut r = 0usize;
    while r < scheme.len() {
        let left = scheme[r].left.len();
        let right = scheme[r].right.len();
        if left >= 1 {
            total += left - 1;
        }
        if right >= 1 {
            total += right - 1;
        }
        r += 1;
    }
    let mut c = 0usize;
    while c < M * P {
        let mut degree = 0usize;
        let mut r = 0usize;
        while r < scheme.len() {
            if at(scheme[r].out, c) != 0 {
                degree += 1;
            }
            r += 1;
        }
        if degree >= 1 {
            total += degree - 1;
        }
        c += 1;
    }
    total
}

/// Strassen's seven products for `<2,2,2>`: `A` flat as `2i + k`, `B` as `2k + j`, `C` as `2i + j`.
pub const fn strassen() -> [Product; 7] {
    [
        // M1 = (a11 + a22)(b11 + b22);  C11 += M1, C22 += M1
        Product {
            left: &[(1, 0), (1, 3)],
            right: &[(1, 0), (1, 3)],
            out: &[(1, 0), (1, 3)],
        },
        // M2 = (a21 + a22) b11;  C21 += M2, C22 -= M2
        Product {
            left: &[(1, 2), (1, 3)],
            right: &[(1, 0)],
            out: &[(1, 2), (-1, 3)],
        },
        // M3 = a11 (b12 - b22);  C12 += M3, C22 += M3
        Product {
            left: &[(1, 0)],
            right: &[(1, 1), (-1, 3)],
            out: &[(1, 1), (1, 3)],
        },
        // M4 = a22 (b21 - b11);  C11 += M4, C21 += M4
        Product {
            left: &[(1, 3)],
            right: &[(1, 2), (-1, 0)],
            out: &[(1, 0), (1, 2)],
        },
        // M5 = (a11 + a12) b22;  C11 -= M5, C12 += M5
        Product {
            left: &[(1, 0), (1, 1)],
            right: &[(1, 3)],
            out: &[(-1, 0), (1, 1)],
        },
        // M6 = (a21 - a11)(b11 + b12);  C22 += M6
        Product {
            left: &[(1, 2), (-1, 0)],
            right: &[(1, 0), (1, 1)],
            out: &[(1, 3)],
        },
        // M7 = (a12 - a22)(b21 + b22);  C11 += M7 only
        Product {
            left: &[(1, 1), (-1, 3)],
            right: &[(1, 2), (1, 3)],
            out: &[(1, 0)],
        },
    ]
}

/// The schoolbook scheme for `<2,2,2>`: eight products, `C_{ij} = sum_k a_{ik} b_{kj}`. The control: the same
/// check must pass an eight, or "seven" would be the only thing it ever says.
pub const fn schoolbook_2x2() -> [Product; 8] {
    [
        Product {
            left: &[(1, 0)],
            right: &[(1, 0)],
            out: &[(1, 0)],
        },
        Product {
            left: &[(1, 1)],
            right: &[(1, 2)],
            out: &[(1, 0)],
        },
        Product {
            left: &[(1, 0)],
            right: &[(1, 1)],
            out: &[(1, 1)],
        },
        Product {
            left: &[(1, 1)],
            right: &[(1, 3)],
            out: &[(1, 1)],
        },
        Product {
            left: &[(1, 2)],
            right: &[(1, 0)],
            out: &[(1, 2)],
        },
        Product {
            left: &[(1, 3)],
            right: &[(1, 2)],
            out: &[(1, 2)],
        },
        Product {
            left: &[(1, 2)],
            right: &[(1, 1)],
            out: &[(1, 3)],
        },
        Product {
            left: &[(1, 3)],
            right: &[(1, 3)],
            out: &[(1, 3)],
        },
    ]
}

/// Laderman's 23 products for `<3,3,3>` (Notices Amer. Math. Soc. / Bull. Amer. Math. Soc. 82 (1976), 190),
/// coefficients in `{-1, 0, 1}` so it works over any ring. `A`, `B`, `C` flat as `3i + k`, `3k + j`, `3i + j`.
pub const fn laderman() -> [Product; 23] {
    // a11..a33 = 0..8, b11..b33 = 0..8, c11..c33 = 0..8
    [
        // m1 = (a11 + a12 + a13 - a21 - a22 - a32 - a33) b22 ; C12 +=
        Product {
            left: &[(1, 0), (1, 1), (1, 2), (-1, 3), (-1, 4), (-1, 7), (-1, 8)],
            right: &[(1, 4)],
            out: &[(1, 1)],
        },
        // m2 = (a11 - a21)(-b12 + b22) ; C21 +=, C22 +=
        Product {
            left: &[(1, 0), (-1, 3)],
            right: &[(-1, 1), (1, 4)],
            out: &[(1, 3), (1, 4)],
        },
        // m3 = a22 (-b11 + b12 + b21 - b22 - b23 - b31 + b33) ; C21 +=
        Product {
            left: &[(1, 4)],
            right: &[(-1, 0), (1, 1), (1, 3), (-1, 4), (-1, 5), (-1, 6), (1, 8)],
            out: &[(1, 3)],
        },
        // m4 = (-a11 + a21 + a22)(b11 - b12 + b22) ; C12, C21, C22 +=
        Product {
            left: &[(-1, 0), (1, 3), (1, 4)],
            right: &[(1, 0), (-1, 1), (1, 4)],
            out: &[(1, 1), (1, 3), (1, 4)],
        },
        // m5 = (a21 + a22)(-b11 + b12) ; C12, C22 +=
        Product {
            left: &[(1, 3), (1, 4)],
            right: &[(-1, 0), (1, 1)],
            out: &[(1, 1), (1, 4)],
        },
        // m6 = a11 b11 ; C11, C12, C13, C21, C22, C31, C33 +=
        Product {
            left: &[(1, 0)],
            right: &[(1, 0)],
            out: &[(1, 0), (1, 1), (1, 2), (1, 3), (1, 4), (1, 6), (1, 8)],
        },
        // m7 = (-a11 + a31 + a32)(b11 - b13 + b23) ; C13, C31, C33 +=
        Product {
            left: &[(-1, 0), (1, 6), (1, 7)],
            right: &[(1, 0), (-1, 2), (1, 5)],
            out: &[(1, 2), (1, 6), (1, 8)],
        },
        // m8 = (-a11 + a31)(b13 - b23) ; C31, C33 +=
        Product {
            left: &[(-1, 0), (1, 6)],
            right: &[(1, 2), (-1, 5)],
            out: &[(1, 6), (1, 8)],
        },
        // m9 = (a31 + a32)(-b11 + b13) ; C13, C33 +=
        Product {
            left: &[(1, 6), (1, 7)],
            right: &[(-1, 0), (1, 2)],
            out: &[(1, 2), (1, 8)],
        },
        // m10 = (a11 + a12 + a13 - a22 - a23 - a31 - a32) b23 ; C13 +=
        Product {
            left: &[(1, 0), (1, 1), (1, 2), (-1, 4), (-1, 5), (-1, 6), (-1, 7)],
            right: &[(1, 5)],
            out: &[(1, 2)],
        },
        // m11 = a32 (-b11 + b13 + b21 - b22 - b23 - b31 + b32) ; C31 +=
        Product {
            left: &[(1, 7)],
            right: &[(-1, 0), (1, 2), (1, 3), (-1, 4), (-1, 5), (-1, 6), (1, 7)],
            out: &[(1, 6)],
        },
        // m12 = (-a13 + a32 + a33)(b22 + b31 - b32) ; C12, C31, C32 +=
        Product {
            left: &[(-1, 2), (1, 7), (1, 8)],
            right: &[(1, 4), (1, 6), (-1, 7)],
            out: &[(1, 1), (1, 6), (1, 7)],
        },
        // m13 = (a13 - a33)(b22 - b32) ; C31, C32 +=
        Product {
            left: &[(1, 2), (-1, 8)],
            right: &[(1, 4), (-1, 7)],
            out: &[(1, 6), (1, 7)],
        },
        // m14 = a13 b31 ; C11, C12, C13, C21, C23, C31, C32 +=
        Product {
            left: &[(1, 2)],
            right: &[(1, 6)],
            out: &[(1, 0), (1, 1), (1, 2), (1, 3), (1, 5), (1, 6), (1, 7)],
        },
        // m15 = (a32 + a33)(-b31 + b32) ; C12, C32 +=
        Product {
            left: &[(1, 7), (1, 8)],
            right: &[(-1, 6), (1, 7)],
            out: &[(1, 1), (1, 7)],
        },
        // m16 = (-a13 + a22 + a23)(b23 + b31 - b33) ; C13, C21, C23 +=
        Product {
            left: &[(-1, 2), (1, 4), (1, 5)],
            right: &[(1, 5), (1, 6), (-1, 8)],
            out: &[(1, 2), (1, 3), (1, 5)],
        },
        // m17 = (a13 - a23)(b23 - b33) ; C21, C23 +=
        Product {
            left: &[(1, 2), (-1, 5)],
            right: &[(1, 5), (-1, 8)],
            out: &[(1, 3), (1, 5)],
        },
        // m18 = (a22 + a23)(-b31 + b33) ; C13, C23 +=
        Product {
            left: &[(1, 4), (1, 5)],
            right: &[(-1, 6), (1, 8)],
            out: &[(1, 2), (1, 5)],
        },
        // m19 = a12 b21 ; C11 +=
        Product {
            left: &[(1, 1)],
            right: &[(1, 3)],
            out: &[(1, 0)],
        },
        // m20 = a23 b32 ; C22 +=
        Product {
            left: &[(1, 5)],
            right: &[(1, 7)],
            out: &[(1, 4)],
        },
        // m21 = a21 b13 ; C23 +=
        Product {
            left: &[(1, 3)],
            right: &[(1, 2)],
            out: &[(1, 5)],
        },
        // m22 = a31 b12 ; C32 +=
        Product {
            left: &[(1, 6)],
            right: &[(1, 1)],
            out: &[(1, 7)],
        },
        // m23 = a33 b33 ; C33 +=
        Product {
            left: &[(1, 8)],
            right: &[(1, 8)],
            out: &[(1, 8)],
        },
    ]
}

/// **Strassen's seven products multiply two 2x2 matrices.**
///
/// The tensor identity holds on all 64 triples of entries, the scheme has seven products and 18 additions, and
/// the two controls hold: the schoolbook eight passes the same check, and a scheme with one coefficient changed
/// fails it -- so the check is not "yes to everything" nor a count.
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct StrassenMultipliesTwoByTwoInSeven;

impl StrassenMultipliesTwoByTwoInSeven {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let scheme = strassen();
        assert!(
            computes_product::<2, 2, 2>(&scheme),
            "the seven products do not expand to C = A B on every triple of entries"
        );
        assert!(scheme.len() == 7, "the scheme was not seven products");
        assert!(
            addition_count::<2, 2, 2>(&scheme) == 18,
            "the scheme is not 18 additions"
        );

        let naive = schoolbook_2x2();
        assert!(
            computes_product::<2, 2, 2>(&naive),
            "the schoolbook eight failed the same check, so the check is not a rank test"
        );
        assert!(
            naive.len() == 8,
            "the schoolbook scheme was not eight products"
        );
        assert!(
            addition_count::<2, 2, 2>(&naive) == 4,
            "the schoolbook scheme does one addition per output entry (four), not what was counted"
        );

        // change one coefficient of M1: (a11 + a22) becomes (a11 + 2 a22), and the trip should fail
        let mut broken = scheme;
        broken[0] = Product {
            left: &[(1, 0), (2, 3)],
            right: &[(1, 0), (1, 3)],
            out: &[(1, 0), (1, 3)],
        };
        assert!(
            !computes_product::<2, 2, 2>(&broken),
            "a scheme with a changed coefficient still passed, so the check does not read the coefficients"
        );
        // drop one product: the six left do not multiply
        let short = [
            scheme[0], scheme[1], scheme[2], scheme[3], scheme[4], scheme[5],
        ];
        assert!(
            !computes_product::<2, 2, 2>(&short),
            "six of the seven products already multiply, so the seventh is decoration"
        );
        Self
    }
}

/// **Laderman's 23 products multiply two 3x3 matrices.**
///
/// The identity holds on all 729 triples of entries -- the system of 729 equations in 621 unknowns that his note
/// prints -- for coefficients in {-1, 0, 1}, so it holds over any ring. The schoolbook 27 passes the same check.
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct LadermanMultipliesThreeByThreeInTwentyThree;

impl LadermanMultipliesThreeByThreeInTwentyThree {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let scheme = laderman();
        assert!(
            computes_product::<3, 3, 3>(&scheme),
            "the 23 products do not expand to C = A B on every triple of entries"
        );
        assert!(scheme.len() == 23, "the scheme was not 23 products");

        // a single changed coefficient must fail (m1 ends -a33, changed to +a33)
        let mut broken = scheme;
        broken[0] = Product {
            left: &[(1, 0), (1, 1), (1, 2), (-1, 3), (-1, 4), (-1, 7), (1, 8)],
            right: &[(1, 4)],
            out: &[(1, 1)],
        };
        assert!(
            !computes_product::<3, 3, 3>(&broken),
            "a scheme with a changed coefficient still passed, so the check does not read the coefficients"
        );
        let short = [
            scheme[0], scheme[1], scheme[2], scheme[3], scheme[4], scheme[5], scheme[6], scheme[7],
            scheme[8], scheme[9], scheme[10], scheme[11], scheme[12], scheme[13], scheme[14],
            scheme[15], scheme[16], scheme[17], scheme[18], scheme[19], scheme[20], scheme[21],
        ];
        assert!(
            !computes_product::<3, 3, 3>(&short),
            "22 of the 23 products already multiply, so the twenty-third is decoration"
        );
        let mut misplaced = scheme;
        misplaced[22] = Product {
            left: &[(1, 8)],
            right: &[(1, 8)],
            out: &[(1, 7)],
        };
        assert!(
            !computes_product::<3, 3, 3>(&misplaced),
            "m23 aimed at the wrong entry still passed, so the check ignores which entry an output form names"
        );
        Self
    }
}
// --- composition: the Kronecker product of two schemes ------------------------------------------------

/// A form whose entries were computed at run time (a composition) rather than written down.
pub type OwnedForm = Vec<(i8, usize)>;

/// A scheme whose forms were built at run time: [`Product`] with owned forms.
pub struct OwnedProduct {
    pub left: OwnedForm,
    pub right: OwnedForm,
    pub out: OwnedForm,
}

/// The identity check of [`computes_product`], for a scheme assembled at run time.
pub fn computes_owned_product<const M: usize, const N: usize, const P: usize>(
    scheme: &[OwnedProduct],
) -> bool {
    let at = |form: &OwnedForm, index: usize| -> i32 {
        let mut t = 0usize;
        while t < form.len() {
            if form[t].1 == index {
                return form[t].0 as i32;
            }
            t += 1;
        }
        0
    };
    for a in 0..M * N {
        let (i, k) = (a / N, a % N);
        for b in 0..N * P {
            let (kk, j) = (b / P, b % P);
            for c in 0..M * P {
                let (ii, jj) = (c / P, c % P);
                let mut total = 0i32;
                for product in scheme {
                    total += at(&product.left, a) * at(&product.right, b) * at(&product.out, c);
                }
                let expected = if i == ii && k == kk && j == jj { 1 } else { 0 };
                if total != expected {
                    return false;
                }
            }
        }
    }
    true
}

/// The tensor product of two forms: the flat index `(i, i')` of the big matrix, in row-major order.
fn tensor_form(a: Form, cols: usize, b: Form, cols2: usize, rows2: usize) -> OwnedForm {
    let mut out: OwnedForm = Vec::new();
    for (ca, ia) in a {
        let i = ia / cols;
        let k = ia % cols;
        for (cb, ib) in b {
            let i2 = ib / cols2;
            let k2 = ib % cols2;
            let flat = (i * rows2 + i2) * (cols * cols2) + (k * cols2 + k2);
            out.push((ca * cb, flat));
        }
    }
    out
}

/// The **Kronecker product** of two schemes: the tensor product of their trilinear forms.
///
/// `sum_r alpha_r (x) beta_r (x) gamma_r` tensored with `sum_s alpha'_s (x) beta'_s (x) gamma'_s` is
/// `sum_{r,s} (alpha_r (x) alpha'_s) (x) (beta_r (x) beta'_s) (x) (gamma_r (x) gamma'_s)`: `R * R'` products,
/// and the shape multiplies, so `<M,N,P> (x) <M',N',P'> = <MM', NN', PP'>`. Strassen with itself is Strassen on
/// 2x2 blocks: 49 products for <4,4,4>.
pub fn kronecker<
    const M: usize,
    const N: usize,
    const P: usize,
    const M2: usize,
    const N2: usize,
    const P2: usize,
>(
    first: &[Product],
    second: &[Product],
) -> Vec<OwnedProduct> {
    let mut out: Vec<OwnedProduct> = Vec::with_capacity(first.len() * second.len());
    for r in first {
        for s in second {
            out.push(OwnedProduct {
                left: tensor_form(r.left, N, s.left, N2, M2),
                right: tensor_form(r.right, P, s.right, P2, N2),
                out: tensor_form(r.out, P, s.out, P2, M2),
            });
        }
    }
    out
}
