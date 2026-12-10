//! The character table of the link group, and the plaquette loop it computes.
//!
//! ```text
//!   irrep    one row of the 11 x 27 character table over Z[w]: nine one-dimensional, two three-dimensional
//!   Z(q)     the partition function, a polynomial in q = e^(-beta/6), by characters instead of by enumeration
//!   loop     <(1/3) tr P>, the smallest Wilson loop, as a ratio of two of those polynomials
//! ```
//!
//! # Why the table is the engine
//!
//! [`crate::lattice_qcd`] gets its partition function by summing `27^2 = 729` link pairs, and that is exactly as far
//! as enumeration goes -- a 2x2 lattice is `27^8` links. The character expansion replaces the pair sum:
//!
//! ```text
//!   Z(q)  =  (1/27) sum over irreps of  C_lambda(q) K_lambda
//!   C_lambda(q)  =  sum over the group of  q^(6S(g)) conj(chi_lambda(g))     a polynomial, 27 terms
//!   K_lambda     =  sum over the pairs of    chi_lambda([U,V])                read off the table
//! ```
//!
//! The 27 terms of `C_lambda` are the whole group, not the whole pair space, and that is the reduction. It works
//! because `q^(6S)` is a **class function**, so it expands in characters and the expansion is exact rather than
//! asymptotic -- which is the property a lattice with a finite link group has and a lattice with `SU(3)` does not.
//!
//! # The table itself
//!
//! The link group is `H(Z/3)`, order 27, and its elements are indexed `clock^i shift^j w^k`. The nine
//! one-dimensional irreps are the characters of `G/Z = Z/3 x Z/3`, so they read `w^(a i + b j)` and are blind to the
//! central `k`; the two three-dimensional ones read `3 w^(s k)` on the centre and zero off it. Both orthogonality
//! relations are swept over the whole table, and the dimensions square-sum to 27.
//!
//! # What the loop is, and what it is not
//!
//! On one site the only loops are the plaquette and the two torus wraps. The plaquette is non-trivial --
//! `(11 - 8 q^9)/(11 + 16 q^9)`, which is `1` at `q = 0` and `1/9` at `q = 1` -- and the wraps both vanish, because a
//! one-site loop is summed uniformly over the group. So this lattice has a Wilson loop and cannot have an area law:
//! an area law needs a loop that encloses plaquettes without wrapping the torus, and the smallest lattice where that
//! happens is 2x2.
//!
//! # Getting to 2x2
//!
//! A 2x2 is `27^8` link configurations, so enumeration stops at the 2x1 below; the character expansion does not. Each
//! link is shared by exactly two plaquettes, so summing it out **fuses** the two into one and costs `1/d_lambda` --
//! the fusion identity, which is the last claim here -- and on a torus the fusion runs around the whole dual lattice
//! until a single label is left. That turns `27^8` into eleven terms, `Z = N^8 sum over irreps of (f_lambda/d_lambda)^4`,
//! and the 2x1 lattice is where the reduction is checked against the enumeration it replaces.
//!
//! What is not here is the 2x2 number at general `q`. Enumeration cannot reach it and a claim must be something the
//! compiler evaluates, so the next honest step is a contraction that walks the fusion instead of the link space.

use crate::gauss::{Elem, Root};
use crate::lattice_qcd::{action_of, real_trace_times_two};
use crate::matrix::same_elem;
use crate::su3::{Monomial, TheMonomialGroupCloses};
use maph_macros::maph;

/// `Z[w]` with `w = zeta_3`: the smallest cyclotomic field, and the only one the link group's phases reach into.
type Zeta3 = Elem<Root<3, 4>, 4>;

const fn zero() -> Zeta3 {
    Elem::<Root<3, 4>, 4>::zero()
}

const fn one() -> Zeta3 {
    Elem::<Root<3, 4>, 4>::one()
}

const fn cube_root() -> Zeta3 {
    Elem::<Root<3, 4>, 4>::root(1)
}

const fn whole(value: i64) -> Zeta3 {
    one().scale(value)
}

/// `w^power`, reduced modulo three.
const fn power_of_w(power: usize) -> Zeta3 {
    let mut out = one();
    let mut step = 0usize;
    while step < power % 3 {
        out = out.multiply(&cube_root());
        step += 1;
    }
    out
}

