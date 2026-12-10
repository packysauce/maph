# 🧰 the analytic toolbox: what we have, and what is missing

An inventory, not a verdict. It started as twenty-one tools; the first three extra arrived by writing down the
*rate* of each error term, the next ten by asking whether the **2026 argument's own steps** were on the table, and
the last five by asking what a node actually *waits on* — `second moment`, `linear algebra`, and the three the
functional equation needed all along (`archimedean factor`, `root number`) which it had never declared.

The counts are **not written here any more.** They were a sentence that went stale every time a tool moved; they are
in the generated [`docs/report.html`](report.html), which fails the build when it drifts.

The statuses below are **prose summaries**; the authority is the `have` column of
[`toolbox::TOOLS`](../crates/maph/src/pipeline/toolbox.rs), and the advice at the bottom is **computed** from
the `needs` edges by `maph toolbox`. Change a tool's state and the frontier moves by itself.

The `#` column is this page's own reading order, not the verb's. `maph toolbox` numbers the same tools by sorted
name and prints the mapping, so pass *its* number (`maph toolbox 23`) rather than this table's.

## 🅰️ the series itself

| # | tool | status |
|---|---|---|
| 1 | **Euler product** `zeta(s) = prod over p of (1 - p^-s)^-1` | **built**, in [`euler`](../crates/maph/src/analysis/euler.rs). Not the analytic identity -- there is no zeta here to converge -- but the counting fact underneath it: every whole number has exactly one vector of prime exponents, so the product over primes assembles each `n` once and no `n` twice. Checked at all 256 numbers of a four-prime window, for `a = 1` **and** for Liouville, so the agreement is not a check of `1 == 1`. The local factor telescopes exactly, `(1 - Ax)(1 + Ax + ... + A^(k-1)x^(k-1)) = 1 - A^k x^k`, with no limit taken. |
| 2 | **partial (Abel) summation** -- the bridge from a sum over `n` to a sum over primes | **the identity is there**: [`calculus::SummationByParts`](../crates/maph/src/analysis/calculus.rs) telescopes a sum weighted by one factor's growth into a boundary term minus a sum weighted by the other's, exactly, over every range swept. What is missing is only the analytic input -- that the weights are the von Mangoldt function and the partner is `x^s`. |
| 3 | **analytic continuation / the functional equation** | **partly**: `symbol::Gamma` exists as a symbol with three rules -- the recurrence, the factorial rule *checked against the tower's own factorial* by `GammaAtWhole`, and `Gamma(1/2) = sqrt(pi)` where Gamma and `Pi` meet -- and `complex::Reflected` reflects a point. What is missing is the *function*: no `chi(s)`, no completed zeta, no continuation |
| 4 | **meromorphic extension, poles, divisors** | **partly**: `zero::At` has the three outcomes; there is no function-with-a-divisor type |

- **what 2 would be**: `SummationByParts` exists; what is absent is the bound as a type parameter, the
  discrete analogue of `interval::WidthsAdd`.

## 🅱️ complex machinery

| # | tool | status |
|---|---|---|
| 5 | **the derivative as an operator** (product, chain, quotient rules) | **built**: [`calculus::TheProductRule`](../crates/maph/src/analysis/calculus.rs), [`calculus::TheChainRule`](../crates/maph/src/analysis/calculus.rs) and [`calculus::PowerRulePeelsOne`](../crates/maph/src/analysis/calculus.rs) act on the term representation, and [`bonnet::log_derivative`](../crates/maph/src/analysis/bonnet.rs) is the field `zeta'/zeta` as a node. Quotient is a corollary of the two, not a fourth rule |
| 6 | **`Re log` of a value at a point** (real part plus argument) | **built**: [`relog`](../crates/maph/src/analysis/relog.rs) is `Re log z = log |z|` and why it forgets the phase; [`bonnet::log_potential`](../crates/maph/src/analysis/bonnet.rs) carries `Re L = log|zeta|` and `Im L = arg zeta` together |
| 7 | **a contour integral on a rectangle** | **part**: [`contour::Polygon`](../crates/maph/src/analysis/contour.rs) walks the square exactly, [`contour::Image`](../crates/maph/src/analysis/contour.rs) carries its image, and `Image::moment` is the sampled `integral of f dz` in exact integers. What is missing is the **logarithm's** sum: nothing accumulates `log|f|` along an edge, so the flux is stated and not computed |
| 8 | **the argument principle as an integral** | **part**: the count is exact (`Image::winding` counts crossings) and a value integral exists (`Image::moment`), but neither is `integral of f'/f`. [`circulation`](../crates/maph/src/analysis/circulation.rs) proves the turns add; the join to the integral is not written |
| 9 | **Littlewood's lemma** (zeros from a boundary integral of `log |f|`) | **built**, by a route the needs list did not predict. `rh_map::the_littlewood_lemma` states the equation, and four claims are the accounting under it: `Sigma(b - beta)` is the staircase area under `N`, that area caps `N(sigma)`, the interior of the graph Laplacian sums to the flux through its boundary (`analysis::laplacian_claims`, the discrete divergence theorem), and weighting by position makes the weight the first moment of that same flux (Green's identity on a graph). What is named and not checked is the one analytic input: the source strength at a zero is `2 pi`, that is `Delta log|f| = 2 pi Sigma delta(z - rho)`. Same standing as Euler's convergence |
| 10 | **limits, continuity, uniform convergence** | **built**, as brackets rather than reals: [`limit::Nest`](../crates/maph/src/analysis/limit.rs) nests closed intervals of fractions and `ANestedFamilyIntersects` is the intersection; `the_ends_have_to_be_in_it` is the open reading giving nothing. What is absent is a real number, and the design is that the limit is the surviving bracket |

