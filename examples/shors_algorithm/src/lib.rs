//! Shor's algorithm, as far as arithmetic reaches.
//!
//! **Statement.** An odd composite `N` is factored by the **period** of `a^k mod N`: when the
//! order `r` of a unit `a` is even and `a^(r/2)` is not `-1`, the numbers
//! `gcd(a^(r/2) - 1, N)` and `gcd(a^(r/2) + 1, N)` are the factors.
//!
//! **Source.** Shor (1994), *Polynomial-time algorithms for prime factorization and discrete
//! logarithms on a quantum computer* (FOCS 1994; SIAM J. Comput. 26(5), 1997), and Nielsen &
//! Chuang, *Quantum Computation and Quantum Information*, section 5.3, where the reduction is
//! Box 5.4.
//!
//! # Two theorems and one machine
//!
//! The algorithm is usually told as one quantum story. It is two theorems and a machine:
//!
//! ```text
//!   1. a period gives a factor        number theory       gcd + one congruence
//!   2. a transform reveals a period   Fourier analysis    a comb's transform is a comb
//!   3. something samples the comb     physics             a register, and a measurement
//! ```
//!
//! Steps 1 and 2 are arithmetic, and both are checked here. Step 3 is the machine, and it is
//! **cited**: this crate can say exactly what a measurement would return, and cannot make one.
//!
//! # Why the transform finds the period, in one line
//!
//! After the modular exponentiation, the first register holds the indicator of a coset of
//! `r Z` in `Z/Q`. Its discrete Fourier transform is supported on the **reciprocal lattice**
//! `(Q/r) Z`: the sum over the coset is a geometric series in `zeta_Q^(k r)`, and it vanishes
//! unless `Q/r` divides `k`. So the transform is a comb of `r` teeth, spaced `Q/r` apart, and
//! the tooth a sample lands on names the fraction `m/r`, whose denominator divides the period
//! and equals it whenever `m` is coprime to `r`.
//!
//! # The pieces, and their status
//!
//! | piece | status | the check |
//! | --- | --- | --- |
//! | the order is the period of the residues | checked | `sevens_order_is_the_period_modulo_fifteen` |
//! | half the order gives the factor | checked | `the_factor_comes_from_half_the_order` |
//! | six of eight units of 15 succeed | checked | `the_trivial_bases_are_the_only_failures` |
//! | a comb's transform is a comb | checked | `the_transform_of_a_comb_is_a_comb` |
//! | the tooth under `y/Q` names the period | checked | `the_tooth_names_the_period` |
//! | a register prepares the comb, and is measured | **cited** | Shor; Nielsen & Chuang, 5.3 |
//! | every odd composite succeeds on half its units | **cited** | Shor (1994) |
//!
//! Nothing here is a `Blank`: the algorithm is complete. What the tower lacks is a qubit, so
//! the machine is a citation where the arithmetic is a claim.

#![forbid(unsafe_code)]

use maph::gauss::Elem;
use maph::gauss::Root;
use maph::gauss::totient;
use maph::ledger::{Graph, Kind, NodeId};
use maph::ratio::gcd;

/// The proposition, in one sentence.
pub const STATEMENT: &str = "an odd composite is factored from the period of a unit modulo it";

/// What the argument stands on.
pub const SOURCE: &str =
    "Shor (1994), FOCS 1994 and SIAM J. Comput. 26(5); Nielsen & Chuang, section 5.3";

/// What the citation is worth: the algorithm is proved, and the smallest instance has been run.
pub const SOURCE_CHECK: &str = "15 = 3 x 5 was factored on a seven-qubit register (Vandersypen et al., Nature 414, 2001); \
     the circuit was compiled for 15, so the experiment demonstrates the arithmetic and not the \
     asymptotics";

/// `a^k mod n`, by squaring. Exact for every `a`, `k` whose intermediate squares fit.
pub const fn residue(a: usize, k: usize, n: usize) -> usize {
    assert!(n >= 2, "a modulus below two names no residue class");
    let mut result = 1usize % n;
    let mut square = a % n;
    let mut exponent = k;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = result * square % n;
        }
        square = square * square % n;
        exponent >>= 1;
    }
    result
}