/// The character of irrep `irrep` at the element whose index is `index`.
///
/// The elements are indexed as `clock^i shift^j w^k`, so `index = i*9 + j*3 + k`. Irreps `0..9` are the
/// one-dimensional characters of `G/Z`, given by `(a, b) = (irrep / 3, irrep % 3)` and reading `w^(a i + b j)`;
/// they are blind to the central `k`, which is what makes them one-dimensional. Irreps `9` and `10` are the
/// three-dimensional ones: `3 w^(s k)` on the centre and zero off it.
const fn character_at(irrep: usize, index: usize) -> Zeta3 {
    let i = index / 9;
    let j = (index / 3) % 3;
    let k = index % 3;
    if irrep < 9 {
        power_of_w((irrep / 3) * i + (irrep % 3) * j)
    } else if i == 0 && j == 0 {
        whole(3).multiply(&power_of_w((irrep - 8) * k))
    } else {
        zero()
    }
}

/// The dimension of an irrep: the character at the identity, which had better be one or three.
const fn dimension_of(irrep: usize) -> i64 {
    let value = character_at(irrep, 0);
    if same_elem(&value, &whole(1)) {
        1
    } else if same_elem(&value, &whole(3)) {
        3
    } else {
        assert!(false, "a dimension is not one or three");
        0
    }
}

/// The commutator `U V U^-1 V^-1`, which is what the plaquette is.
const fn commutator_of(left: &Monomial, right: &Monomial) -> Monomial {
    left.mul(right).mul(&left.inverse()).mul(&right.inverse())
}

/// Which of the twenty-seven a group element is.
const fn index_of(elements: &[Monomial; 27], element: &Monomial) -> usize {
    let mut index = 0usize;
    while index < 27 {
        if elements[index].same_as(element) {
            return index;
        }
        index += 1;
    }
    assert!(false, "the group element is not one of the twenty-seven");
    0
}

/// The trace of a monomial, as a sum of cube roots: `w^shift[0] + w^shift[1] + w^shift[2]` on the diagonal.
const fn trace_of(element: &Monomial) -> Zeta3 {
    let mut total = zero();
    let mut index = 0usize;
    while index < 3 {
        if element.perm[index] == index {
            total = total.add(&power_of_w(element.shift[index]));
        }
        index += 1;
    }
    total
}

/// The link group has eleven irreps, and the table satisfies both orthogonality relations.
///
/// `sum_lambda d_lambda chi_lambda(g) = 27 [g = e]` is the relation the character expansion runs on; the row form
/// `sum_g chi_lambda(g) conj(chi_mu(g)) = 27 [lambda = mu]` is what makes the expansion's coefficients unique. A
/// table that satisfies both, with the dimensions squaring to the order, is the character table.
///
/// The nine one-dimensional rows are the characters of the abelianisation and the two three-dimensional ones differ
/// only in which power of `w` the centre is read by -- collapse that difference and the row relation fails, which is
/// how the sweep was checked against a deliberately wrong table.
#[maph(
    subject = crate::subject::Algebra,
    cite(
        authors = "Serre, J.-P.",
        year = "1977",
        title = "Linear Representations of Finite Groups",
        venue = "Graduate Texts in Mathematics 42, Springer"
    )
)]
fn the_link_group_has_eleven_irreps() {
    let mut squares = 0i64;
    let mut irrep = 0usize;
    while irrep < 11 {
        let dimension = dimension_of(irrep);
        squares += dimension * dimension;
        irrep += 1;
    }
    assert!(
        squares == 27,
        "the dimensions do not square-sum to the order"
    );

    let mut lambda = 0usize;
    while lambda < 11 {
        let mut mu = 0usize;
        while mu < 11 {
            let mut sum = zero();
            let mut element = 0usize;
            while element < 27 {
                sum = sum.add(
                    &character_at(lambda, element).multiply(&character_at(mu, element).conjugate()),
                );
                element += 1;
            }
            let expected = if lambda == mu { 27 } else { 0 };
            assert!(
                same_elem(&sum, &whole(expected)),
                "two characters are not orthogonal, or one is not normal"
            );
            mu += 1;
        }
        lambda += 1;
    }

    let mut element = 0usize;
    while element < 27 {
        let mut sum = zero();
        let mut lambda = 0usize;
        while lambda < 11 {
            sum = sum.add(&character_at(lambda, element).scale(dimension_of(lambda)));
            lambda += 1;
        }
        let expected = if element == 0 { 27 } else { 0 };
        assert!(
            same_elem(&sum, &whole(expected)),
            "the dimensions weighted by the characters do not vanish off the identity"
        );
        element += 1;
    }
}