- **what 6 would be:** nothing -- it is built. What remains above it is the *function*, `zeta'/zeta` as a
  value the crate evaluates rather than a node it names.
- **what 7 would be:** the logarithm's sum. The rectangle is `contour::Polygon` and the value integral is
  `Image::moment`; what is absent is `log |f|` accumulated along an edge, which is `log2`'s brackets plus
  `interval::BracketSum`.

## 🅲 characters and `L`-functions

Corrected after being taken to task for it: this layer is much further along than the first pass said.

**what is already here**

| object | what it does |
|---|---|
| `character::Principal<Q>` | the principal character at **any** modulus, `1` on coprimes and `0` elsewhere, refusing `Q = 0` |
| `character::Multiplicative<Q, A, B>` | multiplicativity at **any** modulus |
| `character::SumsToTotient<Q, PHI>` | the sum of a character over the residues |
| `character::turn(a)` | the character valued in roots of unity, as a `ChiValue` |
| `character::ChiValue` | the **arithmetic of character values**: `multiply`, `sum_directed`, `as_point`, `same_as` |
| `character::Orthogonal<A, TOTAL>` | orthogonality, counted |
| `character::ValuesAreSigns<A>`, `period_sum`, `ModFour` and its friends | the `-4` character in full, and the period sum |
| `progression::EulerProductLog` | *the logarithm of the Euler product is the sum over prime powers* -- Euler 1737, Dirichlet 1837 |
| `progression::ZetaPole`, `BoundedAtOne`, `SeriesValue` | `log zeta` unbounded at one; `log L` bounded at one when `L(1, chi)` is not zero; the alternating odd series |

Those four `progression` items are [`Citation`] objects: each names what it says, names its source, and
names the **arithmetic core** the crate can actually check (`RegroupProduct`, `HarmonicBlocks`,
`BracketExcludesZero`, `SqueezeStaysPositive`). So the facts about `L` are present as objects even
though the function is not.

**what is still missing**

| # | tool | status |
|---|---|---|
| 11 | **the Kronecker symbol `chi_d` for a real quadratic field**, and Gauss sums | **mostly there**: [`quadratic`](../crates/maph/src/structure/quadratic.rs) has four characters (mod 3, 4, 5, 8) with their laws written once for the family, each table derived from a rule; and [`gauss`](../crates/maph/src/structure/gauss.rs) proves `|tau|^2 = q` and `tau^2 = chi(-1) q` exactly for all four, in the cyclotomic integers. Still missing: the twisted sum, multiplicativity across coprime moduli, vanishing for imprimitive characters, and any period above eight |
| 12 | **`L(s, chi)` as a function** (Euler product, continuation, the exceptional real zero) | **facts present, function absent** -- the four citations above say what is true of it; nothing holds the function |
| 13 | **uniformity in the conductor** | **partly**: [`rh_map::the_uniform_conductor_step`](../crates/maph/src/analysis/rh_map.rs) is the step; the uniformity itself is not proved |
| 14 | **Landau's dichotomy** | **partly**: [`rh_map::the_landau_step`](../crates/maph/src/analysis/rh_map.rs) is the step, and the positivity it needs is cited |

- **what 11 would be:** `Kronecker<d>` with the `d mod 4` cases and the multiplicativity rule; then
  `Orthogonality<q>` generalises what `character::Orthogonal` already counts.
- **what 12 would be:** `DirichletL<q, CHI>` carrying its product and continuation, so the four
  citations above become *lemmas about a value* instead of *statements about a name*.

## 🅳 counting and zeros

| # | tool | status |
|---|---|---|
| 15 | **`N(T)`** with the Riemann-von Mangoldt main term | **split only** -- `CountSplitsIntoMirrorAndWobble` has the shape, not the function |
| 16 | **zero-density estimates** | **missing as a count** -- `analysis::moment` has `second_moment` and `count_at_least`, so the moment exists; the density estimate over it does not |
| 17 | **mean values of `L`-functions on a line** | **inequality only** -- `gradient::MeanSquareBoundsTheValue` is the shape |

- **what 15 would be:** `ZeroCount<T_HEIGHT>` returning `(main term, wobble)`, with
  `error::WobbleLadder` already describing the sizes the wobble may take.
