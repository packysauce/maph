# Not yet

Things the transcriber cannot carry, with the reason and what has been tried. A
refusal is always named — a quiet wrong answer is the only real failure here, so
nothing is ever guessed.

## Refused today

### Identities between two numbers

    add_comm : ∀ (a b : Nat), a + b = b + a

An identity, not a fact about one number's shape. The binary tower makes it
*sayable*: `Plus<A, B>` and `Plus<B, A>` are types, and the compiler checks the
identity for every pair you name. It is still refused *generically* — the trait
solver does not induct over two symbolic numbers, so no single impl proves it for
all `A` and `B`.

**Carried, as a bounded sweep.** `transposes` is checked for every pair below a
declared bound, and the artifact says so:

    pub const BOUND: usize = 16;

    const _: () = { /* every pair below BOUND, while compiling */ };

That is a real check of a real subset, not a proof of the whole.

**Still refused: the unbounded form.** The attempt is written as const parameters,
which is as close as Rust can get:

    pub const fn add_comm<const A: usize, const B: usize>() -> SameNumber<{ A + B }, { B + A }>

and it fails with "generic parameters may not be used in const operations" — the
arithmetic over symbolic numbers (`generic_const_exprs`) is not stable.

**Now carried: structural claims.** A claim whose truth follows from the shape of
one number is universal. `number_patterns` proves "every odd number's square is
odd" with one blanket impl over the tower; the compiler discharges it for each
number named. Shape-decided claims go further: "n(n+1) is even" is three impls,
one per constructor, and holds for every number with no discharge at all.
`maph::binary` re-derives arithmetic deliberately for this, and stays out
of `claims` so the one-sitting core keeps standing on `usize`.

**Carried as receipts.** `gcd` computes a greatest shared divisor over the tower,
and `SharedDivisor<{ … }>` is a type that only exists when the answer is one. A
wrong pair is refused by name — `SharedDivisor<2>: SharesOnlyOne`.

**Carried as a statement: subtraction.** `Minus` keeps results canonical
(`2 − 2` is `Zero`, not `Twice<Zero>`) and refuses underflow, so
`Next<N> − N = One` is an equality of types rather than a checked value.

**Carried as a statement: the greatest shared divisor.** `Gcd<A, B>` is computed
in the tower by the binary gcd — Stein's algorithm: halve the even ones, replace
the larger by half the difference, stop when one side is zero. It matches the value engine on every
pair below 32, so `Gcd<N, Next<N>> = One` is a type equality and not a receipt.

Tried: `Succ`-built unary numerals with a `CanAdd` trait. They worked, and were
replaced by the binary tower because resolution cost grew with the number.

**Carried for powers of two.** Divisibility by `2^k` is a shape: `DivisibleByEight`
is three `Twice` constructors, so `odd_square_mod_eight` proves `8 | n² − 1` by
computation plus a shape check.

**Carried: divisibility and division.** `DivisibleBy<D>` compares gcds, so it works
for any divisor, and `DivMod<D>` computes quotient and remainder one bit per step
without search. Division by zero has no impl.

**Carried: primality.** `Prime` searches divisors from two to the square root. A
divisor makes the remainder zero, `NotZero` fails, and the search fails to
resolve — the answer "not prime". Depth grows with √n, so the consuming crate
sets `recursion_limit`: 128 covers primes up to about a thousand, 65521 needs a
few thousand. A composite at very large size overflows before it refuses.

### The analytical tower

GRH is a statement about zeros of L-functions, which needs complex analysis the
tower does not have. `examples/generalized_riemann_hypothesis` carries the
argument from a cited root down anyway: the wiring is a type chain, and the two
steps the tower cannot reach are typed blanks with notes. The least-prime blank
now names a computed bound — the squared bit length, `Times<BitLength<Q>,
BitLength<Q>>` — and the arithmetic fact `bits(q)² ≤ q²` is checked. The explicit
formula's error term is typed too: squaring the square-root inequality leaves
`x · (log x)⁴`, and `x ≤ x · (log x)⁴` is checked. What remains blank is `psi(x)`,
the sum over primes, and the sum over zeros. Filling it is a future crate, not a
claim about today.

A second tree in the same crate runs from the statement down: analytic
continuation, the functional equation, a zero-free region short of the line, the
source's sharpened square-root error term, and then the step from a sharp error to
pinned zeros. That last step is **not** a gap any more. The explicit formula is the
cited bridge — an error rate `R` bounds every zero by `R` — and the pinning is
arithmetic: `ratio::TheRatePinsTheLine` checks that the two bounds at rate `1/2`
meet only at `Re rho = 1/2`, and refuses a zero witness at any other rate. What
remains cited is the explicit formula itself. The two directions meet at the same
`ExplicitFormula` type, instantiated with different premises.

### Proofs with holes

    four_plus_four : 4 + 4 = 8 := by sorry