/// The multiplicative order: the least `r` with `a^r = 1 (mod n)`, searched up to `bound`.
///
/// `None` is the honest answer for a non-unit (there is no `r` at all) and for a unit whose
/// order exceeds the bound (there is one, and this search did not reach it).
pub const fn order(a: usize, n: usize, bound: usize) -> Option<usize> {
    let mut r = 1usize;
    while r <= bound {
        if residue(a, r, n) == 1 {
            return Some(r);
        }
        r += 1;
    }
    None
}

/// The least period of the residue sequence `a^0, a^1, ...`, read off the values themselves.
///
/// A different property from [`order`]: that one asks for the first return to `1`, this one
/// asks for the least shift that leaves every value in the window fixed. For a unit they are
/// the same number, and the claim below checks that they agree.
pub const fn least_period(a: usize, n: usize, bound: usize) -> Option<usize> {
    let mut r = 1usize;
    while r <= bound {
        let mut k = 0usize;
        let mut fixed = true;
        while k + r <= bound {
            if residue(a, k + r, n) != residue(a, k, n) {
                fixed = false;
                break;
            }
            k += 1;
        }
        if fixed {
            return Some(r);
        }
        r += 1;
    }
    None
}

/// The factor certificate an order gives, or `None` when the order cannot give one.
///
/// Both refusals are the theorem's own: an odd order has no half to take, and half the order
/// landing on `-1` makes both gcds trivial.
pub const fn factor_from_period(a: usize, n: usize, r: usize) -> Option<(usize, usize)> {
    if r < 2 || r % 2 != 0 {
        return None;
    }
    let half = residue(a, r / 2, n);
    if half == 0 || half + 1 == n {
        return None;
    }
    let left = gcd(half - 1, n);
    let right = gcd(half + 1, n);
    if left <= 1 || left >= n || right <= 1 || right >= n {
        return None;
    }
    Some((left, right))
}

/// `7` has order `4` modulo `15`, and the order is the period of the residues.
///
/// Three computations of the same number: the first return to `1` among the powers, the least
/// shift that fixes the sequence, and the order read through the prime factors, which is the
/// lcm of the orders modulo `3` and `5`. They agree.
pub const fn sevens_order_is_the_period_modulo_fifteen() {
    let found = match order(7, 15, 16) {
        Some(r) => r,
        None => panic!("seven has no order modulo fifteen"),
    };
    assert!(found == 4, "seven's order modulo fifteen is not four");

    let period = match least_period(7, 15, 24) {
        Some(p) => p,
        None => panic!("the residues have no period below the window"),
    };
    assert!(period == found, "the residues' period is not the order");

    let three = match order(7 % 3, 3, 4) {
        Some(r) => r,
        None => panic!("seven's residue modulo three has no order"),
    };
    let five = match order(7 % 5, 5, 8) {
        Some(r) => r,
        None => panic!("seven's residue modulo five has no order"),
    };
    let joined = three * five / gcd(three, five);
    assert!(
        joined == found,
        "the orders modulo the factors do not lcm to the order"
    );
}

/// Half of seven's order names the two factors, and they multiply back to fifteen.
///
/// The gcds are reading one congruence: `N` divides `(h - 1)(h + 1)`, and neither factor is
/// `0 mod N`, so each shares a nontrivial piece with `N`. Trial division is the second
/// factorization, and it finds the same number.
pub const fn the_factor_comes_from_half_the_order() {
    let r = match order(7, 15, 16) {
        Some(r) => r,
        None => panic!("seven has no order modulo fifteen"),
    };
    assert!(r % 2 == 0, "the order is odd, so there is no half to take");
    let half = residue(7, r / 2, 15);
    assert!(half != 14, "half the order landed on minus one");

    let (left, right) = match factor_from_period(7, 15, r) {
        Some(pair) => pair,
        None => panic!("seven's order gave no certificate"),
    };
    assert!(left == 3, "the lower gcd is not three");
    assert!(right == 5, "the upper gcd is not five");
    assert!(
        left * right == 15,
        "the two gcds do not multiply back to the number"
    );
    assert!(
        (half - 1) * (half + 1) % 15 == 0,
        "the product is not a multiple of the number"
    );

    let mut divisor = 2usize;
    while 15 % divisor != 0 {
        divisor += 1;
    }
    assert!(
        divisor == left,
        "trial division does not find the lower gcd"
    );
}