- **what 16 would be:** `Density<sigma, height>` -- a count of zeros to the right of `sigma`, with the
  classical estimates as cited rules and the counting done the way `progression::Progresses` counts.

## 🅴 the automorphic layer the 2026 argument adds

| # | tool | status |
|---|---|---|
| 18 | **Poisson summation** | **partly**: [`poisson::DecimationAliasesTheSpectrum`](../crates/maph/src/analysis/poisson.rs) is the aliasing identity and [`rh_map::the_poisson_step`](../crates/maph/src/analysis/rh_map.rs) is the step; the summation formula itself is not proved |
| 19 | **theta series of a lattice, and modularity** | **smallest case only** -- `lemniscate` carries one CM lattice's sigma function and its series, not modularity |
| 20 | **theta lifts along a unitary chain; the seesaw identity** | **missing** |
| 21 | **Hecke `L`-values and Euler systems** | **missing** |

## 🕸️ the graph, and what the edges say

The picture is generated, not drawn: `maph toolbox graph` writes
[`toolbox-graph.mmd`](toolbox-graph.mmd) from `toolbox::TOOLS`, so the diagram cannot drift from the table.
An edge `A --> B` means **A needs B**, so the arrows point at foundations; colours are the states the rest
of the crate already computes -- green built, blue ready, amber half-built but blocked, purple frontier,
grey blocked.

## 🕸️ the graph, and what the edges say

Each tool's `needs` is an **edge**, and the graph points one way: no tool needs itself, and nothing needs
a tool numbered after it. Three things fall out, and none of them is a preference.

### 🚪 what can be started today

The frontier is the tools **not started** whose prerequisites are all *whole*. A half-built tool counts
only if its own prerequisites are met -- `L(s, chi)` has a body of facts and still cannot be finished
before the Euler product, so calling it startable would be advice that wastes a session.

| # | tool | finishing it brings, in a chain |
|---|---|---|
| 18 | **Poisson summation** | 3 -- theta modularity, theta lifts |
| 6 | **`Re log`** (half-built) | 3 -- `N(T)`, then zero density |
| 7 | **contour integral** | 5 -- the argument principle, and the chain behind it |
| 3, 4, 10, 17 | functional equation, divisors, limits, mean values | 1 each -- edges inward, nothing outward yet |

The number is a **closure, not a step**: finishing the Euler product builds `L(s, chi)`, which builds
uniformity in the conductor, which builds Landau. Counting only the next edge would undervalue exactly
the tool the argument needs most.

### 🚧 what is waiting, and on what

| # | tool | brings | waits on |
|---|---|---|---|
| 12 | `L(s, chi)` | 4 | 1, 11 |
| 19 | theta modularity | 2 | 18 |
| 15 | `N(T)` | 2 | 6 |
| 21 | Hecke and Euler systems | 1 | 12 |
| 20 | theta lifts | 1 | 19 |
| 16 | zero density | 1 | 15 |
| 14 | Landau | 1 | 12, 13 |
| 13 | uniform conductor | 1 | 12 |
| 8 | argument principle | 1 | 7 |

### 🎯 the goal is an argument, not a constant

`maph toolbox` takes the goal as a number because the graph has none of its own: ask for nothing and the
demand is zero, nothing is heaviest, and every unbuilt tube is dead. With no argument it prints a menu of
what each goal would recommend, which makes the one input the crate cannot supply explicit:

```console
$ maph toolbox 14     # and 20, and 15
```

Same graph, same edges, three different next moves. **Which goal matters is a judgement about what the
work is for**, and it is not checkable here -- `toolbox::TheAnswerDependsOnTheGoal` and
`toolbox::TheGraphHasNoGoalOfItsOwn` are that limit written as claims rather than as a disclaimer.

### 🧭 so which edge

**Poisson summation**, now: three, and it is the root of the whole automorphic chain. `Re log` brings the
same three and is already half-built, so the pair of them is the natural next move -- one root, one
half-finished edge.

The Euler product used to be the answer here, with five behind it, and it has been built. The table
recomputed: what it unblocked is `L(s, chi)`, which now carries a whole unit of Landau's demand.

### 🔍 encoding the rate found three nodes

The list above was written for one side of the subject. Write the **rate** of each error term beside its
node and the omission shows up:

```text
  22  prime-counting error    T^(1/2)   part   --\
                                                   >--  24  explicit formula   missing
  23  wobble S(T)             log T     part   --/
```

Two error terms, two different shapes ([`rate::Shape`](../crates/maph/src/analysis/rate.rs) orders them), so
they are two nodes. The thing that joins them is the explicit formula,

```text
  psi(x) - x  =  - sum over zeros of x^rho / rho  -  log(2 pi)  -  ...
```

which is one edge in from each side. **The missing edge was a missing node**, and a node is what a graph
can act on: it is now a row with two prerequisites, and `maph toolbox` reports it as blocked on exactly
those two.