A `sorry` appears as an assumption named `sorryAx`. The claim is refused and the
assumption is recorded, so it cannot quietly become a receipt.

### Negation

A proof of `¬P` needs to be a *type*, and the core currently spells it as a trait
(`Refutes<P>`), so there is nothing to render. The transcriber refuses it by name
rather than emitting a trait where a type belongs.

Next idea: make negation a type — `Refutes<P>` as a claim whose only maker takes
a `P` — which also matches how `Implies` will need to work for iff.

### Anything without a maker rule

The transcriber knows `And.intro`, `And.left`, `And.right`, `Or.inl`, `Or.inr`, and
reflexivity. Any other maker is refused by name rather than approximated.

`Or.elim` (proof by cases) is one of those. `examples/and_or_distrib` carries it by
hand instead, as a nested Rust type and value. The type checker connects both
branches through `Evaluate`; type and value views walk the same steps. The
Lean term comes from the value and `lake env lean` re-checks it. The name
labels are not proof evidence. Hand-written example crates are left alone by
`maph` and kept in the workspace members.

### The quantum register

    measure : State -> Weight

Shor's algorithm needs one step this tower does not have: a register prepared in
a coset state, and a measurement that samples the transform's support. There is
no `Amplitude`, no norm, and no sampling operator.

The arithmetic a measurement would *report* is carried, by
`examples/shors_algorithm`: the transform of a period-`r` comb is a comb of `r`
teeth, in `Z[zeta_Q]` exactly, and the weights `|F(k)|²` are integers. What is
refused is the measurement itself.

Why: an amplitude is `1/sqrt(Q)` times a cyclotomic integer, and there is no
`Sqrt` symbol — the scale is not a rational, and the tower has no value for it.
The support and the weights do not need the scale (`|F(k)|²` is an integer),
which is why those are the parts carried; the amplitude does, which is why the
machine is a citation. A `Sqrt` symbol with a squaring rule would recover the
amplitude's arithmetic — `sqrt(Q) * sqrt(Q) = Q` — and would still not sample
anything. The missing piece is the sampler, not the number.

## What the probes taught

- 🔁 A symmetric rule can loop: `gcd(|a − b| / 2, b)` asks for itself when the
  second number is larger. Keep the smaller operand.
- 🧷 A green value test is not a shape test: `Times` once returned `1 × 1` with a
  hidden leading zero. Every operation now audits `count` and `bits`.
- 🌊 `E0275` from trait recursion means the rule does not terminate, not that the
  limit is low. Raising `recursion_limit` hid it; the fixed rules compile at the
  default.

## Boundaries that are Rust's, not ours

### Associated consts and const parameters are not the same door

Arithmetic over a generic `N::COUNT` works in a const initializer and in a
`const fn` body, so values can be generic. The same const cannot be an array
length, a const generic argument, or a binding inside an inline `const {}` block
— those are type positions, and they need `generic_const_exprs`. `Shape` keeps
the numbers; the marker traits keep the obligations.

Operators cannot appear in a `const fn` body: an operator is a trait method call,
and const trait methods are not stable. This is why numbers are Rust's primitives
with the arithmetic in the type, rather than a numeric tower with operator surface
syntax. `num_traits` shows the same shape — it is excellent vocabulary for generic
numeric code, and it has no `const fn` anywhere.

### The cost of a check is a bound too, and it should be sayable

Three declarations already say **how much was checked**, and each is a mathematical bound:

```
matrix::CHECKED_SIZES   = [1, 2, 3, 4, 5]     which sizes the build evaluated
sylvester::CHECKED_TO   = 12                  34 coprime pairs
transposes::BOUND       = 16                  every pair below it
```

What decides whether those numbers can be *raised* is not mathematics. It is the compiler's own limits:

- `recursion_limit`, 128 by default -- and `examples/odd_square_mod_eight` needed 4096 before a primality search
  around 65521 would resolve;
- the const-evaluator's step budget, which turns a big sweep into a build that hangs or fails with no useful number.

So an engineering bound silently decides a mathematical one. A reader cannot tell whether `CHECKED_TO = 12` was
chosen because twelve is where the formula stops being checkable, or because twelve is where `cargo` got slow.

**The avenue.** A claim should be able to state its own cost, in the crate's own idiom:

```rust
/// Payability tests this sweep performs: one per (pair, amount) it walks.
pub const COST: usize = sweep_cost(CHECKED_TO);

/// What the build is willing to spend on this claim.
pub const BUDGET: usize = 200_000;

// raising CHECKED_TO past what the budget allows fails as a claim, not as a slow build
const _: () = assert!(COST <= BUDGET);
```

