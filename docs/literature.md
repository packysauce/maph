# 📚 what the literature says, and how much of it we can stand on

The question that produced this page: *octonions and the constituent pieces of the Riemann
hypothesis -- has anyone done that?*

Short answer: **the geometry is real and thirty-eight years old; the zeta-function extension is
not.** The spheres are a theorem. "Octonions prove RH" is a genre of preprint, and the reputable
papers say something narrower and more interesting.

## ✅ tier 1: refereed, and directly load-bearing

| source | what it gives us | where we use it |
|---|---|---|
| **Datta, Nag**, *Zero-Sets of Quaternionic and Octonionic Analytic Functions with Central Coefficients*, Bull. London Math. Soc. **19** (1987) 329-334. `10.1112/blms/19.4.329` | The zero set of a quaternionic or octonionic analytic function with **central (real) coefficients** is a disjoint union of codimension-two spheres in `R^4`/`R^8` plus real points. And the `n`th roots of a **non-real** quaternion are `n` distinct points. | `quaternion::ZerosArriveInSpheres`, `quaternion::OnlyRealTargetsForgetTheDirection`, `octonion::ZerosArriveInSixSpheres` |
| **Gentili, Stoppato, Struppa**, *Regular Functions of a Quaternionic Variable*, Springer 2013; 2nd ed. 2022. `10.1007/978-3-031-07531-5` | Slice regularity: the function theory that makes "analytic with real coefficients" a precise phrase, and the power-series representation our `q^n = A(a,b) + B(a,b)u` argument is a special case of. | `quaternion::RealCoefficientsIgnoreTheDirection` |
| **Ghiloni, Perotti**, *Slice regular functions in several variables*, Math. Z. (2022). `10.1007/s00209-022-03066-9` | The several-variable theory over **quaternions and octonions both**, including the real dimension of zero sets of polynomials in each case. | `octonion::ZerosArriveInSixSpheres` |
| **Ghiloni, Moretti, Perotti**, *Continuous slice functional calculus in quaternionic Hilbert spaces*, Rev. Math. Phys. **25** (2013). `10.1142/s0129055x13500062` | The **spherical spectrum**: a normal operator on quaternionic Hilbert space has a spectrum that is a union of spheres. That is where spheres show up on the operator side, i.e. the Hilbert-Polya side. | the shape of [`docs/not-yet.md`](not-yet.md), not a proof |
| **Voight**, *Quaternion Algebras*, GTM 288, Springer 2021 (open access), ch. 29. `10.1007/978-3-030-56694-4_29` | The rigorous arithmetic statement: zeta functions attached to **central simple algebras** over global fields have analytic continuation and a functional equation. This is a zeta *of a quaternion algebra* -- an arithmetic object with Euler factors, not a zeta with a quaternionic argument. | the honest boundary of what "zeta over quaternions" can mean |
| **Westbury**, *Hurwitz' theorem on composition algebras*. `10.48550/arxiv.1011.6197` | Hurwitz: a composition algebra has dimension 0, 1, 2, 4 or 8, via the Boos-Rost diagrammatic proof. | `answer::HurwitzBoundsDivisionNotDimension` |
| **Kaplansky**, *Infinite-Dimensional Quadratic Forms Admitting Composition*, Proc. AMS **4** (1953). `10.1090/s0002-9939-1953-0059895-7` | Even infinite dimension does not rescue the list. | `answer::HurwitzBoundsDivisionNotDimension` at sixteen is the door closed, not a dimension missed |

## 🧮 tier 2: a hypercomplex zeta, done honestly

- **Sebbar, Struppa, Vajiac, Vajiac**, *A Zeta Function for Multicomplex Algebra*
  (`10.48550/arxiv.1601.04785`). A Dedekind-like zeta for multicomplex numbers, and because that
  algebra has idempotents, the zeta **factors** into a product of ordinary zetas over Gaussian
  rationals.

The lesson is the one we would want anyway: when a hypercomplex algebra is commutative and splits
into idempotents, the zeta does not become a new object -- it becomes finitely many old objects in
a product. Spheres only appear where the coefficients cannot see the direction.

## ⚠️ tier 3: preprints that claim octonions and the hypothesis

Read as claims, not results. All three are unreferenced by the tier-1 literature.