Two more things fell out of writing the rate down, and both are worth keeping:

- **the shapes are ordered only in windows.** The bit-length encoding keeps whole bits, so at a height of
  64 bits `log log T` is three bits and `log T / log log T` is four, and at 128 bits both are four. The
  functions are ordered for every large `T`; the *measurement* is not. `rate::TheRateChainIsOrderedInWindows`
  pins that, because every rate statement in this crate is a measurement.
- **the two error terms are an order of magnitude apart** at the heights that matter -- `log T` is seven
  bits where `T^(1/2)` is thirty-two -- which is exactly why the explicit formula is the only honest way to
  compare them, and why nothing cheaper will do.

### 🧭 and the 2026 argument's own steps were not on the table

The list above is the **classical** inventory. The 2026 paper's contribution is not in it, and asking
whether its six moves were nodes produced ten more:

| # | the move | have |
|---|---|---|
| 25 | **inert-prime count** -- the class mod `Q = 18480` and the `1 - chi_d` weight that keeps only inert primes | not started |
| 26 | **twisted zero density** -- for almost every prime `d` in the class, no twist zero in the box | not started |
| 27 | **CM divisibility** -- supersingular at inert `p`, so `p` divides a high derivative; then Chebyshev | part: `lemniscate` has the order-9 derivative divisible by 7, not the principle |
| 28 | **Gram determinant** -- Hadamard above, the product formula below, "a nonzero integer is at least one" in higher dimension | part: [`gram`](../crates/maph/src/analysis/gram.rs) has both halves |
| 29 | **the seesaw identity** -- lifts on the indefinite side equal a constant times lifts on the definite side | not started |
| 30 | **the lift budget** -- linear gain, quadratic cost, fixed budget | **whole**: [`rate::QuadraticCostMeetsBudget`](../crates/maph/src/analysis/rate.rs) is the arithmetic |
| 31 | **theorems A and B** -- enough forms, enough of them short | not started |
| 32 | **theorem C** -- integral forms are long, via Hecke values and Euler systems | not started |
| 33 | **the `h` cancels** -- A and B above the main term, C below it, and it is never evaluated | not started |
| 34 | **the exponent is one half** -- the conclusion | not started |

**One of the ten is already whole**, and it is the one the outline states as an equation: the trade between
a linear gain and a quadratic cost has been in `rate` since the beginning and nobody had connected it to
this argument. The other nine are the paper's.

Two objects the moves need arrived the same day. The **quadratic twist** is now an operation rather than a
modulus case -- [`kronecker`](../crates/maph/src/structure/kronecker.rs) has `chi_d` for every `d` in a window,
reproduces all four existing tables, and states complete multiplicativity and `chi_{d1} chi_{d2} =
chi_{d1 d2}` for coprime moduli, which is quadratic reciprocity in the only form this crate can hold it.
And the **Chowla--Selberg period** is node 35, carried by [`period`](../crates/maph/src/analysis/period.rs) as
a **symbol with rules** -- `pi`'s treatment, for `pi`'s reason.

### 🏗️ three impossibilities, one law

Three nodes were blocked for reasons that sounded like mathematics and were not:

```text
  the chowla-selberg period   transcendental, no value        cancels from both sides
  the main term h             never evaluated, by design      cancels from both sides
  the conductor q             "uniform in q"                  does not appear in the answer
```

The first was refused once and then carried as a symbol. The third reads like a quantifier order --
*for every epsilon there is a C that works for every character of every modulus* -- and it is not: **a bound
is uniform in `q` exactly when `q` is not in it.** And the second is the outline's closing move, stated in
its own words: *the `h` cancels without ever being evaluated*.

[`bound`](../crates/maph/src/analysis/bound.rs) is that one algebra. A `Bound` is a coefficient times an
`Unknown`, and the only interesting operation is **cancellation**: divide two bounds whose symbols agree and
the symbol is gone, leaving exact arithmetic in `Frac`.

```rust
let h = Unknown::named("h");
let ratio = Bound::times(Frac::new(5,1), h)
    .ratio_cancelling(&Bound::times(Frac::new(3,1), h));   // Some(5/3), and no h
```

`ThreeImpossibilitiesOneLaw` runs the same call on `omega`, `h` and `q` and gets the same shape back, and
`ratio_cancelling` **refuses** two different unknowns -- because then the ratio genuinely depends on their
ratio, which is the question being asked.

So nodes 13 and 33 are **part-built**. And node 10, `limits`, is the fourth: it was the crate's oldest
refusal -- *"the reals are complete"* and nothing else since `foundation` -- and it is a bracket problem.

### 📐 limits, and the missing edges it revealed

[`limit`](../crates/maph/src/analysis/limit.rs) carries a limit as a **nested family of brackets that
shrinks**: no real number appears, `epsilon` is `1/k` for a whole `k`, and the limit is what survives the
intersection. `Nest::<8>::around_one()` is `[1 - 1/(2k), 1 + 1/(2k)]`, which is nested, is non-empty, has
width exactly `1/k`, and contains one -- which is the whole of "this converges to one" without naming a real.