/// The partition function by characters equals the one by pairs, coefficient by coefficient.
///
/// The left side is the `27^2 = 729` pair sum that [`crate::lattice_qcd`] already does; the right side is the
/// eleven-term expansion, whose inputs are the 27 group elements and the table. They are different computations of
/// the same polynomial, and the check is that every coefficient agrees after the factor of 27 clears.
///
/// The imaginary parts are the point: `C_lambda` is a polynomial over `Z[w]`, so the sum over the two
/// three-dimensional irreps has to cancel its `sqrt(3)` in each coefficient and land on a whole number.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_partition_function_by_characters_agrees() {
    let elements = TheMonomialGroupCloses::elements();

    let mut counts = [0i64; 19];
    let mut left = 0usize;
    while left < 27 {
        let mut right = 0usize;
        while right < 27 {
            let commutator = commutator_of(&elements[left], &elements[right]);
            counts[action_of(&commutator)] += 1;
            right += 1;
        }
        left += 1;
    }

    let mut total = [zero(); 19];
    let mut lambda = 0usize;
    while lambda < 11 {
        let mut coefficient = [zero(); 19];
        let mut element = 0usize;
        while element < 27 {
            let exponent = action_of(&elements[element]);
            coefficient[exponent] =
                coefficient[exponent].add(&character_at(lambda, element).conjugate());
            element += 1;
        }

        let mut commutator_sum = zero();
        let mut left = 0usize;
        while left < 27 {
            let mut right = 0usize;
            while right < 27 {
                let commutator = commutator_of(&elements[left], &elements[right]);
                commutator_sum =
                    commutator_sum.add(&character_at(lambda, index_of(&elements, &commutator)));
                right += 1;
            }
            left += 1;
        }

        let mut degree = 0usize;
        while degree < 19 {
            total[degree] = total[degree].add(&coefficient[degree].multiply(&commutator_sum));
            degree += 1;
        }
        lambda += 1;
    }

    let mut degree = 0usize;
    while degree < 19 {
        assert!(
            same_elem(&total[degree], &whole(27 * counts[degree])),
            "the character expansion disagreed with the pair sum"
        );
        degree += 1;
    }
}

/// `coefficient * (rest + tail * q^9)`, as a polynomial of degree at most eighteen.
const fn times_closed_form(coefficient: &[i64; 19], rest: i64, tail: i64) -> [i64; 19] {
    let mut out = [0i64; 19];
    let mut degree = 0usize;
    while degree < 19 {
        out[degree] += rest * coefficient[degree];
        if degree + 9 < 19 {
            out[degree + 9] += tail * coefficient[degree];
        }
        degree += 1;
    }
    out
}

/// The plaquette loop is `(11 - 8 q^9)/(11 + 16 q^9)`.
///
/// The commutator of two links is central, so there are three cases and the counts are the whole content:
///
/// ```text
///   commutator   count   action 6S   6 (1/3) Re tr
///   1            297     0           6
///   w            216     9          -3
///   w^2          216     9          -3
/// ```
///
/// So the expectation is `(297 * 1 + 432 * -1/2 q^9)/(297 + 432 q^9)`, and dividing by 27 -- which is the character
/// expansion's averaging -- leaves `(11 - 8 q^9)/(11 + 16 q^9)`. The closed form is not assumed: the ratio the pair
/// sum produces is cross-multiplied against it, and the two polynomials must agree coefficient by coefficient.
///
/// At `q = 0` only the trivial configuration survives and the loop is one; at `q = 1` every configuration weighs the
/// same and the loop is `3/27 = 1/9`, which is the average of `(1/3) Re tr` over the commutators.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_plaquette_loop_is_eleven_minus_eight_q_ninth_over_eleven_plus_sixteen() {
    let elements = TheMonomialGroupCloses::elements();

    let mut denominator = [0i64; 19];
    let mut numerator = [0i64; 19];
    let mut left = 0usize;
    while left < 27 {
        let mut right = 0usize;
        while right < 27 {
            let commutator = commutator_of(&elements[left], &elements[right]);
            let exponent = action_of(&commutator);
            denominator[exponent] += 1;
            numerator[exponent] += real_trace_times_two(&commutator);
            right += 1;
        }
        left += 1;
    }

    assert!(
        denominator[0] == 297,
        "the trivial commutator's count moved"
    );
    assert!(
        denominator[9] == 432,
        "the two nontrivial commutators' count moved"
    );
    assert!(
        numerator[0] == 297 * 6,
        "the trace of the trivial commutator moved"
    );
    assert!(
        numerator[9] == 432 * -3,
        "the trace of a nontrivial commutator moved"
    );

    let left_side = times_closed_form(&numerator, 11, 16);
    let right_side = times_closed_form(&denominator, 11, -8);
    let mut degree = 0usize;
    while degree < 19 {
        assert!(
            left_side[degree] == 6 * right_side[degree],
            "the closed form is not the ratio the sum produces"
        );
        degree += 1;
    }
}

