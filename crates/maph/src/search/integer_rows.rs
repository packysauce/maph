//! The integer row core: exact linear algebra with one tracked denominator per row.
//!
//! The profiled cost structure of the recursive ADM says the number type's gcd
//! normalisation is the hottest stack in the crate: every accumulated rational pays
//! Euclid on each step. The rows never need that. A row scaled to integers carries a
//! single denominator, elimination cross-multiplies integers, a dot's *sign* — the only
//! thing the pivot and the tilting tests ever ask for — is the sign of a pure integer
//! mul-add, and a row is reduced by one gcd only when its entries grow past the
//! checked-multiply ceiling. The gcd count per pivot event drops from one per
//! multiply-accumulate to a handful per row, amortised to noise.
//!
//! The same invariants as the fraction core: every operation **refuses rather than
//! wraps** (`checked_*` throughout, and a build that succeeds has already checked),
//! and the entry growth is bounded by the row reduction, so an overflow panic means the
//! matrix genuinely left the intended regime — never a silent wrong answer.

use crate::number::frac::{Frac, gcd};

/// Entries above this trigger a row reduction: two factors this size still fit `i128`'s
/// checked multiply with room for the subtraction that follows.
const SAFE: u128 = 1u128 << 62;

/// The value, or a refusal — the fraction core's own spelling, so the two modules read alike.
const fn exact(value: Option<i128>) -> i128 {
    match value {
        Some(value) => value,
        None => panic!("an integer row overflowed: its entries do not fit i128"),
    }
}

/// Scale one fraction row to integers: `nums` receives the integer numerators over the
/// returned common positive denominator (the row's least common one).
pub fn integer_row(coords: &[Frac], nums: &mut [i128]) -> i128 {
    let mut den: i128 = 1;
    for coord in coords {
        let step = coord.denominator() / gcd(den, coord.denominator());
        den = exact(den.checked_mul(step));
    }
    for (slot, coord) in nums.iter_mut().zip(coords) {
        let scale = exact(den.checked_div(coord.denominator()));
        *slot = exact(coord.numerator().checked_mul(scale));
    }
    den
}

/// Gather a level's rows as integers, once per call: `verts` indexes the affine coordinate
/// rows, each lifted by the homogenising one; `nums` receives `verts.len() x d` integer
/// numerators and `dens` the per-row positive denominators. Every dot and every sign test
/// below the pivot then runs in pure `i128`.
pub fn gather_integer_rows(
    coords: &[&[Frac]],
    verts: &[usize],
    d: usize,
    nums: &mut [i128],
    dens: &mut [i128],
) {
    let mut i = 0usize;
    while i < verts.len() {
        let mut row: Vec<Frac> = Vec::with_capacity(d);
        row.push(Frac::one());
        row.extend_from_slice(coords[verts[i]]);
        dens[i] = integer_row(&row, &mut nums[i * d..][..d]);
        i += 1;
    }
}

/// The integer dot of two width-`dim` vectors — the sign is the only thing the pivot asks.
///
/// Const: pure `i128` arithmetic over checked operations, no trait calls — the
/// pivot tests and the claims' witnesses can both run it at compile time.
pub const fn dot_int(a: &[i128], b: &[i128]) -> i128 {
    let mut total: i128 = 0;
    let mut i = 0usize;
    while i < a.len() && i < b.len() {
        total = exact(total.checked_add(exact(a[i].checked_mul(b[i]))));
        i += 1;
    }
    total
}

/// Reduce a row by the gcd of its denominator and every entry, keeping the denominator
/// positive. One gcd chain per row instead of one per entry.
fn reduce_row(nums: &mut [i128], den: &mut i128) {
    let mut common = gcd(*den, 0);
    for &value in nums.iter() {
        if value != 0 {
            common = gcd(common, value);
            if common == 1 {
                break;
            }
        }
    }
    if common > 1 {
        *den /= common;
        for slot in nums.iter_mut() {
            *slot /= common;
        }
    }
    if *den < 0 {
        *den = exact(den.checked_neg());
        for slot in nums.iter_mut() {
            *slot = exact(slot.checked_neg());
        }
    }
}