Building it exposed the real problem, which was in the **table**:

```text
  10  limits          have: missing      needs: nothing      NOTHING NEEDS IT
```

A foundation with no outgoing edge. Every analytic tool rests on limits -- an analytic continuation is a
limit, the explicit formula's sum over zeros is a limit, an integral is a limit -- and the table had it as a
leaf, so its advice recommended branches and never foundations. The edges were missing:

```text
  3  functional equation   now needs 10
  9  littlewood            now needs 10
 24  explicit formula      now needs 10
 19  theta modularity      now needs 10
 15  N(T)                  now needs 8    (zeros are counted BY the argument principle)
```

**The advice moved.** Poisson used to be the top recommendation at three; it is now one, because theta
modularity also needs limits and Poisson alone was never going to unlock it. `limits` took the lead.

And the display was hiding this: a half-built tool showed as `part` whether or not its own prerequisites were
met. It now says `part, blocked` or `part, ready`, which is how a missing edge becomes visible instead of
looking like progress.

### 🔧 what is actually left for `limits`

Node 10 is `part, ready`, which is my judgement and should be stated as a list. Three things, and the first
two are the crate's own structural gaps rather than missing mathematics.

**1. There are two signed rationals, and `limit` picked one.** [`signed::Directed`](../crates/maph/src/number/signed.rs)
is a flag plus a magnitude; [`lemniscate::Frac`](../crates/maph/src/analysis/lemniscate.rs) is a signed `i128`
numerator. `limit` uses `Frac`, so a nest's ends are `Frac`s while `interval::Bracket`'s ends are `usize` --
and `Bracket` is **unsigned**, so a limit's bracket cannot be the crate's bracket. The right shape is
`Bracket` plus a direction, i.e. exactly "rate and directionality", and it needs one signed rational to be
*the* signed rational first.

**2. The comparison, settled.** `signed` could add, multiply, invert and canonicalise, and could not answer
*which of two comes first* -- which is why `limit` grew `le` of its own. Now there is **one order**:
[`signed::compare`](../crates/maph/src/number/signed.rs), checked against the integers on a sweep by
`DirectedNumbersAreOrdered`. `limit::le` is the `Frac` **adapter** for it, and
`TheFracOrderIsTheSignedOrder` converts one to the other across four denominators and insists the answers
agree -- a cross-check rather than a delegation, because delegation would hide the duplicate instead of
proving it harmless.

**3. The ends have to be in it, and nothing said so.** `Nest::intersects` takes the widest common bracket,
which is the arithmetic of **closed** intervals. For the family `(0, 1/k]` the closed reading gives `[0, 1/8]`
and the open reading gives nothing, and the arithmetic cannot tell them apart -- so `contains` and
`intersects` answer the closed question and only that one. `Nest::contains_open` asks the strict question, and
`the_ends_have_to_be_in_it` shows the two disagreeing on the same numbers. A module that picks a convention must
say which.

What is *not* left: the mathematics. A nested family has a common point, the limit is unique, and both are
checked. What remains is one number type and one comparison, which is a refactor and not a theorem.

### 🔢 the tool two blocked nodes needed and neither listed

The map said the frontier was thin, and the *gaps* were more informative than the frontier. Two blocked nodes
needed something the table did not contain, and the source document names it:

> theorem B is *"a **second-moment** argument shows a controlled number of translates fill almost all of the
> target space"*

A zero-density estimate for quadratic twists is the same technology over a family of characters. Neither node
listed it, because **a second moment does not look like a tool -- it looks like a definition.** It is a tool,
and the reason is one inequality:

```text
   the number of members at least t   <=   the second moment / t^2
```

That is Markov, and it converts an **average** into a **count** -- which is what "enough forms" and "almost
every twist" actually are. [`moment`](../crates/maph/src/analysis/moment.rs) has it in exact arithmetic, plus the
claim that ties the three places this crate already used a second moment under other names (`gradient`'s mean
square, `spectrum`'s Parseval, `unitary`'s unitarity) into one: `sum of |X(k)|^2 = N sum of |x(j)|^2`.

So the table grew by one node and two edges: **36 second moment**, needed by 26 and 31. And one more missing
edge of the same family as the `limits` ones -- **16 zero density** needs **24 the explicit formula**, because a
density estimate is the explicit formula summed over zeros.

### 🌀 the contour integral, and the polygon is not the curve

`7 contour integral` was the last root on the frontier. The integral

```text
   (1 / 2 pi i) * closed integral of  f'/f   =   (zeros inside) - (poles inside)
```

has a left side that is secretly a **whole number**: the number of times the image curve goes round the origin.
For a polynomial there are no poles, so the statement is *winding number = root count* -- two integers, computed
by two unrelated means.