/// The two winding loops vanish on one site.
///
/// A loop that is a single link is `U_x`, and the weight depends only on the commutator `[U_x, U_y]`. Fix `U` and sum
/// over `V`: the commutator takes only two answers, so the inner sum is `27` when `U` is central and `9(1 + 2 q^9)`
/// when it is not. The whole sum therefore factors into two trace sums,
///
/// ```text
///   27 (sum over the centre of tr U)  +  9 (1 + 2 q^9) (sum over the rest of tr U)
/// ```
///
/// and both vanish: the first because `1 + w + w^2 = 0`, the second because the trace is a non-trivial character and
/// sums to zero over any group. An expectation of zero, exactly, with no approximation.
///
/// This is the honest limit of a one-site lattice. A non-zero winding number needs a loop the gauge field can wind
/// around, and on one site every link is summed uniformly, so the loop's own trace is what averages away.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_winding_loops_vanish_on_the_one_site_lattice() {
    let elements = TheMonomialGroupCloses::elements();

    // the two links are independent, so this is a polynomial in q whose degree is the action of the commutator
    let mut total = [zero(); 19];
    let mut left = 0usize;
    while left < 27 {
        let mut right = 0usize;
        while right < 27 {
            let commutator = commutator_of(&elements[left], &elements[right]);
            let exponent = action_of(&commutator);
            total[exponent] = total[exponent].add(&trace_of(&elements[left]));
            right += 1;
        }
        left += 1;
    }

    let mut degree = 0usize;
    while degree < 19 {
        assert!(
            same_elem(&total[degree], &zero()),
            "a coefficient of the winding loop did not vanish"
        );
        degree += 1;
    }

    // and it is a cancellation rather than a zero summand: the identity's trace is three
    assert!(
        !same_elem(&trace_of(&elements[0]), &zero()),
        "the trace vanished everywhere, so nothing was cancelled"
    );
}

// ---------------------------------------------------------------------------------------------------------------
// The reduction that makes a bigger lattice finite.
// ---------------------------------------------------------------------------------------------------------------

/// The group's multiplication, as indices: `table[i][j]` is the index of `elements[i] * elements[j]`.
///
/// The commutator of two links is the whole of a plaquette, so a lattice sum is a long chain of products; looking each
/// product up in a table of 729 entries instead of searching the 27 elements makes the difference between a claim the
/// compiler will evaluate and one it will not.
const fn multiplication_table(elements: &[Monomial; 27]) -> [[usize; 27]; 27] {
    let mut out = [[0usize; 27]; 27];
    let mut left = 0usize;
    while left < 27 {
        let mut right = 0usize;
        while right < 27 {
            out[left][right] = index_of(elements, &elements[left].mul(&elements[right]));
            right += 1;
        }
        left += 1;
    }
    out
}

/// The group's inversion, as indices.
const fn inverse_table(elements: &[Monomial; 27]) -> [usize; 27] {
    let mut out = [0usize; 27];
    let mut index = 0usize;
    while index < 27 {
        out[index] = index_of(elements, &elements[index].inverse());
        index += 1;
    }
    out
}