Both numbers are integers and both are computable by `const fn`, which makes the sentence *"this claim costs at most
200,000 tests"* a claim in the same sense as any other. The experiment that decides the shape: raise `CHECKED_TO`
until the compiler complains, record the knee, and see whether `COST` computed by the crate agrees with where the
compiler actually gave up. If it does, the budget is honest and the compiler's limit is no longer invisible. If it
does not, the crate is underestimating its own work, which is a finding.

Related and already true: `E0275` cannot distinguish "this recurses forever" from "this search is deeper than the
limit", so a cost that is *computed* rather than discovered is the only way to tell them apart.

**And the bound is the only difference between a proof and a fuzz run.** The compile-time sweep is a `const fn` over a
small `CHECKED_TO`; the *same* mathematics with the bound as an argument runs at runtime over a domain the build can
never pay for. `sylvester::first_disagreement(to)` is that second deployment, and the test beside it sweeps every
coprime pair below forty -- more than three times the compile-time bound -- in a millisecond.

So the shape has three parts, and the middle one is the mechanical one:

```rust
const CHECKED_TO: usize = 12;                       // what the compiler can pay
pub fn first_disagreement(to: usize) -> ...          // the same check, bound as an argument
// and the remote control: `maph` and the Python module hand it any bound they like
```

That is what the "remote control" is for. The compile-time claim says *this holds wherever the build looked*; the
runtime sweep says *and here is where I have looked since*, at whatever bound the caller chooses, from the CLI or from
Blender's console -- the same two functions, in fuzzing mode.

## Not attempted yet

- Numbers other than `Nat`.
- Claims about types themselves, rather than about values.
- Iff (`↔`): planned as two implication contracts rather than a third shape.
- The borrow-checking route: "each thing used exactly once" has no surface here yet.
- Reading the computable part of Lean for the `count` route from real definitions,
  instead of from literals written in the claim.
- **A tactic that fuzzes its own argument** — started, in
  [`crates/maph-tactic`](../crates/maph-tactic/src/lib.rs). The
  vocabulary is `Mirror` (the callable twin), `Mutation` (a claim that knows how
  to damage itself), `Case`, `Witness`, and `Verdict`. It runs the property
  experiment and the mutation experiment over one corpus and reports survivors.
  `claim!` writes the struct, the variants, the `Mirror` and the `Mutation` from
  a single declaration, so a new statement costs one body and its faults rather
  than four impls. Shrinking, persistence, and the connection to `breakit` are
  still open.

  The breaker ([`breakit`](../crates/maph/src/pipeline/breakit.rs)) already does the
  shape of this: it builds deliberately false variants and requires each one to
  fail. What it does not do is *find* the variants — they are written by hand, one
  case at a time.

  The crux is the parenthetical. A proof is a type, and types are not callable; to
  fuzz one you need a **runtime mirror** of the same argument that a value can be
  pushed through. This repo already keeps that pair by habit: a shape trait
  (`DivMod<D>`) and a `const fn` that reads it (`quotient_of`). A tactic would make
  the pair explicit and the fuzz cases *derived from the claim's own shape* rather
  than chosen.

  The failure mode to design against: a fuzzer that only produces cases the mirror
  already rejects. That is a toothless tactic wearing a lab coat, and the control
  has to catch it.

  The lineage is property-based testing: QuickCheck in Haskell (properties as
  functions, inputs drawn at random, failures shrunk to the smallest example),
  Hypothesis in Python (same idea, sharper engine, plus a database of past
  failures), `proptest` in Rust (strategies, shrinking, a persisted regression
  corpus). None of them apply to a *type*, which is the whole point: they need the
  callable mirror.

  Worth keeping straight, because the names blur: `breakit` is **mutation**
  testing — damage the proof, demand it dies. Property testing is the dual —
  generate the data, demand the proof holds. A tactic wants both at once: every
  generated input must pass the real argument *and* fail the broken one. Anything
  that fails only the second half is a test, not a proof.

  The pair has proper names. Logically it is **soundness and completeness**:
  property testing guards completeness — a proof too strict rejects what it should
  accept — and mutation guards soundness, where a checker too weak accepts what it
  should reject. In the testing literature the bridge between the two is the
  **coupling effect** (DeMillo, Lipton & Sayward): killing mutants that differ by
  small syntactic changes is taken as a proxy for catching real faults. That is a
  hypothesis rather than a theorem, which is exactly why a tactic resting on it
  should say so out loud. Comparing two implementations on the same generated
  inputs has its own name too: **differential testing**.

## 🔒 the one-way valve: type to value, never back

`N::COUNT` reads a type's number. `Twice<{ 2 * N::COUNT + 1 }>` does not compile, and the
compiler says so at the *definition*:

```text
error: generic parameters may not be used in const operations
  | fn push_one<N: Shape>() -> Twice<{ 2 * N::COUNT + 1 }> {
  |                                        ^ cannot perform const operation using `N`
  = note: type parameters may not be used in const expressions
error[E0747]: constant provided when a type was expected
```