[`contour`](../crates/maph/src/analysis/contour.rs) computes the root count from the roots and the winding number by
counting signed crossings of a ray, and compares them on a square no root sits on. Refining the polygon gives the
same integer, and walking the curve backwards flips the sign -- both checked, because a sign error is invisible
in every symmetric example.

And the test found the edge of the window: at **four corners a side** a chord is a straight line between two
points of the image curve, and it can cut across the very thing being counted. The polygon then winds **zero**
times around a region holding two roots. So a polygon approximates a curve and the argument principle is about
the curve -- the same lesson as `explicit`'s band, in another coordinate system.

### 📏 re log, whole: a size and not an argument

`6 re log` was the cheapest thing on the path to zero density, and it turned out to be one identity:

```text
   Re log z  =  log |z|
```

Everything a proof does with it is one of two consequences. Additively it says a **sum of log-moduli is the
log-modulus of a product**, which [`relog`](../crates/maph/src/analysis/relog.rs) checks as `|ab|² = |a|²|b|²` --
no logarithm is ever taken, because `log` is injective and squaring keeps everything an integer. Geometrically
it says the level sets are **circles**, so `Re log` knows a number's size and nothing else about it.

And that is why the map carries `re log` and `wobble S(T)` as **different tools**. Every root of unity has
modulus one, so a phase contributes nothing to `Re log`: one tool is a size, the other is an argument, and
nothing about one bounds the other. The claim `TheModulusForgetsThePhase` is that split made checkable -- and
it also pins that the map is **not** injective, since `(3+4i)` and `(4+3i)` share a modulus.

### 🚰 limits, whole at last, and the three loops that still said twenty-four

`10 limits` had the largest downstream reach of anything half-built -- eleven tools -- and no prerequisites. The
brackets account was already there; what was missing was the account an analytic continuation actually uses:

```text
   a_n -> L    when    for every k there is N    with   |a_n - L| < 1/k    for all n >= N
```

[`converge`](../crates/maph/src/analysis/converge.rs) makes `epsilon` a `1/k` and cross-multiplies every comparison
into integers, so a convergence claim is a claim about whole numbers and the witness `N` is a whole number that
can be handed over. Six claims: a constant converges on its first term, `1/n` beats every `1/k` with `N = k + 1`,
the alternating sequence has **no rate** (its witness grows with the window, not with `k`), cropping finitely many
terms changes nothing, the squeeze holds between two walls that close on the same value, and a sequence with two
limits has one.

Two things the build caught. `settle` first walked backwards and let a qualifying term **resurrect** a bound that
a later failure had killed -- the bound is one past the *last* failure, not the first term that happens to
qualify. And with a finite window, "converges" is nearly vacuous, since `N = LEN` always works, so every claim
here constrains the **rate** (`N <= k + 1`) rather than mere existence.

Separately, `reachable_after` and two loops under it still said `24` while the table held **36**. The compiler
cannot see that: `24` is a valid bound. Naming the length `COUNT` had already caught one instance of this; three
more were hiding behind it, and fixing them changed the advice table -- nodes 26, 28, 31, 33, 35 and 36 all
became reachable from a lever, which they were not before.

### 🔍 what the graph cannot see, measured

A blunt count, because "does the new work show up" deserves a number rather than a claim:

```text
   93 modules              the crate
   51 with claims          156 claim impls in total
   36 toolbox nodes        (37 now -- see below)
```

**Claims inherit visibility; the type graph now does too, and the toolbox does not.** `#[maph]` submits a
`ClaimSpec` and `#[derive(Refs)]` submits a `TypeSpec`, both read by the linker, so those two counts are derived.
The toolbox is still a hand-written table -- but its *file* is generated from `docs/toolbox.tsv` and gated, which is
the same discipline one step removed.

**Claims inherit visibility; the graphs do not.** Every claim carries `#[maph]` and submits itself to the
link-time registry, so `maph claims` walks what the linker collected and the count cannot drift. The toolbox is a **hand-written table of techniques**,
and the type graph is still the four-node `#[derive(Node)]` demonstration -- so a new module appears in neither
unless someone writes a row.

That is mostly right, because most modules are *representations* (`sphere`, `quaternion`, `octonion`, `planes`,
`tower`) and the table lists *moves*. But the count found one genuine omission: **`linear algebra` was not a tool
at all.** `linear` has verified determinants, adjugates and Cramer; `matrix` has the same laws at any size the
caller names; `unitary` has the complex case. Five, three and five claims, and the table had none of it -- so
**`gram determinant` was waiting on a tool it never named.** Node 37 fixes that, whole, and `28` now needs it.

Which is the same lesson as the missing edge out of `limits`: **a table of techniques will always under-report the
foundations, because a foundation does not look like a move.**

### 🕳️ the frontier is empty

Node 7 was the last tool with nothing unmet. Every tool nobody has started now waits on another tool nobody has
started. That is not a bug in the table; it is the shape of the remaining half of the argument, and
`TheFrontierIsWhatHasNothingMissing` now asserts it directly instead of asserting a nonempty frontier. The work
left cannot be scheduled from inside the table -- it has to be forced from outside, which is what the document's
own claims are for.