/// The exponent a character is built from, or `-1` where it vanishes.
///
/// Every value the table holds is `d_lambda * w^r` for some `r`, or zero: the one-dimensional irreps take `w^r`, the
/// three-dimensional ones take `3 w^r` on the centre and nothing off it. Working in the exponent rather than the field
/// element turns the fusions below from field arithmetic into counting, and counting is what const evaluation can
/// afford half a million times.
const fn character_exponent(irrep: usize, index: usize) -> i64 {
    let i = index / 9;
    let j = (index / 3) % 3;
    let k = index % 3;
    if irrep < 9 {
        (((irrep / 3) * i + (irrep % 3) * j) % 3) as i64
    } else if i == 0 && j == 0 {
        (((irrep - 8) * k) % 3) as i64
    } else {
        -1
    }
}

/// `w^0 + w^1 + w^2`, which is what a count vector adds up to.
const fn from_counts(counts: &[i64; 3]) -> Zeta3 {
    let mut total = zero();
    let mut residue = 0usize;
    while residue < 3 {
        total = total.add(&power_of_w(residue).scale(counts[residue]));
        residue += 1;
    }
    total
}

/// The fusion identity: summing one link out of **two** loops merges them and costs a dimension.
///
/// ```text
///   sum over V of  chi_lambda(A V B V^-1)  =  N chi_lambda(A) chi_lambda(B) / d_lambda
/// ```
///
/// This is the identity a lattice needs. Every link on a two-dimensional lattice is shared by exactly two
/// plaquettes, so summing it out takes two characters to one and multiplies by `1/d_lambda`; the plaquettes fuse,
/// and on a torus the fusion runs around the whole dual lattice until one label is left. Without this a 2x2 lattice
/// is `27^8` configurations and there is nothing to check.
///
/// The division is cross-multiplied rather than performed: `d_lambda` times the sum is `N` times the two characters,
/// which is an identity in integers. The sweep is over all eleven irreps and all `27^2` pairs, and the sum is
/// accumulated as a **count of cube roots** rather than as field arithmetic, because 216513 additions in the field is
/// more than const evaluation will spend.
#[maph(
    subject = crate::subject::Algebra,
    cite(
        authors = "Creutz, M.",
        year = "1983",
        title = "Quarks, Gluons and Lattices",
        venue = "Cambridge Monographs on Mathematical Physics, Cambridge University Press"
    )
)]
fn the_fusion_identity_collapses_a_shared_link() {
    let elements = TheMonomialGroupCloses::elements();
    let table = multiplication_table(&elements);
    let inverses = inverse_table(&elements);

    let mut lambda = 0usize;
    while lambda < 11 {
        let dimension = dimension_of(lambda);
        let mut left = 0usize;
        while left < 27 {
            let left_exponent = character_exponent(lambda, left);
            let mut right = 0usize;
            while right < 27 {
                // the sum over the middle element, as counts of the three cube roots
                let mut counts = [0i64; 3];
                let mut middle = 0usize;
                while middle < 27 {
                    let word = table[table[table[left][middle]][right]][inverses[middle]];
                    let exponent = character_exponent(lambda, word);
                    if exponent >= 0 {
                        counts[exponent as usize] += 1;
                    }
                    middle += 1;
                }
                // d_lambda times the sum, where the sum is d_lambda times the counts
                let sum = from_counts(&counts).scale(dimension * dimension);

                let right_exponent = character_exponent(lambda, right);
                let expected = if left_exponent < 0 || right_exponent < 0 {
                    zero()
                } else {
                    power_of_w(((left_exponent + right_exponent) % 3) as usize)
                        .scale(27 * dimension * dimension)
                };
                assert!(
                    same_elem(&sum, &expected),
                    "the fusion identity failed at a pair of group elements"
                );
                right += 1;
            }
            left += 1;
        }
        lambda += 1;
    }
}

/// The commutator sum is the order over the dimension: `sum over the pairs of chi_lambda([U,V]) = N^2 / d_lambda`.
///
/// With the fusion identity this is one line: fix `U`, and `sum over V of chi_lambda(U V U^-1 V^-1)` is the fusion
/// identity read at `A = U`, `B = U^-1`, which leaves `N chi_lambda(U) chi_lambda(U^-1) / d_lambda`; summing `U`
/// over the group kills the two characters by orthogonality and leaves `N^2 / d_lambda`.
///
/// This is the number the plaquette-loop claim read off a `729`-pair count and typed -- `729` for the nine
/// one-dimensional irreps, `243` for the two three-dimensional ones -- and now it is `N^2/d` in general.
#[maph(subject = crate::subject::Algebra)]
fn the_commutator_sum_is_the_order_over_the_dimension() {
    let elements = TheMonomialGroupCloses::elements();
    let table = multiplication_table(&elements);
    let inverses = inverse_table(&elements);

    let mut lambda = 0usize;
    while lambda < 11 {
        let mut counts = [0i64; 3];
        let mut left = 0usize;
        while left < 27 {
            let mut right = 0usize;
            while right < 27 {
                let commutator = table[table[table[left][right]][inverses[left]]][inverses[right]];
                let exponent = character_exponent(lambda, commutator);
                if exponent >= 0 {
                    counts[exponent as usize] += 1;
                }
                right += 1;
            }
            left += 1;
        }
        assert!(
            same_elem(
                &from_counts(&counts).scale(dimension_of(lambda) * dimension_of(lambda)),
                &whole(27 * 27)
            ),
            "the commutator sum is not the order over the dimension"
        );
        lambda += 1;
    }
}