/// Six of the eight units of fifteen give a factor, and the two failures are `1` and `-1`.
///
/// The failures must fail for the theorem's reasons — an odd order, or half the order on
/// `-1` — and the two counts must partition the units, which is `phi(15)`.
pub const fn the_trivial_bases_are_the_only_failures() {
    let mut succeed = 0usize;
    let mut fail = 0usize;
    let mut a = 1usize;
    while a < 15 {
        if gcd(a, 15) == 1 {
            let r = match order(a, 15, 8) {
                Some(r) => r,
                None => panic!("a unit has no order below the totient"),
            };
            match factor_from_period(a, 15, r) {
                Some((left, right)) => {
                    assert!(left > 1 && left < 15, "a factor came back trivial");
                    assert!(right > 1 && right < 15, "a factor came back trivial");
                    assert!(15 % left == 0 && 15 % right == 0, "a gcd is not a divisor");
                    succeed += 1;
                }
                None => {
                    assert!(
                        r % 2 == 1 || residue(a, r / 2, 15) == 14,
                        "a unit failed for a reason the theorem does not name"
                    );
                    assert!(
                        a == 1 || a == 14,
                        "a unit other than one and minus one failed"
                    );
                    fail += 1;
                }
            }
        }
        a += 1;
    }
    assert!(succeed == 6, "the success count is not six");
    assert!(fail == 2, "the failure count is not two");
    assert!(
        succeed + fail == totient(15),
        "the two counts do not partition the units"
    );
}

/// The transform of a period-`r` comb is a comb: `r` teeth, spaced `Q/r` apart.
///
/// Checked in `Z[zeta_8]`: the direct sum over the coset and the closed form agree as
/// elements of the field, at every frequency and for two different periods, and the weight
/// `|F(k)|^2` a measurement would see is `(Q/r)^2` on the teeth and zero between them. The
/// control is a set that is not a coset: its spectrum leaves the rationals, so the comb
/// structure — not the transform — is what makes the weights integers.
pub const fn the_transform_of_a_comb_is_a_comb() {
    check_comb(1, 4);
    check_comb(3, 2);
}

/// The length of the transform. Eight points, so `zeta_8` is exact.
const Q: usize = 8;

/// A coefficient buffer wide enough for `phi(8) + 1` and for a product of two elements.
const CEIL: usize = 16;

/// The field the transform lives in, spelled once: `Elem`'s ceiling is a second parameter, and
/// its default of 512 is wider than this order needs.
type Field = Elem<Root<Q, CEIL>, CEIL>;

/// The indicator of the coset `offset + r Z` in `Z/Q`: one on the coset, zero off it.
pub const fn comb(x: usize, offset: usize, r: usize) -> bool {
    assert!(r >= 1, "a coset needs a period");
    (x + r - offset % r) % r == 0
}

/// `F(k) = sum over x of f(x) zeta_Q^(k x)`, exactly, in `Z[zeta_Q]`.
pub const fn transform(k: usize, offset: usize, r: usize) -> Field {
    let mut total = Field::zero();
    let mut x = 0usize;
    while x < Q {
        if comb(x, offset, r) {
            total = total.add(&Field::root(k * x));
        }
        x += 1;
    }
    total
}