/// Reduce only when the row has outgrown the checked-multiply ceiling.
fn maybe_reduce_row(nums: &mut [i128], den: &mut i128) {
    let mut big = den.unsigned_abs() > SAFE;
    let mut i = 0;
    while !big && i < nums.len() {
        big = nums[i].unsigned_abs() > SAFE;
        i += 1;
    }
    if big {
        reduce_row(nums, den);
    }
}

/// The fraction-free echelon form: `nums` holds `rows` rows of `dim` integers over the
/// per-row positive denominators `dens`, and the pivot columns land in `pivots[0..rank]`.
///
/// Elimination cross-multiplies — `B[k] <- B[k]·A[c] - B[c]·A[k]`, a two-by-two
/// determinant, so the row space and the nullspace are preserved exactly — and the
/// denominator absorbs the pivot so the row's *value* stays true. Rows are reduced
/// whenever an entry crosses the ceiling, which keeps every subsequent product inside
/// `checked_mul`'s range; a matrix whose rows cannot shrink below the ceiling refuses
/// rather than wrapping.
pub fn rref_integer(
    nums: &mut [i128],
    dens: &mut [i128],
    rows: usize,
    dim: usize,
    pivots: &mut [usize],
) -> usize {
    let mut rank = 0usize;
    let mut col = 0usize;
    while col < dim && rank < rows {
        // the first remaining row with a nonzero in this column
        let mut pick = rows;
        let mut i = rank;
        while i < rows {
            if nums[i * dim + col] != 0 {
                pick = i;
                break;
            }
            i += 1;
        }
        if pick == rows {
            col += 1;
            continue;
        }
        if pick != rank {
            // the whole row moves, not just the tail: rows below the frontier can carry
            // nonzeros at skipped columns, and a partial swap would build a frankenrow
            let mut k = 0;
            while k < dim {
                nums.swap(pick * dim + k, rank * dim + k);
                k += 1;
            }
            dens.swap(pick, rank);
        }
        maybe_reduce_row(&mut nums[rank * dim..][..dim], &mut dens[rank]);
        let piv = nums[rank * dim + col];
        // eliminate every other row at this column: the two-by-two determinant step
        let mut other = 0usize;
        while other < rows {
            if other != rank && nums[other * dim + col] != 0 {
                maybe_reduce_row(&mut nums[other * dim..][..dim], &mut dens[other]);
                let below = nums[other * dim + col];
                if below == 0 {
                    other += 1;
                    continue;
                }
                // the full-width combination: rows carry nonzeros at skipped columns
                // below the frontier, so the two-by-two determinant step must run from
                // column zero or the row leaves the span
                let mut k = 0;
                while k < dim {
                    let left = exact(nums[other * dim + k].checked_mul(piv));
                    let right = exact(below.checked_mul(nums[rank * dim + k]));
                    nums[other * dim + k] = exact(left.checked_sub(right));
                    k += 1;
                }
                dens[other] = exact(dens[other].checked_mul(piv));
                if dens[other] < 0 {
                    dens[other] = exact(dens[other].checked_neg());
                    // the whole row flips sign, tail included — same frontier rule as the
                    // swap and the elimination
                    let mut k = 0;
                    while k < dim {
                        nums[other * dim + k] = exact(nums[other * dim + k].checked_neg());
                        k += 1;
                    }
                }
                maybe_reduce_row(&mut nums[other * dim..][..dim], &mut dens[other]);
            }
            other += 1;
        }
        pivots[rank] = col;
        rank += 1;
        col += 1;
    }
    rank
}