Not "expected `Twice<N>`, found `Twice<2N+1>`" — the second type cannot be written at all.
So a computation over the tower can run *down* to a value, but nothing climbs back up.

Three shapes, and only the first is legal:

| shape | verdict |
|---|---|
| `Twice<T>` for a generic `T`, applied by hand | ✓ the tower grows a level at a time |
| `Twice<{ 2 * N::COUNT + 1 }>` | ✗ `E0747`, the type cannot be written |
| a recursion whose return type grows each call | ✗ `E0720: cannot resolve opaque type` |

The third is the one worth sitting with, because it is where the tail-call intuition breaks.
Tail call elimination works when the recursive call returns the **same** type — that is what
lets the frame be reused. A recursion whose type grows has no frame to reuse and no signature
to satisfy; the type checker stops it before any question about the stack arises. Types
cannot loop. Values can, which is why every unbounded thing in this crate is a `usize` in a
const fn body rather than a growing type.

That is the same wall as `Family`, met from the other side, and it is the reason every gate
in this crate that needs a computed shape **states** the shape and checks the numbers
instead of computing the type. `binary::Shape`'s docs carry the failed example and the
working replacement side by side.

## 🧩 what `Family` can and cannot be

A family answers *"what does this property claim about K?"* — but it cannot
**compute** that answer. `type At<const K: usize> = SameNumber<{ K % 2 }, 0>` is
`error: generic parameters may not be used in const operations`, the same wall as
everywhere else.

So today a family is only useful when its claim does not depend on the value of
`K`. `bertrand_bounded` gets away with `Witnessed<True>` for every index and puts
the per-index work in a `const fn` that refuses at compile time (`E0080`); the
family supplies the count, the search supplies the meaning.

One route works and is now in the core: **gate the claim on the shape, not the
value.** The tower's shapes are the bits, so evenness is `K: Even` rather than
`K % 2 == 0`, and `binary::HasProperty<K, Evenness>::even()` simply does not
exist for an odd shape. `E0277` replaces `E0747`, and the claim is a real type
that `ForAll` can hold.

What it costs: the index has to be a *type*, so a universal over fifteen numbers
needs fifteen `number!` spellings rather than one count. The count and the
spellings are the same information in two places, and a macro to derive one from
the other is the obvious next step — unproven, and only worth it if a second
shape-claim needs it.

## 🎯 can a zero be outside the cone?

Three different questions hide in that one sentence.

### ✅ for a rational point: decidable, both ways
`OutsideHorn<K, XN, XD, YN, YD>::witness()` either builds or refuses at compile
time, so for a point we can *name* the question is settled by construction. Same
for `AtLeastFromOne` and `OnCriticalLine`.

### ⚠️ for a genuine zero: not even statable
A zero's ordinate is not a fraction — the first is 14.134725…, and no
representation in this crate holds it. So "this zero is outside the horn" cannot be
written for a real zero, only for a rational point that is *near* one. Closing that
needs **interval arithmetic** (a pair of rationals bracketing the zero), which does
not exist here yet.

### 📚 for the universal: settled elsewhere, cited here
"No zero lies outside Re = 1/2" is now *proved* — the Lean development carries it —
and this crate cites it rather than deriving it. The classical weaker version,
"There are no zeros in this horn", is proved by analysis: the 3-4-1 inequality
`|zeta(x)^3 zeta(x+iy)^4 zeta(x+2iy)| >= 1` forces a zero-free region. That needs
zeta's *values*, which this crate does not have.

So: instances are ours, the middle one is now **half-closed**, and the universal is
a citation.

`interval::Bracket<LN, LD, HN, HD>` traps a number we cannot name between two
fractions, and `BracketClearsHorn<K, XN, XD, …>` checks that the whole bracket
clears the horn — at its lower end, because the wedge widens with height. That is
the honest form of the claim:

| part | who says it |
| --- | --- |
| the zero lies in `[14.13, 14.14]` | a citation |
| that bracket clears the horn | **us**, by cross-multiplication |
| therefore the zero is outside it | the composition |

What is still missing: nothing connects the bracket to a *computed* zero, so the
bracket itself is taken on trust rather than produced by a sign change. Producing
it needs zeta's values, which is where the analysis stays.

## 🔤 characters, and the one-line gap

A Dirichlet character mod `q` takes values in the `q`-th roots of unity. The
**principal** character — `1` on coprimes, `0` elsewhere — is expressible today,
and two of its facts are *checked* rather than assumed:

- multiplicativity, which becomes `gcd(a*b, q) = 1` exactly when both factors are
- the total over a residue system, which is Euler's totient, counted by a `const fn`

Every other character needs a sign: the character mod 4 takes the values
`1, 0, -1, 0`. That sign now exists, as `signed::Directed<NEG, N, D>`, and it is a
**wrapper**, not a change to the tower: `Minus` still refuses to underflow, because
a refusal is information, and a directed number is a different object that says so
in its name. Nothing about counting got weaker to make room.

