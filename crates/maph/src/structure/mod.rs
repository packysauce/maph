//! Structures: the carriers and the operations on them.
//!
//! A marker says *which* object, a trait says *what holds*, and an `impl` says *that it holds here* — the pattern
//! `algebra` establishes and every other module in this domain reuses. `units`, `su3` and `matrix` are the same idea at
//! different scales: a free abelian group, a finite group, and a ring of entries.

pub mod algebra;
pub mod bilinear;
pub mod braid;
pub mod character;
pub mod chart;
pub mod clifford;
pub mod color_lattice;
pub mod complex;
pub mod contextuality;
pub mod cord;
pub mod couplings;
pub mod cyclotomic_integers;
pub mod family;
pub mod flow;
#[cfg(feature = "std")]
pub mod forage;
pub mod gauge;
pub mod gauss;
pub mod gaussian_binomial;
pub mod gaussian_integers;
pub mod hopf;
pub mod kronecker;
pub mod laplacian;
pub mod lattice_loop;
pub mod lattice_qcd;
pub mod linear;
pub mod local_polytope;
pub mod matrix;
#[cfg(feature = "probes")]
pub mod nv0073;
pub mod octonion;
pub mod orbit;
pub mod pair;
pub mod pauli;
pub mod pga;
pub mod physics;
pub mod planes;
pub mod pow2_mask;
pub mod quadratic;
pub mod quaternion;
pub mod qubit;
pub mod roots;
pub mod rotor;
pub mod standard_model;
pub mod strobe;
pub mod su2_lattice;
pub mod su3;
pub mod thermal;
pub mod triangular;
pub mod unitary;
pub mod units;
pub mod vanishing;
pub mod wilson;
pub mod wilson_u1;