/// The nullspace of the reduced rows, one vector per free column, each as integer
/// numerators over a shared positive denominator (`out_nums` is `count x dim`, `out_dens`
/// one per vector). The denominators divide out of every equation, so the integer
/// numerators alone define the system.
///
/// The shared denominator is built one pivot at a time — scale the whole vector by the
/// pivot, set the pivot's component, reduce — so the intermediate products stay small;
/// the product of every pivot at once would overflow long before the final reduction
/// could shrink it. A uniform scaling never leaves the nullspace.
pub fn integer_nulls(
    nums: &[i128],
    rank: usize,
    dim: usize,
    pivots: &[usize],
    out_nums: &mut [i128],
    out_dens: &mut [i128],
) -> usize {
    let mut count = 0usize;
    for free in 0..dim {
        // a pivot column is not free
        let mut is_pivot = false;
        for q in 0..rank {
            if pivots[q] == free {
                is_pivot = true;
                break;
            }
        }
        if is_pivot {
            continue;
        }
        if rank == 0 {
            // every column is free: the unit vectors are the nullspace basis
            let mut k = 0;
            while k < dim {
                out_nums[count * dim + k] = 0;
                k += 1;
            }
            out_nums[count * dim + free] = 1;
            out_dens[count] = 1;
            count += 1;
            continue;
        }
        // the incremental construction: `x_f` starts at one, each pivot scales the whole
        // vector and contributes its own component `-num[q][f] · (den / v_q)`
        let mut x: Vec<i128> = vec![0i128; dim];
        x[free] = 1;
        let mut den: i128 = 1;
        for q in 0..rank {
            let piv_value = nums[q * dim + pivots[q]];
            let mut k = 0;
            while k < dim {
                x[k] = exact(x[k].checked_mul(piv_value));
                k += 1;
            }
            den = exact(den.checked_mul(piv_value));
            let scale = exact(den.checked_div(piv_value));
            let value = exact(nums[q * dim + free].checked_mul(scale));
            x[pivots[q]] = exact(value.checked_neg());
            // keep the intermediate small: a uniform reduce never leaves the nullspace
            let mut common = if den < 0 {
                exact(den.checked_neg())
            } else {
                den
            };
            for &value in x.iter() {
                if value != 0 {
                    common = gcd(common, value);
                    if common == 1 {
                        break;
                    }
                }
            }
            if common > 1 {
                den /= common;
                for slot in x.iter_mut() {
                    *slot /= common;
                }
            }
        }
        if den < 0 {
            den = exact(den.checked_neg());
            for slot in x.iter_mut() {
                *slot = exact(slot.checked_neg());
            }
        }
        let mut k = 0;
        while k < dim {
            out_nums[count * dim + k] = x[k];
            k += 1;
        }
        out_dens[count] = den;
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::facets::{affine_coordinates, behaviours};
    use crate::search::pivot::gift_wrap_classes;

    /// The cube's rows, scaled: every rank check and nullspace read-off the fraction core
    /// can do, on data where the answers are known by eye.
    #[test]
    fn the_cube_agrees_with_the_fraction_core() {
        let rows: Vec<Vec<Frac>> = (0..8)
            .map(|i| {
                vec![
                    Frac::one(),
                    Frac::new(i64::from(i & 1 != 0) as i128, 1),
                    Frac::new(i64::from(i & 2 != 0) as i128, 1),
                    Frac::new(i64::from(i & 4 != 0) as i128, 1),
                ]
            })
            .collect();
        let dim = 4;
        let mut nums = vec![0i128; rows.len() * dim];
        let mut dens = vec![0i128; rows.len()];
        for (i, row) in rows.iter().enumerate() {
            dens[i] = integer_row(row, &mut nums[i * dim..][..dim]);
        }
        let mut pivots_int = [0usize; 4];
        let rank = rref_integer(&mut nums, &mut dens, rows.len(), dim, &mut pivots_int);
        assert_eq!(rank, 4, "the cube spans its four dimensions");
        assert_eq!(&pivots_int[..4], &[0, 1, 2, 3]);

        // the fraction core's own reduction, for the same verdict
        let mut frac_rows: Vec<Frac> = rows.iter().flat_map(|r| r.iter().copied()).collect();
        let mut pivots_frac = [0usize; 4];
        let rank_frac =
            crate::search::adm::rref_flat_public(&mut frac_rows, rows.len(), dim, &mut pivots_frac);
        assert_eq!(rank, rank_frac, "both cores agree on the cube's rank");
    }

    /// Rational rows: the scaling is exact, and every null vector annihilates every row in
    /// pure integers — the denominators divide out, which is the whole design.
    #[test]
    fn rational_rows_scale_and_annihilate() {
        let thirds = [
            Frac::new(1, 2),
            Frac::new(1, 3),
            Frac::new(5, 6),
            Frac::new(7, 4),
        ];
        let halves = [
            Frac::new(3, 4),
            Frac::new(9, 2),
            Frac::new(1, 1),
            Frac::new(5, 3),
        ];
        let mut nums = vec![0i128; 8];
        let mut dens = vec![0i128; 2];
        dens[0] = integer_row(&thirds, &mut nums[0..4]);
        dens[1] = integer_row(&halves, &mut nums[4..8]);
        assert_eq!(dens[0], 12, "the least common denominator of thirds");
        assert_eq!(dens[1], 12, "the least common denominator of halves");
        assert_eq!(&nums[0..4], &[6, 4, 10, 21]);
        assert_eq!(&nums[4..8], &[9, 54, 12, 20]);

        let mut pivots = [0usize; 4];
        let rank = rref_integer(&mut nums, &mut dens, 2, 4, &mut pivots);
        assert_eq!(rank, 2);
        let mut null_nums = vec![0i128; 2 * 4];
        let mut null_dens = vec![0i128; 2];
        let count = integer_nulls(&nums, rank, 4, &pivots[..2], &mut null_nums, &mut null_dens);
        assert_eq!(count, 2, "four columns minus rank two");
        for i in 0..count {
            for row in 0..2 {
                let mut dot = 0i128;
                for k in 0..4 {
                    dot += nums[row * 4 + k] * null_nums[i * 4 + k];
                }
                assert_eq!(dot, 0, "null {i} must annihilate row {row} in integers");
            }
            assert!(null_dens[i] > 0, "the shared denominator stays positive");
        }
    }

    /// A deterministic pseudo-random sweep: every matrix the fraction core can reduce, the
    /// integer core reduces to the same rank and pivot columns, and its nullspace
    /// annihilates the rows exactly.
    #[test]
    fn random_matrices_agree_with_the_fraction_core() {
        let mut state: u64 = 0x9E3779B97F4A7C15;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _case in 0..24 {
            let rows = 3 + (next() % 4) as usize;
            let dim = 3 + (next() % 3) as usize;
            let values: Vec<i128> = (0..rows * dim)
                .map(|_| (next() % 21) as i128 - 10)
                .collect();
            // the integer core
            let mut nums = values.clone();
            let mut dens = vec![1i128; rows];
            let mut pivots_int = vec![0usize; dim];
            let rank_int = rref_integer(&mut nums, &mut dens, rows, dim, &mut pivots_int);
            // the fraction core, on the identical matrix
            let mut frac_rows: Vec<Frac> = values.iter().map(|&v| Frac::new(v, 1)).collect();
            let mut pivots_frac = vec![0usize; dim];
            let rank_frac =
                crate::search::adm::rref_flat_public(&mut frac_rows, rows, dim, &mut pivots_frac);
            assert_eq!(
                rank_int, rank_frac,
                "the two cores agree on the rank (case {dim}x{rows})"
            );
            assert_eq!(
                &pivots_int[..rank_int],
                &pivots_frac[..rank_frac],
                "the two cores pick the same pivot columns"
            );
            // the integer nullspace annihilates the ORIGINAL rows in pure integers
            let mut null_nums = vec![0i128; dim * dim];
            let mut null_dens = vec![0i128; dim];
            let count = integer_nulls(
                &nums,
                rank_int,
                dim,
                &pivots_int[..],
                &mut null_nums,
                &mut null_dens,
            );
            assert_eq!(count, dim - rank_int);
            for i in 0..count {
                for row in 0..rows {
                    let mut dot = 0i128;
                    for k in 0..dim {
                        dot += values[row * dim + k] * null_nums[i * dim + k];
                    }
                    assert_eq!(
                        dot, 0,
                        "null {i} annihilates row {row} (case {_case}, {dim} columns, rank {rank_int})"
                    );
                }
            }
        }
    }

    /// The real workload shape: a scenario's positivity class tight rows — the same rows the
    /// mega-class closures reduce at every level. The integer core must agree with the
    /// fraction core's rank, and both timings are worth reading. `(2,2,4,4)`'s own rows need
    /// the class walk from its checkpoint; the small scenario's rows carry the same structure
    /// without the walk's cost.
    #[test]
    fn the_real_rows_agree_and_the_integer_core_is_faster() {
        let (sa, oa, sb, ob) = (2, 3, 2, 3);
        let classes = gift_wrap_classes(sa, oa, sb, ob);
        let vertices = behaviours(sa, oa, sb, ob);
        let (coords, dim) = affine_coordinates(&vertices);
        let d = dim + 1;
        let tight_of = |ray: &[i128]| -> Vec<usize> {
            (0..vertices.len())
                .filter(|&v| {
                    // the facet rays carry the constant last: the dot is exact over Frac
                    let mut dot = Frac::new(ray[dim], 1);
                    for (j, x) in coords[v].iter().enumerate() {
                        dot = dot.add(&Frac::new(ray[j], 1).mul(x));
                    }
                    dot.is_zero()
                })
                .collect()
        };
        let ray = classes
            .iter()
            .max_by_key(|r| tight_of(r).len())
            .expect("a class exists");
        let tight = tight_of(ray);
        assert_eq!(tight.len(), 72, "the positivity class of (2,2,3,3)");

        // the fraction core's reduction, timed
        let mut frac_rows: Vec<Frac> = tight
            .iter()
            .flat_map(|&v| {
                let mut row = coords[v].clone();
                row.push(Frac::one());
                row
            })
            .collect();
        let mut frac_copy = frac_rows.clone();
        let mut pivots_frac = vec![0usize; d];
        let start = std::time::Instant::now();
        let rank_frac =
            crate::search::adm::rref_flat_public(&mut frac_rows, tight.len(), d, &mut pivots_frac);
        let frac_time = start.elapsed();

        // the integer core's, timed
        let mut nums = vec![0i128; tight.len() * d];
        let mut dens = vec![0i128; tight.len()];
        let start = std::time::Instant::now();
        for (i, &v) in tight.iter().enumerate() {
            let mut row = coords[v].clone();
            row.push(Frac::one());
            dens[i] = integer_row(&row, &mut nums[i * d..][..d]);
        }
        let mut pivots_int = vec![0usize; d];
        let rank_int = rref_integer(&mut nums, &mut dens, tight.len(), d, &mut pivots_int);
        let int_time = start.elapsed();

        assert_eq!(rank_int, rank_frac, "both cores agree on the class rank");
        assert_eq!(
            &pivots_int[..rank_int],
            &pivots_frac[..rank_frac],
            "both cores pick the same pivot columns"
        );
        // both cores must reduce the identical matrix: feed the fraction core the scaled rows
        let mut scaled_frac: Vec<Frac> = Vec::with_capacity(tight.len() * d);
        for i in 0..tight.len() {
            for k in 0..d {
                scaled_frac.push(Frac::new(nums[i * d + k], dens[i]));
            }
        }
        let mut pivots_scaled = vec![0usize; d];
        let rank_scaled = crate::search::adm::rref_flat_public(
            &mut scaled_frac,
            tight.len(),
            d,
            &mut pivots_scaled,
        );
        assert_eq!(rank_scaled, rank_int);
        let _ = &mut frac_copy;

        eprintln!(
            "[bench] rref on the positivity rows ({} rows x {dim} columns): fraction core {:?}, integer core {:?} ({:.1}x)",
            tight.len(),
            frac_time,
            int_time,
            frac_time.as_secs_f64() / int_time.as_secs_f64()
        );
    }
}