With the sign in hand, `character::ModFour` gives `1, 0, -1, 0` and
`leibniz::{pair, partial_sum, ShrinkingPair}` proves the pairs shrink — so the
alternating odd series squeezes to a single point. That point is `pi/4` by
citation, which is where series identifications live, since the arithmetic here
says only that the limit is *somewhere inside*.

What is still missing before GRH can be *stated* as a type:

- `chi` as a map to `RootOfUnity<N, k>` rather than to small integers, so a general
  `q` works and not just 4;
- `L(s, chi)` — a sum over `n` carrying a `log n` turn, which needs the symbol in an
  exponent and not only as an angle;
- the sign of `L`'s value, which is a statement about a limit and so is cited no
  matter how much of the arithmetic around it is checked.

So the gap is no longer "one type wide". It is one *identification* wide: the
arithmetic around the limit is checkable, and only the limit itself is named.

## 4️⃣ the step Dirichlet takes that we do not

`progression` carries the case `q = 4` of Dirichlet's theorem, and it is honest about
the seam. Everything up to the seam is checked: the character's values, the
orthogonality, the series shrinking, every partial sum staying above a half, and a
prime of each odd class turning up above every bound the sweep tries.

**The blank is assembled, and the seam is named.** `progression::ARGUMENT` is the argument
step by step: twelve rows this crate checks, one cited, none unnamed. The four theorems that
used to sit in the checked rows were broken into the arithmetic they were hiding and the
principle they were resting on, so `Euler`, `Madhava` and `Leibniz` no longer supply a checked
step. The one citation is the conclusion itself — the divergence of the reciprocals of the
primes in each class — and it names Euler and Dirichlet, because that is where the analysis
is.

What they became is in `foundation`: **two principles**, which are the bottom of the stack.

```text
  the reals are complete                    bounded monotone sequences converge
  log is the integral of 1/t                continuous, increasing, unbounded
```

Those are not theorems about integers and no amount of unfolding makes them so. So the
argument reaches two assumptions rather than zero — but it reaches them honestly, and the
difference matters: a citation is an appeal to authority that hides where the content is,
while a principle is a statement about the objects in the open, where a reader can disagree
with it.

The step across is the last row of `ARGUMENT`: the reciprocals of the primes in each class
diverge. `engine()` states the same sentence as a rule with its sources and no claim behind
it, so `maph rules` reports the divergence as prose rather than as something the compiler
checked.

That blank has now been taken apart, and the pieces are not the same size:

- **needs a logarithm with values.** `log L(1, chi)` is finite because `L(1, chi)` is a
  finite nonzero number. `symbol::Log` carries the two rules that step wants — finiteness
  at a finite nonzero argument, and `log(1/x) = -log x` — so the *statement* is typed. The
  value is not, and cannot be: it is a real number.
- **needs the Euler product as a limit**, which is the citation, not arithmetic.
- **gets a base-two fragment instead of a value.** `log2` is exact on the powers of two
  and bracketed everywhere else: `2^(b-1) <= n < 2^b` pins `log2 n` for every integer.
  That is enough to state the hypothesis the argument needs — `BelowOne` checks that a
  fraction is strictly between zero and one, and its rule supplies the monotonicity that
  puts the logarithm at most zero — so the non-principal character's log cannot be the
  divergent one. It is not enough to name `log2(pi/4)`, and it never will be.
- **cannot use counting.** `progression::CountingCeiling` is that impossibility stated as
  a claim: every exact lower bound a counter can produce is capped at one, and a million
  numbers buy about a fortieth of the way there (39,175 primes of the class below 10^6
  gives 0.0392, where the true sum is 1.026). The cap is the class density; the truth
  grows like `log log x`. So no amount of sweeping closes this, which is exactly why the
  blank is a blank.
The cited row is exactly that step: it needs `L(1, chi) != 0`, and for `q = 4` we have the
number — `pi/4` — but we do not have the logarithm that turns a nonzero value into a
diverging sum. Nothing in `symbol::Log`'s rules gets from one to the other; that wants the
Euler product taken as a limit, which is analysis.

Two limits found while building it, both now written down where they bite:

- `leibniz::partial_sum` is exact in `usize`, so it survives exactly **48 terms** and
  overflows on the 49th. The convergence argument needs nothing beyond that, but a
  sweep has to know.
- The two classes' reciprocal sums are slow: each is about half of `log log x`, and the
  lagging class only passes one at `x = 10^6`. That is exactly why the theorem needs a
  theorem — a sweep that stopped at `10^5` would suggest class one is short.

## 5️⃣ what a zero-free region needs beyond the square