- **Pogorui, Sarana, Franovsky**, *The zeta function of some algebraic variables*, Open J. Math.
  Sci. (2026), `10.30538/oms2026.0319`. Abstract claims to extend zeta to finite-dimensional
  **commutative** algebras *and* to prove the nontrivial zeros of the **quaternionic** zeta are
  spherical. The quaternions are not commutative, so the two halves of that abstract cannot both
  be about the same construction as stated.
- **Araar**, *A Note on the Fueter Transform of the Riemann Xi-Function and the Zeros of Xi'*
  (Zenodo, 2026), `10.5281/zenodo.23134892`. Slice-extends `xi` to the quaternions, where each zero
  becomes a 2-sphere -- which is exactly the tier-1 geometry -- and then applies the Fueter map.
  The first half is Datta-Nag restated; the second half is not something this repository can check.
- **de Oliveira**, two Zenodo preprints (2026) constructing "`O_zeta`" with an `E8` dark sector,
  a mass gap, and a proof of the generalised hypothesis. No theorem in either is stated in a form
  that can be falsified, so nothing here is usable.

## 🚧 what does not exist

There is **no refereed extension of zeta's argument to the octonions**, and the reasons are not
laziness:

1. **No function theory worth the name.** Slice-regular and ordered-series theory works, and that
   is enough for polynomials and power series. It is not enough for a meromorphic continuation,
   because a continued zeta is not a power series in the variable -- it is a statement about a
   specific complex function and its Euler product.
2. **The interesting zeros are not on a slice where the series converges.** `Re s = 1/2` is outside
   the half-plane of absolute convergence `Re s > 1`, so a slice-wise definition of `zeta(q)` gives
   you the wrong function at exactly the place you care about.
3. **Non-associativity blocks the usual tricks.** No associativity means no general matrix
   representation, so the `r q conj(r)` conjugation that makes every slice a rotated copy has to be
   replaced by the automorphism group, which for the octonions is the exceptional group `G2`.

So: the **spheres are a theorem**, the **hyperplane is a corollary of a reflection**, and the
**zeta stays a complex function**. What we have is the geometry, cited and checked.

## 🌀 the curl along the cones

A fair question: does anyone say that the circulation of the phase along a cone-shaped region is
what constrains the zeros? The answer is a no and two yeses.

**No -- nobody calls it curl.** I could not find a paper that frames a zero-free region as a
restriction on circulation. What exists is the same idea under three much older names:

| name | what it computes | shape |
|---|---|---|
| **argument principle** | `(1/2 pi i) ∮ f'/f = zeros - poles`, an integer | circulation of the phase |
| **Littlewood's lemma** | zeros in a rectangle from `(1/2 pi) ∮ log |f|` around the boundary | flux of the log |
| **Jensen's formula** | zeros in a disk from the boundary average of `log |f|` | flux, round version |

Iwaniec, *Analytic Number Theory Revealed* (AMS, 2019), has a chapter called **The Littlewood
lemma** next to one called **The zero-free region and the PNT**, which is the right place to see
the two halves side by side.

**Yes -- the cones are real, and they are horns.** The classical zero-free region is
`Re s > 1 - c / log(q(2 + |t|))`, which near `s = 1` is exactly a horn opening to the right:
distance from the one-line times height stays above a constant. That is what
[`complex::OutsideHorn`](../crates/maph/src/structure/complex.rs) encodes, and it is the cone the
question is about.

**Yes -- but the exclusion is positivity, not circulation.** The step that actually keeps zeros
out of the horn is the cosine inequality

```text
  3 + 4 cos(theta) + cos(2 theta)  =  2 (1 + cos(theta))^2  >=  0
```

applied to `Re log L(s, chi)` at `s = sigma`, `sigma + i t`, `sigma + 2 i t` (the "3-4-1"
inequality, de la Vallée Poussin). It is a statement about **real parts** -- a flux, not a
circulation. Circulation tells you how many zeros are inside a loop; positivity is what tells you
the loop's inside is empty.

So the honest summary is one line: **circulation counts, positivity excludes.** The cone is
carved by the second and audited by the first. [`circulation`](../crates/maph/src/analysis/circulation.rs)
holds the arithmetic half: turns are integers, they add when functions multiply, a zero of order
`n` turns the phase `n` times, and a loop with no circulation holds no zeros.

The vortex you can see in the domain colouring -- the wreath around each zero -- is precisely the
first of those facts, and it is why a zero is never a "flat spot" in the picture but always a
pinwheel.

## 🌀 the little vortex in the valley

The picture: a dip in `|zeta|` is a zero, and in the colouring it is a **pinwheel** -- the phase
comes back one whole turn later. Somebody did put a tool there, and it does something.