### 🔁 poisson, now a node rather than a sentence

`18 poisson` was one of the two starting nodes with nothing unmet, and it is the engine under
`24 explicit formula`. The identity

```text
   the sum over the lattice   =   the sum over the dual lattice
```

looks like a statement about integrals. It is a statement about **duality**, and on `Z/8` it needs no integral,
because the dual lattice is just the other seven frequencies:

- **periodising** a block of four samples its spectrum -- only every second frequency survives, doubled, and
  everything between is **exactly zero**;
- **decimating** by two folds the spectrum -- it becomes itself plus its translate by four.

[`poisson`](../crates/maph/src/analysis/poisson.rs) checks both in exact arithmetic, with the factor of two carried
rather than dropped. The tests also check the **negative**: remove the two and the identity fails, so the
constant is load-bearing and the claim is not a coincidence of zeros.

That is why the explicit formula needs no contour: the two index sets are duals, and the contour is only the
bookkeeping that lets you swap the sum.

### ➰ the explicit formula, and why a count is not an ordering

Node 24 was `None` and blocked on three partial tools. It is now `Part`, and the two things it gained are the
two halves the classical statement is usually told as one:

**1. Over a finite field the error term is exactly zero.** For `F_q[t]`

```text
   sum over d dividing n of  d * I(d)   =   q^n
```

where `I(d)` is the number of monic irreducibles of degree `d`. The left side is the prime side -- a degree-`d`
irreducible contributes its `d`, which is the `log q`-weighted von Mangoldt mass of its powers -- and the right
side is `psi(x) = x` **exactly**. There is no error because the dual index set is finite and sits where it
should. [`explicit`](../crates/maph/src/analysis/explicit.rs) checks it for four fields and twelve degrees, and
computes `I(d)` **twice** -- once by the necklace count, once by dividing polynomials over `F_2` -- so the
count that everything rests on has something to disagree with.

**2. A count is not an ordering.** In the real formula the zeros need a *rate* as well as a count, and the
module says why with an example that fits in eight numbers. An alternating sequence over `Z/8` has a band of
**two**, live at frequencies `{0, 4}`. Keep those two and the sequence comes back exactly. Keep "the first two",
the same count, and everything is gone -- the true prefix that works is **five** long. So `how many zeros` and
`which zeros` are two theorems, and the familiar statement quietly needs both.

That second point is the one node 16 inherits: a density estimate may know how many zeros are in a region
without knowing which, and no bound on the count substitutes for the ordering.

### 🧮 the seesaw, and why "analysis" was the wrong word

I wrote that the seesaw and the theorems are "genuinely analytic, and no `const fn` will move them". packy's
correction: **Curry--Howard** — a proposition is a type and a proof is a term, so anything *statable* is
implementable. The obstruction was never analysis; it was that the types making analytic statements into types
did not exist. Three of them now do, and the seesaw fell out of one.

The seesaw says the lifts on one side are **a fixed constant times** the lifts on the other. Written out:

```text
  exists c, for every m:  I(m) = c D(m)      <-- the theorem
  for every m, exists c:  I(m) = c D(m)      <-- true of ANY two sequences at all
```

**The whole content is the order of the quantifiers**, and [`seesaw`](../crates/maph/src/analysis/seesaw.rs) is
that as a check. `has_a_single_constant` produces the `c` or refuses; `has_a_constant_at` always succeeds --
which is why the swapped form is vacuous. The sharpest demonstration is a pair that is proportional at every
step **but one**: the weak form holds, the strong form fails, and any argument short of checking all the steps
would have called it proved.

And the constant is the Chowla--Selberg period, so "fixed" is **[`bound`](../crates/maph/src/analysis/bound.rs)'s
absence**: the unknown does not appear in the answer. `TheConstantCancels` runs the ratio at six lifts and gets
the same plain number every time, with no `omega` anywhere in it.

Node 29 is **part-built** as a result. The three theorems are still the real analysis, and that is now a
statement about *them* and not about what a type can hold.

The remaining real obstacles elsewhere are the three theorems, which are analysis and not representation.

### 🎯 where the argument is stuck

Pushing one unit at the conclusion:

```console
$ maph toolbox 34
```

So the conclusion is **wide and shallow** in this accounting: the demand thins to a sixteenth by the time it
reaches the paper's middle moves, and the load sits in the classical inputs underneath them. **Most of the
work of the 2026 proof, measured this way, is not the new steps -- it is the machinery they stand on.** That
matches the compression numbers.

And the caveat is `toolbox::TheFlowIsUniformlyWeighted`: the split is **equal** because nothing here knows a
prerequisite matters more, so a sixteenth means "one of sixteen equally weighted paths" and not "a sixteenth
as important". The weights are ours to supply and nothing can check them.