`region` now makes zero-free regions: the trigonometric identity is held as
coefficients, the height's logarithm is a bit length, and the margin is checked
against the height so a wrong one is refused. `margin_at` generates the widest margin
the argument reaches at a given height instead of asking anyone to guess it.

The seam is the step from a square to a statement about `zeta`. That
`3 + 4 cos + cos 2 = 2(1 + cos)^2 >= 0` is arithmetic and is checked. That this forces
`|zeta(sigma)^3 zeta(sigma + it)^4 zeta(sigma + 2it)| >= 1` needs the Euler product
taken as a limit, and the limit is analysis. So `ZeroFree::premise()` names it rather
than proving it, and the honest reading is: the region's *shape* is checked, its
*existence* is cited.

That also explains the one refusal worth staring at. `ZeroFree<1, 2, h>` is refused at
every height, because a margin of a half is not what this argument reaches — a half
forever is GRH. A constructor that accepted it would be quietly claiming the
hypothesis.

## 6️⃣ fudging a real with a ratio, and where it stops

A single ratio is not a fudged real — it is a different object. A proof that uses `355/113`
for `pi` is a proof about `355/113`, and it type-checks, which is what makes it dangerous.

What is honest is a ratio **plus its error**, and `interval` now carries that arithmetic:

- `plus` and `times_positive` (the latter only for brackets above zero, because sign
  handling that is wrong is worse than sign handling that refuses);
- `BracketSum` — state the sum, have the ends checked;
- `WidthsAdd` — and the law that makes the whole thing safe: **widths add**.

That law is the honest limit. Every step widens, so no amount of carrying a real as a
ratio ever turns it into the real. What it *does* give is every bounded statement the
crate needs — margins, error terms, "this log is below zero" — and those are what the
arguments actually consume.

What it cannot give is an identity. `log 2` is irrational, `pi` is not `22/7`, and a
rational stand-in makes those statements false of the model rather than merely imprecise.
So the rule is: a ratio may stand in for a real only while it carries the error it was
measured with, and only where the conclusion is an inequality.

## 8️⃣ `Witnessed` does not tie its witness to its property

`Witnessed<P>` keeps the number in a **value** and the property in a **type**, so
`Witnessed::<True>::found(999_999, True)` is well-formed and means nothing. It is the one
place in the vocabulary where a claim can be satisfied vacuously, and it type-checks —
the sort of quiet overclaim the rest of the crate keeps an eye out for.

`Exists<WITNESS, P>` is the version without the hole: the number lives in the type, so a
property can depend on it. The fix is to use `Exists` everywhere and delete `Witnessed`, and
the reason it has not happened yet is that `Witnessed` is what Bertrand's example grew up
with. `tests/exists.rs` constructs the vacuous case so the hole is documented rather than
discovered.

## 7️⃣ why the digits are a bad question rather than a hard one

"Does the expansion of `pi` contain a run of `n` nines?" has the shape of an unbounded
search: a `yes` comes with a witness, a `no` comes with nothing, because ruling it out means
examining every position in an infinite string. That is the halting problem's shape.

It is not `pi`'s shape. `pi` is computable — give a position, get the digit, in finite time —
so the incompleteness is introduced by the asking. Before the question there is a half turn
and a finished proof in integers; after it there is a search with no terminus.

The taxonomy this crate already uses says the same thing about the *use*: putting `pi` into
`Q` is not an approximation, it is the third kind of absence — the element exists in the ring
but not in the structure you are computing in. `NUMERIC_USE_IS_A_CATEGORY_ERROR` records that,
and `DigitSearch` records the shape of the question that follows from getting it wrong.

## 🧰 the 2026 proof's toolkit, against ours

Six moves make up the argument in [alpoge-claude](alpoge-claude.md). Five of the six are already
type-shaped here, which is the serendipity worth writing down -- and two of the six are not, which is
the honest boundary.