**It is a root-finder.** The argument principle turns "how many zeros are in this box" into
"how many times does the phase wind around its boundary", and that integer is exact in floating
point arithmetic as long as the boundary stays away from the zeros.

- **Delves & Lyness**, *A numerical method for locating the zeros of an analytic function*,
  Math. Comp. **21** (1967) 543-560. `10.1090/s0025-5718-1967-0228165-4`. The origin of the
  count-then-subdivide algorithm, and cited three hundred times since.
- **Li**, *On locating all zeros of an analytic function within a bounded domain by a revised
  Delves/Lyness method*, SIAM J. Numer. Anal. **20** (1983). `10.1137/0720058`.
- **Ioakimidis & Anastasselou**, J. Comput. Phys. (1985) `10.1016/0021-9991(85)90125-1`, and
  **Anastasselou**, IMA J. Numer. Anal. (1986) `10.1093/imanum/6.3.337`, comparing it with the
  Burniston-Siewert approach.
- Still alive: an adaptive parallel version computing over 2.5 million certified zeros of the
  partial sums of zeta (Research Square preprint, 2026, `10.21203/rs.3.rs-9442949/v1`).

**It certifies, which is the part that matters.** For zeta the count along the critical line has
a name -- `S(T) = (1/pi) arg zeta(1/2 + i T)`, the continuous argument -- and **Turing's method**
(Turing, *Some calculations of the Riemann zeta-function*, 1953) is what turns a computed list of
zeros into a proof that the list is *complete*: bound the wobble, and the count settles the rest.
Every large-scale verification rests on that, and the modern ones (Platt; Platt and Trudgian) are
bigger versions of the same argument.

**It does arithmetic, not just bookkeeping.** The wobble is not a diagnostic leftover: `S(T)` is
the error term in the prime counting formula, and the hypothesis is equivalent to
`S(T) = O(log T)`. So the little vortex's accumulated phase is the same quantity that makes the
primes wobble.

**And the twins are where the tool stops.** A zero off the line brings a twin at `1 - conj(that)`
by the functional equation, and a loop around both counts **two** -- identical to two separate
on-line zeros. The count certifies a total, never a placement;
[`circulation::TwinPairCountsTwo`](../crates/maph/src/analysis/circulation.rs) says exactly that.
Getting from a total to a placement is the pairing argument, and no winding number does it for
you.

**The physics analogy is real but descriptive.** Berry has written on both sides of it -- phase
singularities in optics and the Riemann zeros (*Three quantum obsessions*, Nonlinearity **21**,
2008, `10.1088/0951-7715/21/2/t02`) -- and the Nye-Berry theory of wavefront dislocations is the
legitimate home of "vortices in a complex field". It is an analogy about pictures, not a route to
a proof.

**And the failure mode, for the record.** The exact image -- a self-inverting toroidal vortex with
the critical line as its mirror axis, zeros as nodes of destructive interference -- has been
published as a would-be proof (SSRN, 2026). It is a conjecture with a picture attached. The
picture is the good part; the proof is missing.

## 📏 who has actually bounded the wobble

A fair challenge: does bounding `S(T)` narrow anything, and has anyone done it? It narrows
**nothing** -- and that is the point. A bound on `S` and a bound on `psi(x) - x` are the same
information in two coordinates, so there is nothing to narrow; the bound *is* the statement. What it
does do is three concrete jobs, and each has a literature.

### 1. it certifies computed zero lists -- the load-bearing use

Turing's method takes an explicit inequality `|S(t)| <= a + b log t` plus a computed list and returns
a **proof that the list is complete**. A measured maximum cannot do this: a computation only knows the
heights it looked at, and a bound has to cover the gaps
([`gradient::SampledMaxIsNotABound`](../crates/maph/src/analysis/gradient.rs)). So every zero
verification rests on an inequality, and improving the constant improves every verification.