/// A polynomial in `q` of degree at most eighteen, with cyclotomic coefficients.
type Polynomial = [Zeta3; 19];

/// The product of two of them.
const fn multiply_polynomials(left: &Polynomial, right: &Polynomial) -> Polynomial {
    let mut out = [zero(); 19];
    let mut a = 0usize;
    while a < 19 {
        let mut b = 0usize;
        while a + b < 19 {
            out[a + b] = out[a + b].add(&left[a].multiply(&right[b]));
            b += 1;
        }
        a += 1;
    }
    out
}

/// The conjugacy classes, as members and size, for each of the twenty-seven elements.
///
/// This is the cache. A class function has one value per **orbit**, not one per element, so a sum over the group is a
/// sum over the classes with the orbit sizes as multiplicities. The orbits are computed once by search and reused.
const fn conjugacy_classes(
    table: &[[usize; 27]; 27],
    inverses: &[usize; 27],
) -> [([usize; 27], usize); 27] {
    let mut out = [([0usize; 27], 0usize); 27];
    let mut index = 0usize;
    while index < 27 {
        let mut members = [0usize; 27];
        let mut count = 0usize;
        let mut conjugator = 0usize;
        while conjugator < 27 {
            let conjugate = table[table[conjugator][index]][inverses[conjugator]];
            let mut seen = false;
            let mut seen_index = 0usize;
            while seen_index < count {
                if members[seen_index] == conjugate {
                    seen = true;
                }
                seen_index += 1;
            }
            if !seen {
                members[count] = conjugate;
                count += 1;
            }
            conjugator += 1;
        }
        out[index] = (members, count);
        index += 1;
    }
    out
}

/// The two-by-one link sum, with the two inner sums done over conjugacy classes instead of elements.
///
/// The plaquettes are `P_0 = a d a^-1 c^-1` and `P_1 = b c b^-1 d^-1`, and by cyclic invariance of the trace
///
/// ```text
///   P_0  =  d (a^-1 c^-1 a)      so summing a is summing over the class of c^-1
///   P_1  =  c (b^-1 d^-1 b)      so summing b is summing over the class of d^-1
/// ```
///
/// and once `c` and `d` are fixed the two sums are independent. So `27^4 = 531441` configurations collapse to
/// `27^2` pairs times the two orbit sizes -- `27^3` in the worst case, and `27^2 (3 + 3 + 100)` in practice, because
/// the group has three classes of size one and eight of size three. Same number, 27 times fewer terms.
const fn two_by_one_link_sum() -> [i64; 19] {
    let elements = TheMonomialGroupCloses::elements();
    let table = multiplication_table(&elements);
    let inverses = inverse_table(&elements);
    let classes = conjugacy_classes(&table, &inverses);

    let mut counts = [0i64; 19];
    let mut c = 0usize;
    while c < 27 {
        let (c_class, c_size) = classes[inverses[c]];
        let c_repeat = 27 / c_size as i64;
        let mut d = 0usize;
        while d < 27 {
            let (d_class, d_size) = classes[inverses[d]];
            let d_repeat = 27 / d_size as i64;

            // the sum over a, as a count of each action
            let mut left = [0i64; 10];
            let mut u = 0usize;
            while u < c_size {
                left[action_of(&elements[table[d][c_class[u]]])] += c_repeat;
                u += 1;
            }

            // the sum over b, likewise
            let mut right = [0i64; 10];
            let mut v = 0usize;
            while v < d_size {
                right[action_of(&elements[table[c][d_class[v]]])] += d_repeat;
                v += 1;
            }

            let mut p = 0usize;
            while p < 10 {
                let mut q = 0usize;
                while q < 10 {
                    counts[p + q] += left[p] * right[q];
                    q += 1;
                }
                p += 1;
            }
            d += 1;
        }
        c += 1;
    }
    counts
}