| the move | what it needs | do we have it |
|---|---|---|
| **one-sidedness** (Landau) | a positivity statement strong enough that a zero off the line breaks it | mostly: [`region::PositiveAt`](../crates/maph/src/analysis/region.rs), [`ZeroFree`](../crates/maph/src/analysis/region.rs), [`progression::StaysClearOfZero`](../crates/maph/src/number/progression.rs) |
| **a quadratic field and its class** | the Kronecker symbol `chi_d` for prime `d` in a class modulo `Q = 18480` | **partly**: [`character::ModFour`](../crates/maph/src/structure/character.rs) is `d = 4` only; the general `chi_d` and the class modulo `Q` are missing |
| **forced divisibility** (CM, supersingular) | theta derivatives of a CM lattice, and `p | coefficient` at inert `p` | **no**: the divisibility *shape* is in [`character`](../crates/maph/src/structure/character.rs) and [`binary`](../crates/maph/src/number/binary.rs), the objects are absent |
| **Chebyshev's principle** | divisible by many primes + not too large => a one-sided bound | **yes**, in shape: [`progression::FiniteClassIsBounded`](../crates/maph/src/number/progression.rs), [`CountingCeiling`](../crates/maph/src/number/progression.rs) |
| **size against divisibility** | a norm whose `j`-th monomial costs `j!`, and a period supplying `L'/L(1,chi) - gamma` | **partly**: [`binary::factorial`](../crates/maph/src/number/binary.rs) is the charge, [`Magnitude`](../crates/maph/src/gl/quaternion.rs) and [`error`](../crates/maph/src/analysis/error.rs) are the sizes, the Chowla-Selberg period is absent |
| **the Gram determinant** | Hadamard above, "a nonzero integer is at least one" below | **yes**, now: [`gram::Hadamard`](../crates/maph/src/analysis/gram.rs), [`gram::IntegerVolume`](../crates/maph/src/analysis/gram.rs) |
| **the square-root trade** | `m` lifts, linear gain, quadratic cost, fixed budget | **yes**: [`rate::QuadraticCostMeetsBudget`](../crates/maph/src/analysis/rate.rs) |

### what would have to be built

**Not ordered here.** How much finishing something buys is a number the crate computes, so the ranking lives in
[report.html](report.html) under *what to build next, by what finishing it brings* — regenerated by `maph report` and
compared by the `report` gate, so it cannot go stale. `cargo run --bin maph -- toolbox` prints the same ranking with
the goals each one serves.

What this list is for is the **kind** of thing missing, which no command can compute: each of these is a shape the
crate does not have yet, rather than a tool half-built.

1. **`character::Kronecker<d>` and a class modulo `Q`.** The largest single gap that is still
   type-shaped: it turns `ModFour` into the real thing, and it is what the prime sum in the proof is
   a sum over. Everything downstream (the twist, the density, the box) refers to it.
2. **A twist-density counter.** The proof needs "almost every `d` has no twist zero in this box",
   which is a counting statement of the same shape as [`error::WobbleLadder`](../crates/maph/src/analysis/error.rs)
   and [`progression::Progresses`](../crates/maph/src/number/progression.rs): a bound that holds for
   all but a vanishing proportion. Expressible; the analytic input is cited.
3. **A factorial-weighted norm.** `sum |a_j|^2 j!` over derivative coordinates, so "short" means
   something. Cheap, exact, and it would make step 5 above concrete instead of a sentence.

### and what is not type-shaped, which is the honest part

- **CM theta derivatives as algebraic numbers with controlled Galois conjugates.** This is the
  content of the proof and it lives in the arithmetic of CM elliptic curves and their theta
  functions. A type cannot hold "the derivative of order `p` of the lemniscate sine is divisible by
  `p`" without first holding the lemniscate sine.
- **Theta lifts and the seesaw identity.** Lifts along a chain of unitary groups, equated to finite
  matrices along definite lattices. This is automorphic representation theory; there is nothing here
  to imitate with types, and pretending otherwise would be exactly the fudge this repository exists
  to refuse.
- **Euler systems.** The denominator bound in Theorem C.

So the map is worth having and the boundary is worth stating: the *shape* of the 2026 argument --
one-sided, twisted, forced-divisible, Chebyshev-bounded, Gram-squeezed, square-rooted -- is almost
entirely present here as types. The *content* is analysis, and it is not coming.

## 📏 the distance to the proof's own holes

Asked directly: does the distance close between what we have and what the 2026 proof still leaves
open? **No, and it cannot -- the walls are in the same three places on both sides.** That is the
finding, and it is worth being exact about.

### 🕳️ the proof's open parts, counted