| source | what it gives | status |
|---|---|---|
| **Trudgian**, *An improved upper bound for the argument of the Riemann zeta-function on the critical line*, Math. Comp. **81** (2012) `10.1090/s0025-5718-2011-02537-8` | `|S(t)| <= 0.1013 log t` for large `t`, plus the explicit two-constant form | refereed, 12 citations |
| **Trudgian**, *... II*, J. Number Theory (2014) `10.1016/j.jnt.2013.07.017` | the next improvement | refereed, 44 citations |
| **Amberger**, *Bounding the integral of the argument of the Riemann zeta function* (2025) `10.48550/arxiv.2512.23064` | bounds `|S_1(t_2) - S_1(t_1)|`, the quantity Turing's method actually consumes | preprint |
| **Brent, Platt, Trudgian**, *Accurate estimation of sums over zeros*, Math. Comp. **90** (2021) `10.1090/mcom/3652` | sums over ordinates computed with rigorous error | refereed |
| **Simonič**, *Explicit zero density estimate near the critical line*, JMAA (2020) `10.1016/j.jmaa.2020.124303` | how densely zeros can crowd, explicitly | refereed, 22 citations |

### 2. it is the sharpest equivalent statement anyone has

Littlewood's `S(T) = O(log T / log log T)` is *equivalent* to the hypothesis, so a bound on the wobble
is not a means to an end -- it is the end, restated in the form that proofs actually use. Nearly every
"assuming RH" theorem in the subject is proved by establishing an `S`-bound and integrating it.

### 3. and the gradient bounds are a live field too

The same is true of `Re(zeta'/zeta)`, one derivative up:

| source | what it gives |
|---|---|
| **Leong**, *Explicit estimates for the logarithmic derivative and the reciprocal of the Riemann zeta function*, J. Number Theory (2026) `10.1016/j.jnt.2026.01.007` | `|zeta'/zeta|` and `|1/zeta|` explicit near `sigma = 1`; and `1/zeta << (log t)^{2/3} (log log t)^{1/4}` unconditionally in the Korobov-Vinogradov region |

That last one is the shape of the whole method: a zero-free region converts into a bound on `1/zeta`,
which is a bound on the *slope* of the logarithm, which integrates into a bound on the count. Exactly
the chain in [error-terms](error-terms.md), with real constants.

### what it does not do

No bound on `S(T)` says anything about **where** a zero is. Only information about real parts does
that. Bounding the wobble is the currency of the subject, not a mint: it buys certified counts and
conditional theorems, and it does not buy the hypothesis.

## 🧭 the language the algebra claims are written in

A different question from the rest of this page, and the same test: what can we stand on? The
`rotor`, `gauge` and `operators` modules do not invent the language they use. Three papers are the
founding and working statements of it, and each is carried as a `cite(...)` on the claim that rests
on it, so `maph cites` is where the mapping lives and this table is written from it rather than
from memory.

| source | what it gives us | where we use it |
|---|---|---|
| **Hestenes**, *A Unified Language for Mathematics and Physics*, in *Clifford Algebras and Their Applications in Mathematical Physics* (NATO ASI Series C, **183**), Reidel, 1986, pp. 1-23. `10.1007/978-94-009-4728-3_1` | The founding statement: one algebra, with the complex numbers, quaternions, matrices and spinors as subalgebras of it rather than separate languages. | `gauge::the_weak_group_is_the_unit_quaternions` -- `SU(2)` *is* the unit quaternions, not merely isomorphic to a matrix group |
| **Gull, Lasenby, Doran**, *Imaginary numbers are not real -- the geometric algebra of spacetime*, Found. Phys. **23** (1993) 1175-1201. `10.1007/BF01883676` | Spacetime algebra: the unit imaginary is a bivector, a rotation is a rotor `exp(-B theta/2)`, and the belt trick is the spinor's double cover. | `rotor::HalfAngle` (the half-angle is structural), `rotor::BeltTrick` (four half turns, not two) |
| **Lasenby, Lasenby, Doran**, *A unified mathematical language for physics and engineering in the 21st century*, Phil. Trans. R. Soc. A **358** (2000) 21-39. `10.1098/rsta.2000.0517` | The same language outside physics: a rotor is a single-valued working representation of a rotation, not a matrix with a redundancy to quotient away. | `rotor::SingleValued` -- the gate that refuses a rotor which is a whole number of turns |

The `/2` in `exp(-B theta/2)` is the load-bearing detail, and it is why the rotor module is
arithmetic rather than prose. Halving a turn forces a doubled denominator into the type, so the
double cover stops being an anecdote about a belt and becomes two integers that can be wrong.

What none of the three proves -- and what this repository therefore does not claim -- is that a
geometric algebra is *necessary*. They argue it is one language, used efficiently. The claims here
check only that the arithmetic of that language closes: the norm that the quaternion action
preserves, the half in the rotor, the spinor's four half turns, and `2 x 2 = 3 + 1`. The case for
the language is their argument, cited; the closure is ours, checked.