/// The two-by-one lattice agrees with its character sum, coefficient by coefficient.
///
/// This is the smallest lattice where a link is **shared**: four links, two plaquettes, and both vertical links sit in
/// both plaquettes. The character sum is
///
/// ```text
///   Z(q)  =  N^2 sum over irreps of  c_lambda(q)^2 / d_lambda^2
///   c_lambda(q) = sum over the group of  q^(6S) conj(chi_lambda)
/// ```
///
/// which is `N^4 sum over irreps of (f_lambda/d_lambda)^2` for `f_lambda = c_lambda/N`. Two independent
/// computations: one walks the link space, the other walks the representation list.
///
/// The link space is walked with the orbits folded in, which is what makes this a claim rather than a test: the
/// summand is a class function in each link, `27^4` becomes `27^3` terms, and const evaluation takes that. The test
/// below is the one that walks all `531441` and checks the fold against it.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_two_by_one_lattice_agrees_with_its_character_sum() {
    let elements = TheMonomialGroupCloses::elements();
    let counts = two_by_one_link_sum();

    // the fold is still the whole link space
    let mut walked = 0i64;
    let mut degree = 0usize;
    while degree < 19 {
        walked += counts[degree];
        degree += 1;
    }
    assert!(walked == 531441, "the folded sum lost configurations");

    // and the representation list
    let mut total = [zero(); 19];
    let mut lambda = 0usize;
    while lambda < 11 {
        let mut coefficient = [zero(); 19];
        let mut element = 0usize;
        while element < 27 {
            let exponent = action_of(&elements[element]);
            coefficient[exponent] =
                coefficient[exponent].add(&character_at(lambda, element).conjugate());
            element += 1;
        }
        let squared = multiply_polynomials(&coefficient, &coefficient);
        let dimension = dimension_of(lambda);
        let factor = 27 * 27 / (dimension * dimension);
        let mut degree = 0usize;
        while degree < 19 {
            total[degree] = total[degree].add(&squared[degree].scale(factor));
            degree += 1;
        }
        lambda += 1;
    }

    let mut degree = 0usize;
    while degree < 19 {
        assert!(
            same_elem(&total[degree], &whole(counts[degree])),
            "the two-by-one character sum disagreed with the folded link sum"
        );
        degree += 1;
    }
}

/// The fold is the plain sum: the same `27^4` walk, compared coefficient by coefficient.
///
/// A fold that no one walks out in full is an assumption. This is the test that rules it out, and it is a test rather
/// than a claim only because const evaluation will not take `531441` steps -- the `long_running_const_eval` lint
/// fires and the build stops. At run time it takes eighty milliseconds.
#[cfg(test)]
mod enumeration {
    use super::*;

    #[test]
    fn the_plain_link_sum_is_the_folded_one() {
        let elements = TheMonomialGroupCloses::elements();

        // the link space: P_0 = a d a^-1 c^-1 and P_1 = b c b^-1 d^-1

        let mut counts = [0i64; 19];
        let mut a = 0usize;
        while a < 27 {
            let a_inverse = elements[a].inverse();
            let mut b = 0usize;
            while b < 27 {
                let b_inverse = elements[b].inverse();
                let mut c = 0usize;
                while c < 27 {
                    let c_inverse = elements[c].inverse();
                    let mut d = 0usize;
                    while d < 27 {
                        let first = elements[a]
                            .mul(&elements[d])
                            .mul(&a_inverse)
                            .mul(&c_inverse);
                        let second = elements[b]
                            .mul(&elements[c])
                            .mul(&b_inverse)
                            .mul(&elements[d].inverse());
                        counts[action_of(&first) + action_of(&second)] += 1;
                        d += 1;
                    }
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }

        // and the fold, which walks the orbits instead of the elements
        let folded = two_by_one_link_sum();

        let mut degree = 0usize;
        while degree < 19 {
            assert!(
                folded[degree] == counts[degree],
                "the fold disagreed with the plain sum at q^{degree}"
            );
            degree += 1;
        }
    }
}
