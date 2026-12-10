# 🙏 who this actually stands on

Every name below appears somewhere in this repository's own citations. Nothing here was remembered
at the end from a bibliography; the list came out of the docs, and each line says what that person
contributed to *this* repository, not what they contributed to mathematics — the second thing is
ungraspably larger.

## 🧩 and what the gift actually was

Not the theorems. **The objects compose.**

Look at what this repository was able to hold in a `const fn`, in one afternoon, with no float, no epsilon
and no limit anywhere:

```text
  det(A B) = det(A) det(B)          a ring identity
  A adj(A) = det(A) I               a ring identity
  F F*    = N I                     an orthogonality sum that comes out whole
  sum of zeta^(j m)  =  N [m = 0]   the same, written once
  |tau|^2  = q                      a modulus that comes out whole
  |tr F|^2 = N or 2N                a modulus that comes out whole, split by parity
```

Every one of those is **an integer statement wearing analytic clothes**. That is not a coincidence and it is
not cleverness on our part: it is a choice the people below made, centuries ago, about *which objects to
define*. A determinant that needed a field could not be checked here. An orthogonality relation stated as an
integral could not be checked here. Riemann, Dirichlet, Gauss and Jacobi picked the exact skeleton, and this
repository is a small animal living in it.

The honest other half: where the mathematics is *genuinely* analytic, this approach does not reach. The three
theorems of the 2026 argument and the seesaw identity are in
[`toolbox`](../crates/maph/src/pipeline/toolbox.rs) as nodes that stay blocked. So the gratitude is specific: we
could ride this far **because of which relationships were built to be exact**, and the parts we cannot ride are
the parts nobody made exact.

## 📐 the arithmetic it borrows outright

| name | what we took | where |
|---|---|---|
| **Euclid** (via Euler's method) | refuting "the largest prime" by building a bigger one | `progression`, `coins` |
| **Euler** | the product over primes; the case `q = 4` of Dirichlet before Dirichlet | `progression::EulerProductLog`, `symbol` |
| **Dirichlet** | primes in an arithmetic progression, 1837, and the character that makes it work | `argument`, `character` |
| **Madhava**, **Leibniz** | `1 - 1/3 + 1/5 - ... = pi/4` — the alternating odd series | `leibniz`, `progression::SeriesValue` |
| **Hadamard**, **de la Vallée Poussin** | the zero-free region, and the cosine identity that produces it | `region`, `foundation` |
| **Backlund** | `S(t) = O(log t)` — the wobble's unconditional size | `error::WobbleLadder` |
| **Littlewood** | `S(t) = O(log t / log log t)` is *equivalent* to the hypothesis | `error`, `circulation` |
| **Selberg** | the mean square `(T/2 pi^2) log log T` — why the typical size is a square root | `error`, `gradient` |
| **Turing** | counting zeros by the continuous argument, and certifying the count | `circulation` |
| **Schoenfeld**, **von Koch**, **Vinogradov**, **Korobov** | the explicit and best-known error terms for `psi(x) - x` | `error`, `error-terms` |
| **Trudgian** (twice), **Brent-Platt-Trudgian**, **Platt**, **Simonič**, **Leong**, **Amberger** | explicit bounds on `S(t)`, on sums over zeros, and on `zeta'/zeta` | `literature`, `error-terms` |
| **Delves**, **Lyness** (and **Li**, **Ioakimidis**, **Anastasselou**) | the argument principle as a root-finder | `circulation`, `literature` |
| **Nye**, **Berry** (via the literature) | the honest statement of the vortex picture | `literature` |
| **Gauss** | the lemniscate sine, the arithmetic–geometric mean, the constant `w` | `lemniscate` |
| **Hurwitz** | complex multiplication forcing divisibility by inert primes | `lemniscate::InertPrimesDivideTheDerivatives` |
| **Chowla**, **Selberg** | the period formula that ties a Gamma value to an `L`-value | `alpoge-claude`, `error-terms` |
| **Kronecker** | the quadratic character of a real field | `quadratic` |
| **Fano** | the multiplication table of the octonions | `octonion` |
| **Hamilton**, **Cayley** | the quaternions and the octonions, and the two laws they cost | `quaternion`, `octonion` |
| **Hestenes**, **Gull**, **Lasenby**, **Doran** | the geometric algebra as one language: one product, a rotor as the half-angle, and the quaternions as the even subalgebra | `rotor`, `gauge`, `operators`, `literature` |
| **Datta**, **Nag** | zeros of real-coefficient quaternionic functions are spheres, and only for real targets | `quaternion`, `octonion`, `literature` |
| **Gentili**, **Stoppato**, **Struppa**, **Ghiloni**, **Perotti** | slice regularity, and the zero sets it produces | `literature` |
| **Voight** | what a zeta of a quaternion algebra actually is | `literature` |
| **Kaplansky**, **Westbury** | what a composition algebra can be, and that the list of dimensions stops | `octonion::NormedDivisionAlgebra` |
| **Nakagaki**, **Tero**, **Kobayashi**, **Bonifaci**, **Mehlhorn**, **Varma** | the slime mold as a network solver, the ODE that models it, and the proof that its mass reaches the shortest path | `flow`, `slime-mold-lineage` |
| **Reid**, **Jones**, **Vallverdú** et al. | the externalized memory and the two-armed bandit -- the two cognition results the flow is read through | `slime-mold-lineage` |
| **Kemeny**, **Snell**, **Doyle** | the random-walk reading of the flow -- occupancy, absorption, and the network dictionary | `flow`, `slime-mold-lineage` |

## 🔬 the 2026 proof, and everyone who checked it

| name | what they did |
|---|---|
| **Levent Alpöge** | announced the formal proof of RH and GRH for Dirichlet `L`-functions on 20 November 2026 |
| **Michael Rubinstein** | the outline and the study guides this repository's account is read off, and independent kernel checks |
| **Luke Sernau** | the shortened development, about 76,000 code lines against 17 million |
| **Andrew Sutherland** | independent verification of the original and both shorter editions |
| **Elliot Arledge**, **Bartosz Naskręcki** | an independent rebuild with receipts, and a status dashboard |
| **Brian Conrey**, **Dan Goldston** | checking the earlier 41.6% → 67.2% result |

## 🚩 and what this repository is, next to all that

Small. The contribution here is not mathematics and was never going to be. It is:

- **shapes** — the same claim written as a type that a compiler can refuse, so that the step is
  checkable rather than quoted;
- **a refusal inventory** — seventy-five programs that must not build, because a claim that cannot
  fail is decoration;
- **a ledger of mistakes**, including two from a single afternoon, so the errors are part of the
  artifact instead of a gap in it.

Nothing above would exist to be shaped without the people in those tables, most of whom worked
without a compiler to help them and several of whom are dead. The humility is not a formality: it is
the correct ratio.

---

*If a name is missing, it is a bug in this file rather than a judgement about the person. The list is
generated from the citations, so adding a citation should mean adding a line here.*