From [Rubinstein's outline](https://www.math.uwaterloo.ca/~mrubinst/alpoge_claude_grh/) and the
265-page zeta paper:

| # | open item | what the source says |
|---|---|---|
| 1 | the **zero-density estimate for quadratic twists** (step 4) | "outlined" |
| 2 | the **seesaw identity** (step 11) | outlined |
| 3 | **Theorem A**, short forms (step 12) | "outlined ... not proved there: they rest on the formal proof" |
| 4 | **Theorem B**, enough forms (step 13) | same |
| 5 | **Theorem C**, integral forms are long (step 14) | same |
| 6 | **thirteen numbered hypotheses** of the zeta paper, none "proved outright" | the reduction of the main inequality (M) |

So five outline-only steps and thirteen named hypotheses: **eighteen named openings**, of which the
Lean development is the only proof.

### 🧰 our side, in the same three buckets

**shaped and built** -- the skeleton, roughly six of the twelve moves:

- one-sidedness: [`region::ZeroFree`](../crates/maph/src/analysis/region.rs), [`PositiveAt`](../crates/maph/src/analysis/region.rs)
- Chebyshev: [`progression::FiniteClassIsBounded`](../crates/maph/src/number/progression.rs)
- a main term cancelling between two bounds: [`interval::Bracket`](../crates/maph/src/analysis/interval.rs) already has exactly that shape
- the Gram sandwich: [`gram::Hadamard`](../crates/maph/src/analysis/gram.rs), [`IntegerVolume`](../crates/maph/src/analysis/gram.rs)
- the square-root trade: [`rate::QuadraticCostMeetsBudget`](../crates/maph/src/analysis/rate.rs)
- CM forcing divisibility, **in the model case only**: [`lemniscate::InertPrimesDivideTheDerivatives`](../crates/maph/src/analysis/lemniscate.rs)

**shaped and unbuilt** -- three items, all buildable here, none of them an open part of the proof:

1. `character::Kronecker<d>` for odd `d` plus a class modulo `Q` -- the biggest real gap, purely
   arithmetic, and everything downstream of the prime sum refers to it.
2. a **twist-density counter**: "almost every `d` has no twist zero in the box" is a counting
   statement of the `WobbleLadder` / `Progresses` shape. Building the *counter* is arithmetic; the
   estimate it counts is item 1 on the proof's list.
3. a **second-moment isometry**: Theorem B's shape is [`gradient::MeanSquareBoundsTheValue`](../crates/maph/src/analysis/gradient.rs).
   Again: the shape is honest, the content is a Poincare series.

**not shaped at all** -- and these are exactly the proof's open parts:

- **CM with controlled Galois conjugates at arbitrary rank.** Today's module has the lemniscate, one
  lattice, and no conjugate bookkeeping. The proof needs every conjugate at once.
- **theta lifts and the seesaw identity.** Automorphic integrals, chains of unitary groups.
- **Euler systems.** The denominator bound in Theorem C.
- **the Chowla-Selberg period as a value** (`L'/L(1, chi) - gamma`). Its *shape* could be carried the
  way [`symbol::Pi`](../crates/maph/src/number/circle/symbol.rs) carries `pi` -- a symbol with rules and no
  value -- but a symbol does not prove an identity.

### 🎯 the answer in one line

**The intersection of "buildable here" and "open in the proof" is empty.** Every remaining opening
in the 2026 argument -- the density estimate, the seesaw, A, B, C, the thirteen hypotheses -- lies in
the bucket where types stop being the right tool. What is left for us is the three middle items,
which would make the map prettier and would move the proof not at all.

Which is the useful thing to know: the distance is not a distance along which work closes it. It is
a boundary, drawn in the same place by both sides, and the honest move is to label it rather than to
keep measuring it.

## 🅲 Curry-Howard, read backwards

The claim is right: the argument *is* in there, because a formal proof is a term and a term is the
argument. What Curry-Howard does not say is that the term is **readable**. Three things follow, and
they are the difference between a claim and an extraction.

### ✅ what is genuinely extractable, and is already being extracted

| artefact | why it is usable | who checks it |
|---|---|---|
| the **type** | a proposition this repository can restate and refuse; finite, and the whole of what was proved | `lake comparator --paranoid` compares the five statements against a challenge file, so a proof of a *different* statement cannot pass |
| the **axioms** | the audit says what the proof rests on, and a fourth axiom means a proof of something else | `#print axioms`; Rubinstein reports only `propext`, `Quot.sound`, `Classical.choice` |
| the **dependency graph** | which lemma feeds which, which is the shape [`derive`](../crates/maph/src/logic/derive.rs) already models | the kernel replay, and `nanoda` on the 1,484,729 declarations the theorems use |

[`provenance`](../crates/maph/src/logic/provenance.rs) carries the second one as a type:
`DependsOnlyOnTheStandardThree<USED>` refuses a fourth axiom, so "the audit is clean" is a claim
rather than a sentence in a README.

### 🚫 what is not extractable, and why the "find the representation" plan stops here

- **the term itself.** A tactic-produced proof is a normal form of a *search*: 17 million lines in
  the original, ~76,000 in the compact edition. Its shape records the order in which goals were
  discharged, not the reason they were true. Nobody -- human or model -- reads it as an argument;
  they read the *statement* and the *expository paper*.
- **the idea.** "The exponent `1/2` is a trade between linear gain and quadratic cost" is a sentence
  about the construction, and it is nowhere in the type. It survives only because somebody wrote it
  down in prose, which is why the study guides exist and are still drafts.
- **the classical commitment.** `Classical.choice` is inside the representation whether or not you
  want it there: the proof is classical, so extracting a *constructive* argument from it is not a
  matter of looking harder.

### 🎯 so what would we actually do with it

Exactly what the map already says, in the wish-list order: mirror the five **statements** as types we
can refuse (`character::Kronecker<d>` and a class modulo `Q` are the first two), and audit rather than
read. The representation is in there. What is in there is a *proof*, and the part of a proof that a
type system can carry across is its statement -- which is the thing we have been building all along.