/// The closed form: `(Q/r) zeta_Q^(k offset)` on the teeth, zero between them.
pub const fn prediction(k: usize, offset: usize, r: usize) -> Field {
    assert!(
        Q % r == 0,
        "the closed form needs the period to divide the length"
    );
    if k % (Q / r) != 0 {
        return Field::zero();
    }
    let mut weight = Field::zero();
    let mut copies = 0usize;
    while copies < Q / r {
        weight = weight.add(&Field::one());
        copies += 1;
    }
    weight.multiply(&Field::root(k * offset))
}

/// Element equality, written out: `PartialEq` for `Elem` is a trait call, and a trait call is
/// not available in a `const fn`.
pub const fn same(left: &Field, right: &Field) -> bool {
    let mut index = 0usize;
    while index < CEIL {
        if left.coefficient(index) != right.coefficient(index) {
            return false;
        }
        index += 1;
    }
    true
}

/// One period, one offset, every frequency.
const fn check_comb(offset: usize, r: usize) {
    let mut teeth = 0usize;
    let mut k = 0usize;
    while k < Q {
        let direct = transform(k, offset, r);
        assert!(
            same(&direct, &prediction(k, offset, r)),
            "the direct sum and the closed form disagree"
        );
        let weight = match direct.squared_modulus() {
            Some(weight) => weight,
            None => panic!("the transform's squared modulus is not rational"),
        };
        let expected = if k % (Q / r) == 0 {
            ((Q / r) * (Q / r)) as i64
        } else {
            0
        };
        assert!(weight == expected, "the weight is not the comb's");
        if weight != 0 {
            teeth += 1;
        }
        k += 1;
    }
    assert!(teeth == r, "the support is not r teeth wide");
}

/// The control for [`the_transform_of_a_comb_is_a_comb`]: `{0, 1}` is not a coset of a
/// subgroup, and the second frequency's weight leaves the rationals, so the comb structure is
/// doing the work.
pub const fn a_two_point_set_is_not_a_comb() {
    let pair = Field::root(0).add(&Field::root(1));
    assert!(
        pair.squared_modulus().is_none(),
        "a two-point set's spectrum landed in the rationals"
    );
}

const _: () = sevens_order_is_the_period_modulo_fifteen();
const _: () = the_factor_comes_from_half_the_order();
const _: () = the_trivial_bases_are_the_only_failures();
const _: () = the_transform_of_a_comb_is_a_comb();
const _: () = a_two_point_set_is_not_a_comb();

/// The least fraction `p/q` with `q <= bound` under `y / scale`, in exact integers.
///
/// The comparison is `|y q - p scale| / (scale q)`, cross-multiplied, so no rounding and no
/// float ever enters. A tie keeps the smaller denominator.
pub const fn read_out(y: usize, scale: usize, bound: usize) -> (usize, usize) {
    assert!(
        bound >= 1,
        "a denominator bound below one names no fraction"
    );
    assert!(
        y <= scale,
        "a frequency above the scale is not a fraction of a turn"
    );
    let mut best_p = 0usize;
    let mut best_q = 1usize;
    let mut best_num = y;
    let mut q = 1usize;
    while q <= bound {
        let floor = q * y / scale;
        let mut p = floor;
        while p <= floor + 1 && p <= q {
            let num = if y * q > p * scale {
                y * q - p * scale
            } else {
                p * scale - y * q
            };
            if num * best_q < best_num * q {
                best_p = p;
                best_q = q;
                best_num = num;
            }
            p += 1;
        }
        q += 1;
    }
    (best_p, best_q)
}

/// Every tooth's fraction reads back the period it came from.
///
/// With `Q = 16` and the search bound `4 >= sqrt(15)`, every fraction `m/r` on a tooth is the
/// least one under `y/Q`, at the same denominator — for every unit of fifteen and every `m`
/// coprime to its order. This is Shor's classical readout, and it is exact: the assertions are
/// cross-multiplied integers, not comparisons of approximations.
pub const fn the_tooth_names_the_period() {
    let scale = 16usize;
    let bound = 4usize;
    let mut a = 1usize;
    while a < 15 {
        if gcd(a, 15) == 1 {
            let r = match order(a, 15, 8) {
                Some(r) => r,
                None => panic!("a unit has no order"),
            };
            let mut m = 1usize;
            while m < r {
                if gcd(m, r) == 1 {
                    let y = m * scale / r;
                    let (p, read) = read_out(y, scale, bound);
                    assert!(read == r, "the readout did not return the period");
                    assert!(
                        p * scale == y * read,
                        "the fraction is not exactly y over Q"
                    );
                    assert!(m * read == p * r, "the numerator is not m over the period");
                }
                m += 1;
            }
        }
        a += 1;
    }
}