And the earlier version of this page said the Chowla--Selberg period "cannot be an object here" because it
is transcendental. That was wrong, and `pi` is the reason: **a transcendental number needs a symbol with
rules, not a value.** The period has one rule that carries the whole argument -- a positive symbol cancels
from both sides of an inequality -- and `period::APositiveSymbolCancels` is the law. The refusal survives
only as the narrower, true statement that there is no *value* in the crate.

### 🫠 and the slime mold

`Physarum` solves a network problem by pushing fluid through it and letting tubes that carry nothing die.
The toolbox is the same shape, so the same computation applies: **push one unit of demand at a goal and
read the flow.** A `whole` tool absorbs what reaches it; one that is not splits its demand among the tools
it needs; a tube carrying zero is a dependency **this** goal does not use -- another goal may rest on it, which
is why the dead list is per goal and never a verdict on the tool. `maph flow` prints it. What the organism
actually does, what the model says, and what the adaptation half would cost are in
[slime-mold-lineage](slime-mold-lineage.md); `maph flow <goal> --schedule` prints the order the
adaptation would build in, and what each build makes unnecessary.

Asking for **Landau's dichotomy**, in thousandths of one unit:

```console
$ maph flow 18
```

That output **moved by itself** when the Euler product landed: the L-function went from blocked to
startable and took over as the busiest buildable tube, and no prose was edited to say so.
`toolbox::TheCongestionMovedToTheL` is the claim that records the movement rather than the state, and it
is `const_check`ed -- the numbers above are the verb's, reproduced nowhere.

Three things this says that the closure count cannot:

- **congestion is the diagnosis.** `L(s, chi)` carries a **whole unit** of Landau's demand and is stuck,
  because the Euler product is missing. That is not "eight tools are missing" -- it is *one blocked tube
  carrying everything*.
- **the busiest buildable tube is the `L`-function**, at a whole unit -- it became startable the moment the
  Euler product did, which is what the flow predicted it would.
- **seventeen of twenty-four tubes are dead** toward this goal. The graph is mostly not about Landau, and
  the flow proves it rather than leaving it to judgement.

Two laws hold, both checked: demand is **conserved** (what arrives at an unbuilt tool leaves through its
needs, so the load is a flow and not a score), and a built tool **absorbs** rather than passing on.

### 🌱 and the roots

Sixteen tools have **no prerequisites at all** -- abel summation, archimedean factor, chowla-selberg period,
contour integral, derivative operator, divisors, euler product, kronecker and gauss, lift budget, limits,
linear algebra, mean values, poisson, prime-counting error, re log, second moment. A root is not an edge,
and the frontier is mostly roots: it says the series and complex layers can be finished from what is here,
while the automorphic layer is a chain hanging off Poisson, which has to be built from nothing.

The wobble is **not** one of them, and it used to be. `maph function wobble` is the shape dump that says
why: its `defines` is `S(T) = (1/pi) arg zeta(1/2 + iT)` and its `rests on` names `zero_count`. A tool whose
definition names another tool cannot be a root, so the table carries the edge -- `wobble S(T)` needs `N(T)` --
and the error term of the zero count stops being something the graph says can be built from nothing.

## 🐇 what the rabbit hole actually changed

A long detour through bit tricks, a Morton code, a raycaster and Bresenham, measured against the list
above. The honest accounting: **one item moved, one item half-moved, and sixteen did not notice.**

| # | item | before | after the detour |
|---|---|---|---|
| 5 | **the derivative as an operator** | missing | **the three rules are checked**: [`calculus`](../crates/maph/src/analysis/calculus.rs) has the power rule (one exponent peeled, not a bit shift), the product rule and the chain rule, each verified by evaluation rather than argued. [`monomial::TheDerivativeIsTheLinearTerm`](../crates/maph/src/number/monomial.rs) adds Taylor as an exact divisibility. Polynomials only, not analytic functions -- and integration is a *relation*, since the constant is lost. |
| 7 | **a contour integral on a rectangle** | missing | **the enumerator exists**: `camera::look_supercover` walks a lattice path exactly, corners included. A contour integral is a sum along such a path; the path is now a solved problem and the *integrand* is not. |
| 16 | **zero-density estimates** | missing | unchanged as machinery, but the detour produced a second instance of the counting-versus-sampling rule: the brute scan is sound because it counts every cell, Bresenham is not because it samples one per step -- the same lesson as `gradient::SampledMaxIsNotABound`, in a spatial costume. |

And the sixteen that did not move, in the order they stayed put: the Euler product, partial summation,
the functional equation, divisors, `Re log`, the argument principle as an *integral*, Littlewood's lemma,
limits and completeness, `L(s, chi)` as a function, uniformity in the conductor, Landau's dichotomy,
`N(T)`, mean values on a line, and the whole automorphic layer.

Which is the answer to "does the detour help": a line algorithm cannot supply an Euler product. The
detour was worth taking for the shapes it confirmed -- exactness under a Pythagorean restriction, the
sound/unsound split between counting and sampling -- and it buys exactly one genuine tool, the polynomial
derivative, on the list's fifth item.