const _: () = the_tooth_names_the_period();

/// The algorithm as a DAG: one claim, five checked legs, two citations, no blank.
pub type ArgumentGraph = Graph<8, 8>;

/// The ledger, plus the ids a reader is most likely to ask about.
pub struct Argument {
    pub graph: ArgumentGraph,
    pub statement: NodeId,
    pub machine: NodeId,
}

/// Build the argument by recording what each step needs and provides.
pub const fn build_argument() -> Argument {
    let mut graph = Graph::new();

    let statement = graph.node(
        Kind::Claim,
        "an odd composite is factored from the period of a unit modulo it",
    );
    let order = graph.node(
        Kind::Checked,
        "seven's order modulo fifteen is four, and it is the residues' period",
    );
    let half = graph.node(
        Kind::Checked,
        "gcd(7^2 - 1, 15) and gcd(7^2 + 1, 15) are three and five",
    );
    let count = graph.node(
        Kind::Checked,
        "six of the eight units of fifteen give a factor",
    );
    let comb = graph.node(
        Kind::Checked,
        "a period-r comb's transform is a comb of r teeth, spaced Q/r apart",
    );
    let readout = graph.node(
        Kind::Checked,
        "the least fraction under y/Q with denominator at most four is m/r",
    );
    let machine = graph.node(
        Kind::Cited,
        "a register prepares the coset state and a measurement samples a tooth (Shor 1994; Nielsen & Chuang 5.3)",
    );
    let every = graph.node(
        Kind::Cited,
        "for every odd composite, at least half the units give a factor (Shor 1994)",
    );

    graph.depends_on(statement, order);
    graph.depends_on(statement, half);
    graph.depends_on(statement, count);
    graph.depends_on(statement, readout);
    graph.depends_on(statement, machine);
    graph.depends_on(statement, every);
    graph.depends_on(machine, comb);
    graph.depends_on(readout, comb);

    Argument {
        graph,
        statement,
        machine,
    }
}

/// The argument, built while compiling.
pub const ARGUMENT: Argument = build_argument();

/// The argument as an indented ledger.
pub fn argument_ledger() -> String {
    ARGUMENT.graph.ledger()
}

/// The argument as Mermaid, for a graph viewer.
pub fn argument_mermaid() -> String {
    ARGUMENT.graph.mermaid()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_argument_is_a_dag_with_two_leaf_kinds() {
        let graph = &ARGUMENT.graph;
        assert_eq!(graph.len(), 8);
        assert_eq!(graph.edge_count(), 8);
        assert_eq!(graph.count(Kind::Claim), 1);
        assert_eq!(graph.count(Kind::Checked), 5);
        assert_eq!(graph.count(Kind::Cited), 2);
        assert_eq!(graph.count(Kind::Blank), 0);
        assert_eq!(graph.in_degree(ARGUMENT.statement), 6);
        assert_eq!(graph.in_degree(ARGUMENT.machine), 1);
    }

    #[test]
    fn the_computations_are_the_ones_the_tables_print() {
        assert_eq!(order(7, 15, 16), Some(4));
        assert_eq!(least_period(7, 15, 24), Some(4));
        assert_eq!(factor_from_period(7, 15, 4), Some((3, 5)));
        assert_eq!(read_out(4, 16, 4), (1, 4));
        assert_eq!(read_out(8, 16, 4), (1, 2));
        assert_eq!(read_out(12, 16, 4), (3, 4));
    }
}
