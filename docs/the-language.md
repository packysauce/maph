# The language, such as it is

A small grammar, arrived at by accident and worth saying out loud: a **noun** (the
claim), a **verb** (how it gets checked), and a **reason** (what the receipt stands
on). Everything else in the repo is vocabulary for those three.

## 🗣 what you can say today

| you want to say | how you say it | who checks it |
| --- | --- | --- |
| "2 + 2 = 4" | a theorem, route `numbers` | rustc's arithmetic, while compiling |
| "a ∧ b → b ∧ a" | `And<P, Q>` and a receipt function, route `typing` | the typechecker |
| "every n below 16" | route `bounded 16` | the compiler, once per case |
| "n and n+1 share only one" | `SharesOnlyOne` | the tower |
| "the remainder is below the divisor" | `DivMod`, `divide` | the tower, swept against the kernel |
| "this one is Alpoge's" | a `lemma` in the written form | a person, plus whatever the citation can prove about itself |
| "there is a number, and it is seven" | `Exists<7, P>` | the compiler, if `P` can be built |
| "this point has real part one half" | `IsHalf<N, D>` — a ratio, as a type | the compiler, by cross-multiplication |
| "this point is its own mirror image" | `Reflected<…>` — same height, real parts summing to one | the compiler |
| "that margin leaves a square-root error" | `RootBound<MN, MD>` | the compiler, in a `const fn` body |
| "the zero is somewhere in 14.13..14.14" | `Bracket<…>` — two fractions around it | cited, then checked |
| "the eighth roots of unity cancel" | `RootsSumToZero<8>` | the compiler, in a `const fn` body |
| "-2k is a trivial zero" | `TrivialZero<k>` — a whole number of half-turns | the compiler |
| "this prime's factor repeats every 2pi/log p" | `EulerTurn<p>` | the compiler, with the turn as a symbol |
| "this character is multiplicative here" | `Multiplicative<q, a, b>` | the compiler, by `gcd` |
| "the character's total is this" | `SumsToTotient<q, phi>` | the compiler, by counting |
| "-1 is a number you can hold" | `Directed<true, 1, 1>` — the sign wraps the tower | the compiler, in a `const fn` body |
| "chi of 3 is minus one" | `ModFour` — values `1, 0, -1, 0` | the compiler, by residue |
| "chi of 3 is the point i squared" | `ChiFourAt<3, 2>` — you state the point, it checks | the compiler, by residue |
| "a root and a sign are the same number" | `SameValue<0>`, `SameValue<2>` | the compiler, by reflection |
| "angles add where the values multiply" | `MultiplicativeOnCircle<a, b>` | the compiler, modulo a turn |
| "zero is not a point on the circle" | `turn(2) == ChiValue::Zero` — a value, not a point | the compiler |
| "p^-s is one over p^s" | `signed::reciprocal` — direction kept | the compiler, by `gcd` |
| "exp of K/N turns is the K-th N-th root" | `Exponential::at_turn`, `ExpTurn<N, K>` | the compiler, by `power` |
| "a point on the circle has size one" | `UnitModulus<N, K>` — checked closure, cited modulus | the compiler, plus Euler's rule |
| "e^(i pi) is minus one" | `EulerIdentity` — three spellings made to agree | the compiler |
| "Gamma is the factorial on whole numbers" | `GammaAtWhole<N>` — recurrence vs two loops | the compiler, twice |
| "Gamma(1/2) is the square root of pi" | `GammaAtHalf::rule()` — where the symbols meet | the Gaussian integral, cited |
| "L(s, chi) is a product over primes" | `LSeries::RULES` | Dirichlet, cited |
| "the characters sum to q at the identity" | `Orthogonal<1, 2>` — you state the total | the compiler |
| "addition leaves the circle, multiplication stays" | `ChiValue::sum_directed` vs `multiply` | the compiler |
| "every angle is covered by exactly two" | `DoubleCover<N, K>`, `fibre` | the compiler, cross-multiplied |
| "the kernel is +1 and -1" | `cover::kernel()` — a fourth spelling of minus one | the compiler |
| "the trivial zeros sit two apart" | `trivial_zeros_are_the_cover(k)` — the factor two *is* the cover | the compiler |
| "log2 of 2^K is K" | `ExactLog<K>`, `LogsAdd<K, J>`, `LogsInvert<K>` | the compiler, by exponent arithmetic |
| "log2 n is between two whole numbers" | `LogBracket<n>` — `2^(b-1) <= n < 2^b` | the compiler, for every n |
| "a value below one has a log at most zero" | `BelowOne<num, den>` | the compiler, plus monotonicity |
| "this step is cited, and here is who by" | `Cited<C>` with `Citation` on the type | the compiler, refusing an empty source |
| "this is what we need from the reals" | `real::DEMANDS`, `AnsweredBy<row, supplier>` | the compiler, per row |
| "pi is half a period" | `Pi::IS_HALF_A_PERIOD`, `HalfTurn<n>`, `TwoTorsion<n>` | the compiler, on every even circle |
| "pi is a real and is not a ratio" | `Pi::IS_A_REAL_NUMBER`, `Pi::HAS_A_RATIO` | recorded, with the theorems named |
| "no rule approximates the constant" | `PiIsStillSymbolic<3>` — scans for a decimal | the compiler |
| "this bracket is the sum of those two" | `BracketSum<…>` — you state it, it checks the ends | the compiler |
| "widths add, so nothing sharpens" | `WidthsAdd<w, v>` | the compiler, in rationals |
| "a bounded term cannot carry a divergent sum" | `FreeTermMust<total, bound, free>` | the compiler, by exact subtraction |
| "this region has no zeros in it" | `ZeroFree<margin, height>` — state it, it gates | the compiler, until the margin outgrows the height |
| "make me the widest margin at this height" | `margin_at(height)` — a generator, not a guess | the compiler |
| "3 + 4cos + cos2 is a square" | `IsASquare`, `PositiveAt<cosine>` | the compiler, in coefficients |
| "a square root halves the bit length" | `error::HalfTheBitsWithin<x, slack>` | the compiler, per size |
| "nothing finite is big enough" | `ProgressesEverywhere<n>` — the bound is the only variable | the compiler |
| "every amount from two is a sum of twos and threes" | `coins::Payable<n>`, `AddATwo<a, b>`, `EveryAmountAbove<n>` | the compiler, by induction |
| "a polygon's corners turn exactly one turn" | `gon::ClosesUp<n>`, `gon::TurningNumber<n>` | the compiler, in turns |
| "this path names that fraction, already reduced" | `stern::Mediant<P, num, den>`, `Unimodular<P>` | the compiler, by walking the path |
| "a rotor turns by half of what it squares to" | `rotor::HalfAngle<K, N>` | the compiler, in turns |
| "`i*i` is not the number `-1`" | `quaternion::Flip::Plane` vs `Flip::Line` — same magnitude, different objects | the compiler, and adding them is refused |
| "the plane's minus may be spent as a value" | `APlaneTurnIsANegationOnTheLine::witness()` | the compiler, once you hold it |
| "the critical line is a hyperplane here" | `quaternion::ReflectionFixesTheHyperplane` | the compiler, in three dimensions |
| "there is no algebra like this above eight" | `answer::HurwitzBoundsDivisionNotDimension` — `1, 2, 4, 8` only | the compiler, at the dimension |
| "`(a b) c` need not be `a (b c)`" | `octonion::TheBracketingMatters` | the compiler, with the counterexample |
| "every one of the seven units is a plane, not a value" | `octonion::SevenPlaneMinuses` | the compiler, seven times |
| "`x^4 = 1` has a sphere of roots here" | `octonion::RootsOfOneArriveAsSpheres<directions>` | the compiler, exactly |
| "only a real target forgets the direction" | `quaternion::OnlyRealTargetsForgetTheDirection` (Datta and Nag, 1987) | the compiler, on the smallest case |
| "a zero of order n turns the phase n times" | `circulation::WindsNTimes<n>` | the compiler, in turns |
| "the turns add when functions multiply" | `circulation::WindingsAdd<A, B>` | the compiler |
| "a loop with no circulation holds no zeros" | `circulation::CirculationFreeHoldsNoZeros`, `HornIsCirculationFree<room>` | the compiler |
| "a count says how many, never where" | `circulation::TwinPairCountsTwo` | the compiler, in turns |
| "a zero is a cone with a wreath round it" | `circulation::AZeroIsACone<order>` | the compiler, in turns |
| "a zero is a value and a pole is not" | `zero::AtPoint` — the reciprocal swaps them | the compiler |
| "a zero-free region still has the pole in it" | `zero::NoZerosAllowsPoles` | the compiler, on three outcomes |
| "a limit can be zero while no sample is" | `zero::LimitIsNotASample<samples>` | the compiler, numerator by numerator |
| "zeros up to a height are average plus wobble" | `circulation::CountSplitsIntoMirrorAndWobble<average, wobble>` | the compiler |
| "the wobble is smaller if the hypothesis holds" | `error::WobbleLadder<levels>` | the compiler, in levels |
| "a slope bound is stronger than a position bound" | `gradient::SpeedLimitsTheValue<span, speed>` | the compiler, in integers |
| "a value bound only buys twice the value" | `gradient::ValueLimitsTheSpeed<value>` | the compiler |
| "a mean square of the slope bounds the value" | `gradient::MeanSquareBoundsTheValue<steps>` | the compiler, by Cauchy-Schwarz |
| "a sampled maximum is not a bound" | `gradient::SampledMaxIsNotABound` | the compiler, on a spike between samples |
| "halving beats adding, eventually" | `rate::ShrinkingBeatsAdding<constant>` — found by search | the compiler, at the first winning step |
| "a quadratic cost against a linear budget leaves a square root" | `rate::QuadraticCostMeetsBudget<budget>` | the compiler, at the longest chain |
| "the volume is at most the product of the lengths" | `gram::Hadamard<scale>` | the compiler, exactly, and tight only when perpendicular |
| "a nonzero integer volume is at least one" | `gram::IntegerVolume<scale>` | the compiler |
| "the distances to the two foci multiply to a half" | `lemniscate::TheProductOfDistancesIsAHalf<points>` | the compiler, in exact fractions |
| "primes 3 mod 4 divide the derivatives" | `lemniscate::InertPrimesDivideTheDerivatives<order>` | the compiler, from the differential equation |
| "this proof rests on no more than three axioms" | `provenance::DependsOnlyOnTheStandardThree<used>` | the compiler, a fourth axiom refused |
| "mirror the statement, not the term" | `provenance::TheStatementIsTheArtefact` | the compiler |
| "this rate reaches the target in log steps" | `rate::MultiplicativeRate<p, q>` | the compiler, in exact fractions |
| "a compression stops at its floor" | `rate::CompressionFloor<start, floor>` | the compiler |
| "one behaviour, every case in the family" | `family::Shown<CASE>` reading `CASE`'s constants | the compiler, once per family |
| "these two brackets meet, in this overlap" | `interval::Overlap<...>` | the compiler, and disjointness refused |
| "divide this bracket by a positive one" | `interval::Bracket::divide_by_positive` | the compiler, and a divisor touching zero refused |
| "x^b costs bits plus popcount multiplications" | `divisors::multiplications<b>` | the compiler, through `pow_by_squaring` |
| "d(N^3) does not pin down d(N) to two values" | `divisors::AtMostTwoIsFalse` | the compiler, on three computed factorisations |
| "d(N^b) is a polynomial of degree = number of primes" | `divisors::DegreeIsThePrimeCount` | the compiler, by differences |
| "the digit count brackets the log in every base" | `radix::BracketHoldsInEveryBase<up_to, base>` | the compiler, over a sweep of bases |
| "digits are a polynomial in the base" | `radix::DigitsRoundTrip<up_to, base>` | the compiler, writing and reading back |
| "a bit is a monomial at exponent = position" | `monomial::ABitIsAMonomial` | the compiler, mask to polynomial and back |
| "the exponent is priced in bits, the coefficient in one multiply" | `monomial::TheArgumentsArePricedDifferently` | the compiler |
| "the derivative is the linear term" | `monomial::TheDerivativeIsTheLinearTerm` | the compiler, by the leftover dividing by h squared |
| "the power rule peels one exponent" | `calculus::PowerRulePeelsOne` | the compiler, over eight powers |
| "the product rule holds" | `calculus::TheProductRule` | the compiler, at ten integers |
| "the chain rule holds" | `calculus::TheChainRule` | the compiler, composed and multiplied out |
| "integration loses the constant" | `calculus::IntegrationLosesTheConstant` | the compiler, on two antiderivatives |
| "integration by parts splits a derivative between factors" | `calculus::IntegrationByParts` | the compiler, at ten integers |
| "summation by parts telescopes the weight" | `calculus::SummationByParts` |the compiler, over every range to ten |
| "a bit sequence's spectrum is N times its popcount" | `spectrum::ParsevalForBits<field, mask, size>` | the compiler, exactly, in `Z[zeta_N]` |
| "one set bit is one monomial per frequency" | `spectrum::TheFrequencyIsAMonomial` | the compiler, on the 8th roots |
| "two fields fit in one word, stride two" | `tower::TupleSurvivesTheTower` | the compiler, interleave and back |
| "a Gaussian packing loses the componentwise product" | `tower::GaussianPackingMixesTheSlots` | the compiler, on `(2+i)(3+i)` |
| "the split tower restores it and pays in halves" | `tower::SplitComplexRestores` | the compiler, on the idempotent pair |
| "this camera sees that wall first" | `camera::NearestWallIsCertified` | the compiler, by scanning every cell on the ray |
| "the wall projects to this height" | `camera::Sight::height_within(scale, low, high)` | the compiler, as a bracket |
| "Bresenham steps through a corner between two walls" | `camera::BresenhamSlipsThroughCorners` | the compiler, on a diagonal gap |
| "supercover closes it" | `camera::look_supercover` | the compiler, stopping at the corner |
| "the family covers every kind" | `family::Complete` | the compiler, by counting the kinds |
| "in every field, a nonzero element is invertible" | `algebra::InversesExist<F>` — one impl, every member | the compiler, by search over each modulus |
| "this family has more than one honest member" | `algebra::TwoHonestMembers` | the compiler, and one member refused |
| "i is the yz plane, and x is the axis it leaves alone" | `planes::Yz::NAME`, `planes::Yz::NORMAL` | the compiler, and `Yz::UNIT` is `Quaternion::i()` |
| "two distinct planes multiply to the third" | `planes::ProductDirection::DIRECTION` | `planes::Yz * planes::Zx` is `Xy` as a type; `tests/planes.rs` walks all six orders against `Quaternion::mul` |
| "the direction of a product is the xor of the directions" | `planes::ProductDirection::DIRECTION` | `BITS ^ BITS` in `tests/planes.rs`, and `xor` with itself is the real axis |
| "the sign of a product is the order of its factors" | `planes::OrderedProduct::EXPECTED` | `tests/planes.rs`, the cyclic rule on all six |
| "a typestate product keeps its sign for four factors" | `planes::Minus<planes::Minus<Zx>>` | `tests/planes.rs`, the chained `Mul` outputs |
| "no renaming makes the sign a property of the planes" | `planes::labellings_that_fit()` | the compiler, all sixteen labellings, swept in `tests/planes.rs` |
| "the plane, rolled up, is a sphere and the line is a great circle" | `sphere::TheLineIsAGreatCircle` | the compiler, in exact fractions |
| "the critical line is the equator after one quarter turn" | `sphere::TheEquatorIsOneRotationAway` | the compiler, `x = 0` onto `z = 0` |
| "the functional equation is conjugation by k" | `sphere::TheTurnIsConjugationByK` | the compiler, with `Quaternion::mul` |
| "q and -q are one rotation" | `sphere::TheDoubleCoverHidesTheSign` | the compiler, on `3/5 + (4/5)k` |
| "the arc holds only so many separated points" | `sphere::ASeparationCapsTheCount<span, separation>` | the compiler, the greedy walk |
| "no arc holds the zeros" | `sphere::TheZerosOutgrowAnyArc` | the compiler, the arc grows by one separation per zero |
| "the distance to the pole is 2/(t^2+1)" | `sphere::TheDistanceToThePoleIsTheReciprocalSquare` | the compiler, and it inverts to the height |
| "nothing on the sphere is unbounded" | `sphere::TheSphereIsBounded` | the compiler, every coordinate inside the unit interval |
| "the error exponent is one rotor below the main term" | `error::TheErrorIsOneRotorBelowTheMainTerm` | the compiler, and `isqrt`'s bracket makes the half unique |
| "a slanted vertical line arrives at the pole along its own direction" | `sphere::TheSlantArrivesAlongItsOwnDirection` | the compiler, `x/y = a/b` exactly |
| "the sum's length is the root of the height" | `wavelet::TheTruncationIsTheRootOfTheHeight<length, density>` | the compiler, and four times the height is twice the length |
| "a swirl revisits directions, not points" | `wavelet::AGeodesicClosesAndASwirlDoesNot<laps, per_lap, factor>` | the compiler, the radius strictly increases |
| "the error is the phase in half turns" | `phase::phase_of` | the compiler, `S` and `S + 2` are one phase |
| "no bound on the error is a property of the phase" | `phase::NoBoundOnTheErrorIsAPropertyOfThePhase<bound>` | the compiler, every bound has a lift outside it |
| "the surface is a cylinder and not a torus" | `phase::TheImageIsACylinderNotATorus<zeros, depth>` | the compiler, the height falls once per zero |
| "the circle's size is a unit and not a threshold" | `phase::TheAngleIsAUnitNotAThreshold` | the compiler, halves, quarters and sixths name one point |
| "a winding on a cylinder never closes" | `phase::AWindingOnACylinderNeverCloses<pitch, laps>` | the compiler, the phase returns and the height does not |
| "a torus forces the closing and counts the laps" | `phase::ATorusForcesAClosureCount<period, pitch>` | the compiler, the first lap that closes both |
| "the round trip is a reflection with a constant product" | `tube::reflection` | the compiler, `n * (t/2 pi n)` is constant |
| "the truncation is the turning point" | `tube::TheTruncationKeepsOneOfEachReflection<height, density>` | the compiler, every term below reflects above |
| "the tube that would hold the spectrum is log T long" | `tube::TheTubeLengthIsTheErrorBound<length, density>` | the compiler, no fixed length survives the level count |
| "a tree proves once and a graph owes one check per loop" | `graph::ATreeProvesOnceAndEachLoopOwesACheck<nodes, edges>` | the compiler, `E - V + 1` |
| "the plane triangle's loop product is minus one" | `graph::ThePlaneTriangleIsCurvedByOneSign` | the compiler, both orientations, against `Quaternion` |
| "an impl is an edge and an observation is a path" | `toolbox::TheChainClosesToEveryPair` | the compiler's own edge answers, closed by search |
| "a toolbox is quadratic in its declarations" | `toolbox::AToolboxIsQuadraticInItsDeclarations<nodes>` | the compiler, `n-1` declared against `n(n-1)/2` observed |
| "presence is free and absence costs a test" | `toolbox::PresenceIsFreeAndAbsenceCostsATest` | the compiler says yes; only a `compile_fail` says no |
| "a JSON Schema is already a node graph" | `nodegraph::Source::Back` | the compiler, `$ref` as the link, `$defs` as the node table |
| "the picture keeps a spanning tree and drops the loops" | `nodegraph::ThePictureIsTheSpanningTree<nodes, edges>` | the compiler, drawn + omitted = edges |
| "a numbering exists exactly when there is no cycle" | `nodegraph::TheNumberingExistsExactlyWhenThereIsNoCycle` | the compiler, closure against peel on 729 tables |
| "every node registers itself at link time" | `#[derive(Node)]` with `#[node(refs(..))]` | the linker, and the CLI walks what it collected |
| "the declared refs are checked, not trusted" | `maph nodes` | the derived schema, with `$defs` stripped |
| "a preview must keep what the shape is" | `preview::APreviewKeepsWhatTheShapeNeeds` | the compiler, `preserves & needs == needs` |
| "a complex node may be polar or coloured, not a swatch" | `preview::admissible<shape, preview>` | the compiler, the bitmask |
| "a recursive node has no picture" | `preview::OnlyTheRecursiveShapeHasNoPicture` | the compiler, its one preview cannot be drawn |
| "the rate chain is ordered in windows, not eventually" | `rate::TheRateChainIsOrderedInWindows` | the compiler, 64 bits but not 32 or 128 |
| "the two error terms are joined only by a node" | `toolbox::TheTwoErrorTermsAreJoinedOnlyByANode` | the compiler, two rates, two prerequisites |
| "the frontier is what has nothing missing" | `toolbox::TheFrontierIsWhatHasNothingMissing` | the compiler, and `maph toolbox` computes the closure |
| "demand is conserved through the dependency graph" | `toolbox::TheFlowIsConserved` | the compiler, what arrives leaves |
| "the product over primes collects each number once" | `euler::TheProductCollectsEachNumberOnce` | the compiler, 256 numbers, two coefficients |
| "the local factor telescopes without a limit" | `euler::TheLocalFactorTelescopes` | the compiler, `(1-Ax)·partial(k) = 1-A^k x^k` |
| "the congestion moved to the L-function" | `toolbox::TheCongestionMovedToTheL` | the compiler, the flow recomputed |
| "with no goal the graph says nothing" | `toolbox::TheGraphHasNoGoalOfItsOwn` | the compiler, every tube dead |
| "the answer depends on which goal was chosen" | `toolbox::TheAnswerDependsOnTheGoal` | the compiler, two goals two bottlenecks |
| "the flow weights every prerequisite equally" | `toolbox::TheFlowIsUniformlyWeighted` | the compiler, four splits is a sixteenth |
| "the four character tables are instances of one symbol" | `kronecker::TheFourAreInstances` | the compiler, all four, every residue |
| "coprime moduli multiply, which is reciprocity" | `kronecker::CoprimeModuliMultiply` | the compiler, every coprime pair in the window |
| "a twist of two characters is a character" | `kronecker::ATwistOfTwoCharactersIsACharacter` | the compiler, complete multiplicativity |
| "a positive symbol cancels from an inequality" | `period::the_period_needs_rules_not_a_value` | the compiler, and no value is needed |
| "the main term cancels without being evaluated" | `bound::TheUnknownCancels` | the compiler, every coefficient pair |
| "uniform in q means q is absent" | `bound::UniformityIsAbsence` | the compiler, dependent against uniform |
| "the period, the h and the conductor are one law" | `bound::ThreeImpossibilitiesOneLaw` | the compiler, one call three symbols |
| "a nested family of brackets intersects" | `limit::ANestedFamilyIntersects` | the compiler, width exactly 1/k |
| "the limit is unique without a real number" | `limit::TheLimitIsUnique` | the compiler, the tail beats every 1/k |
| "the directed numbers are ordered" | `signed::DirectedNumbersAreOrdered` | the compiler, against the integers |
| "a bracket must be closed to intersect" | `limit::the_ends_have_to_be_in_it` | the compiler, the open family gives nothing |
| "the Frac order is the signed order" | `limit::TheFracOrderIsTheSignedOrder` | the compiler, four denominators both sides of zero |
| "the beano canon and the signed canon are one rule" | `signed::TheTwoCanonsAreOneRule` | the compiler, `2-2`, `-0/7`, `-6/-8` |
| "the determinant is multiplicative" | `linear::TheDeterminantIsMultiplicative` | the compiler, both sizes, singular included |
| "a adj(a) = det(a) I" | `linear::TheAdjugateIsTheInverseTimesTheDeterminant` | the compiler, both sides |
| "a system has one solution exactly when the obstruction vanishes" | `linear::ASystemHasOneSolutionExactlyWhenTheObstructionVanishes` | substituted back and compared |
| "the adjugate identity is a ring identity" | `unitary::TheAdjugateIdentityIsARingIdentity` | the compiler, over Z[i] |
| "a unitary Gaussian matrix has unit determinant" | `unitary::AUnitaryGaussianMatrixHasAUnitDeterminant` | the compiler, and a shear with det 1 is refused |
| "the DFT matrix is unitary" | `unitary::TheDFTMatrixIsUnitary` | the compiler, four cyclotomic fields |
| "the kernel generates every solution" | `linear::TheKernelGeneratesTheSolutions` | substituted for every t |
| "three answers are told apart by two ranks" | `linear::TheThreeAnswersAreToldApartByTwoRanks` | the compiler, all four outcomes swept |
| "the dft and its inverse return n times the input" | `unitary::TheRoundTripIsTheOrthogonalitySum` | the compiler, negative entries included |
| "the trace of the dft is a quadratic gauss sum" | `unitary::TheTraceOfTheDFTIsAGaussSum` | the compiler, `3, 5, 8, 16` |
| "the seesaw is one constant for every lift" | `seesaw::TheSeesawIsAConstantRatio` | the compiler, a produced `c` |
| "the quantifier order is the theorem" | `seesaw::TheOrderOfQuantifiersIsTheTheorem` | the weak form holds where the strong fails |
| "the seesaw's constant cancels" | `seesaw::TheConstantCancels` | the compiler, six lifts, no symbol left |
| "a second moment bounds a count" | `moment::a_second_moment_bounds_a_count` | the compiler, every threshold |
| "parseval is the second moment computed twice" | `moment::ParsevalIsTheSecondMomentComputedTwoWays` | the compiler, four sequences |
| "the finite explicit formula has no error" | `explicit::TheSumOverTheDualIndexIsTheMainTerm` | the compiler, four fields, twelve degrees |
| "a count is not an ordering" | `explicit::APrefixIsNotAnOrdering` | the compiler, a band of two that sits at the top |
| "every prime is inert, split, or ramified" | `inert::TheClassificationIsAPartition` | the compiler, twelve discriminants |
| "over a period the residues halve" | `inert::TheResiduesSplitEvenly` | the compiler, twelve discriminants |
| "the lead is not lost in the window" | `inert::TheLeadIsNotLostInTheWindow` | the compiler, the running count to four hundred |
| "periodising samples the spectrum" | `poisson::ThePeriodisationSamplesTheSpectrum` | the compiler, five blocks |
| "decimating folds the spectrum" | `poisson::DecimationAliasesTheSpectrum` | the compiler, five sequences |
| "the winding number is the root count" | `contour::TheWindingNumberCountsTheZeros` | the compiler, four root sets |
| "refining the polygon changes nothing" | `contour::refinement_changes_nothing` | the compiler, seven root sets -- four of them crowded enough that a coarse walk undercounts |
| "reversing the curve flips the sign" | `contour::ReversalFlipsTheSign` | the compiler, four root sets |
| "a constant sequence converges" | `converge::TheConstantSequenceConverges` | the compiler, three constants |
| "1/n beats every 1/k" | `converge::TheReciprocalBeatsEveryEpsilon` | the compiler, eight epsilons |
| "alternating has no rate" | `converge::AlternatingNeverSettles` | the compiler, six epsilons |
| "cropping terms changes nothing" | `converge::ADroppedTermChangesNothing` | the compiler, eight epsilons |
| "a sum of log-moduli is a log of a product" | `relog::TheRealPartOfALogIsTheLogOfAModulus` | the compiler, four prefixes |
| "a unit carries no size" | `relog::AUnitCarriesNoSize` | the compiler, eight roots of unity |
| "the modulus forgets the phase" | `relog::TheModulusForgetsThePhase` | the compiler, four values and their conjugates |
| "the instance index wraps at both ends" | `nodegraph::TheInstanceIndexWrapsAtBothEnds` | the compiler, six list lengths and every sign |
| "a broadcast is free and a sampling is not" | `nodegraph::ABroadcastIsFreeAndASamplingIsNot` | the compiler, all sixteen wirings |
| "the topology chooses the widget" | `preview::TheTopologyChoosesTheWidget` | the compiler, seven quantities against seven widgets |
| "the curve widget refuses a relation" | `preview::TheCurveWidgetRefusesARelation` | the compiler, eight knot tables |
| "the dimensions are a free abelian group" | `units::TheDimensionsAreAFreeAbelianGroup` | the compiler, seven units and their products |
| "the table agrees with the exponents" | `units::TheTableAgreesWithTheExponents` | the compiler, every declared product |
| "the radian is dimensionless" | `units::TheRadianIsDimensionless` | the compiler |
| "each rung is a frequency step" | `physics::TheLadderIsTheMultiplicationTable` | the compiler, four rungs |
| "the unit round-trips and the value does not" | `physics::TheUnitRoundTripsAndTheValueDoesNot` | the compiler, three rungs |
| "the UI vocabulary stops at acceleration" | `physics::TheUiVocabularyStopsAtAcceleration` | the compiler, four rungs against three socket names |
| "the kilogram is finally used" | `physics::TheKilogramIsFinallyUsed` | the compiler, four kinematic units carry no mass |
| "two routes to one energy" | `physics::TwoRoutesToOneEnergy` | the compiler, force·length against momentum·velocity |
| "the subtype enum also stops at acceleration" | `physics::TheSubtypeEnumAlsoStopsAtAcceleration` | the compiler, the ten live members |
| "the four curves are channels, not rungs" | `preview::TheFourCurvesAreChannelsNotRungs` | the compiler, four channels against a ladder |
| "a constant is not a curve" | `preview::TheConstantIsTheOneThingACurveCannotShow` | the compiler, nine integration steps |
| "the slider is a stairstep" | `demo::TheSliderIsAStairstep` | the compiler, four families across the travel |
| "the slider breaks the guess and not the theorem" | `demo::TheSliderBreaksTheGuessAndNotTheTheorem` | the compiler, four families, thirteen positions |
| "a division by zero is not a counterexample" | `domain::ADivisionByZeroIsNotACounterexample` | the compiler, five numerators against a zero denominator |
| "the renderer cannot change the verdict" | `domain::TheRendererCannotChangeTheVerdict` | the compiler, seven denominators against five renders |
| "a refusal is not an absence" | `domain::ARefusalIsNotAnAbsence` | the compiler, a carried complex value against nothing |
| "three sentences need three carriers" | `domain::ThreeSentencesNeedThreeCarriers` | the compiler, three kinds of no-answer and their statuses |
| "the lift doubles and then stops" | `answer::TheLiftDoublesAndThenStops` | the compiler, four rungs and Hurwitz |
| "the sentinel is the shadow of a lift" | `answer::TheSentinelIsTheShadowOfALift` | the compiler, four rungs projected onto the line |
| "the derivative ladder does not close" | `answer::TheDerivativeLadderDoesNotClose` | the compiler, orders one to eight in three variables |
| "Hurwitz bounds division, not dimension" | `answer::HurwitzBoundsDivisionNotDimension` | the compiler, the sedenions and two doublings past the octonions |
| "the generic rules agree with the hand-written ones" | `tests/matrix::the_generic_rules_agree_with_the_handwritten_ones` | the compiler, Leibniz against the cofactor expansions |
| "the law is generic and checked at five sizes" | `tests/matrix::the_law_is_generic_and_checked_at_five_sizes` | the compiler, sizes one through five |
| "the operator is not const, the comparison is" | `tests/matrix::the_const_comparison_claim_evaluates_and_is_not_always_true` | the compiler, four sizes and a differing corner |
| "reading a Kronecker product through the bit shuffle swaps its factors" | `matrix::the_shuffle_swaps_the_kronecker_factors` | the compiler, 1,296 pairs of two-by-twos |
| "the bit shuffle is the interleave" | `matrix::the_shuffle_is_the_interleave` | the compiler, against `tower::interleave` |
| "the squeeze holds" | `converge::TheSqueezeHolds` | the compiler, four epsilons |
| "two limits agree" | `converge::TwoLimitsAgree` | the compiler, every fraction with |p| < 7 and q < 7 |
| "the congestion moved: the busiest buildable tube is the L-function" | `toolbox::TheCongestionMovedToTheL` | the compiler, a whole unit behind half of one |
| "the round trip carries structure and spends values" | `handoff::TheHandoffCarriesStructureAndSpendsValues` | the compiler, two currencies |
| "a returned tree is a program, re-evaluated exactly" | `handoff::AReEvaluationIsExact` | the compiler, no float reaches a claim |
| "a fold inside a loop is a lost check" | `handoff::OnlyTheSameLoopCountMayComeBack` | the compiler, the guard reads loops not node counts |
| "a zero is a pit and a pole is a spike" | `cone::retains_the_normal` | the compiler, the parity of the order |
| "a cone of order m is m whole turns" | `cone::turns`, `cone::excess` | the compiler, and the fibre count of `i -> m i` |
| "the power map spends the whole budget" | `cone::ThePowerMapSpendsTheBudget<m>` | the compiler, `2(m-1) = 2m-2` |
| "zeros and poles balance, at the larger degree" | `cone::ZeroesAndPolesBalance<a, b>` | the compiler, in the two degrees alone |
| "zetas books never close" | `cone::TheBooksDoNotBalance<zeros>` | the compiler, one pole against many |
| "the normal is retained only on even cones" | `cone::TheNormalIsRetainedOnlyOnEvenCones<order>` | the compiler, the 2:1 map on the holonomy |
| "flips cancel in pairs" | `cone::TheFlipsCancelInPairs<count>` | the compiler, twelve counts |
| "this character is multiplicative, periodic and zero off the coprimes" | `quadratic::Lawful<CHI>` — laws once, values per case | the compiler, for each character |
| "these four characters are genuinely different" | `quadratic::Distinct` | the compiler, on periods |
| "the Gauss sum has squared modulus q" | `gauss::SquaredModulusIsTheModulus<CHI>` | the compiler, in the cyclotomic integers |
| "the Gauss sum squared is parity times q" | `gauss::SquareIsTheParityTimesTheModulus<CHI>` | the compiler |
| "Lean re-checks the character laws against our tables" | `export::gauss_lean()` — generated, `by decide` | Lean's kernel, on the emitted data |
| "one zero, a whole sphere of them" | `quaternion::ZerosArriveInSpheres<directions>` | the compiler, exactly |
| "this branch can be glued" | `sheaf::Branch<turns>` — refuses a winding | the compiler |
| "the table is well-formed, and its tally is the one stated" | `progression::TableIsWellFormed<13>`, `TallyIsHonest<12, 1>`, `foundation::NeedsExactly<2>` | the compiler, per row |
| "a prime that is 3 mod 4 sits above every bound we tried" | `Progresses<N, 3>` — found by search | the compiler, at each bound |
| "the character's series never nears zero" | `StaysClearOfZero<terms>` | the compiler, in exact fractions |
| "primes in each class never stop" | `progression::engine()` — the cited step | Euler and Dirichlet |
| "one full period cancels" | `period_sum` — orthogonality, counted | the compiler, by `gcd`-reduced addition |
| "these pairs shrink towards zero" | `ShrinkingPair<k>` — `1/(2k+1) - 1/(2k+3)` | the compiler, cross-multiplied |
| "the sum comes to pi/4" | `LeibnizAtOne` — the part arithmetic proves, plus one citation | the compiler for the squeeze, Madhava for the value |
| "the smallest divisor of sixteen exists" | `trait Find { const FIRST }` | a `const fn` search, run by the compiler |
| "every number below N" | `ForAll<N, F, P>` with one proof per index | the compiler, if the tuple can be filled |
| "for every n, there is a prime between n and 2n" | `ForAll` + `Witnessed` + a `const fn` search | the compiler, per index |
| "a ≤ b and b ≤ c, so a ≤ c" | `assert_at_most_transitive` | the compiler, per triple |
| "nobody knows yet" | a blank with a note | a person |

## 🧩 the three verbs

- 🧱 **Prove it here** — `typing`, `numbers`, or `bounded N`. The receipt is a type,
  and the compiler is the judge
- 📚 **Cite it** — a leaf that names its source and stops. The wiring is still
  checked; the entailment is not
- 🕳 **Leave it blank** — a type with a status and a note saying exactly what has
  to exist. Never silence, never a guess. In the runtime experiment a blank is a
  third answer, `Unknown`, the way `Poll` has `Pending`: not a pass, not a
  failure, and impossible to mistake for either. The two dimensions stay apart —
  `Poll` outside (is there an answer yet?), `Result` inside (and does it stand?)
  — because "not yet" and "no" are different questions

## 📏 the rules of the dialect

- 🗣 **Plain names, credited sources.** `SharesOnlyOne`, with Stein's algorithm in
  the docstring rather than the identifier
- 🔤 **Two kinds of letter, two rules.** A *famous* symbol gets spelled out —
  `zeta`, `pi`, `gamma` — because it is the thing being discussed. An *argument*
  gets an ordinary programmer name — `x`, `y`, `n`, `d`, `i` — because it is
  plumbing. No `rho`, no `sigma`, no `delta`: those are shorthands for
  "the point", "the real part", "the margin", and the plain words are shorter to
  read than the letters are to decode
- 🧨 **A receipt must be breakable.** Its broken variants have to fail, or it is
  reported toothless
- 🎚 **Every rule of speech is a type.** If you cannot say it in the grammar, the
  claim is refused *by name*
- 🔒 **A gate belongs in a `const fn` body, not in a type.** `At<K + 1>` in a type
  is `E0747`; the same arithmetic inside a `const fn` is fine, and a false case
  becomes `E0080` with your own message. That is what makes a search able to
  refuse at compile time — `examples/bertrand_bounded` is one

## 🚧 where the grammar stops

- ⚠️ `∀` over an **arbitrary** type is still out of reach, but the bounded form is
  sayable: `ForAll<N, F, P>` holds a proof per index, so the tuple can only be
  built when every one exists. Unbounded `∀` remains the sweep or the citation
  here — and in Lean it is a binder, which is why the second kernel is where the
  generics and `where` premises in a declaration become a statement
  ([lean-coverage.md](lean-coverage.md#the-shape-match-binders-premises-subjects))
- ⚠️ `∃` is now sayable — `Exists<WITNESS, P>` — and discoverable, through `Find`:
  the witness comes out of a `const fn` rather than being declared. What is still
  missing is the tie between witness and property; the compiler checks that a
  proof was handed over, not that it is *about* that number
- ⚠️ Bounds compose through **rules**, not derivations — `assert_at_most_transitive`
  and `assert_at_most_plus_preserved` are checks over one triple, because a
  blanket impl would overlap every structural one. The sweep in
  `tests/order_rules.rs` is what makes the impls agree
- ⛔ induction — the engine of most real proofs, and there is no word for it
- ⛔ numbers other than `Nat`, claims about types, and anything computed by
  recursion

## 🧭 the shape of an addition

Every extension so far has been one of three moves, and the next one will be too:

1. **a new noun** — a claim type, so a whole class of statements becomes sayable
   (`Exists`, `ForAll`)
2. **a new verb** — another way to be checked, with its own broken variants
   (`bounded`, the tactic's mirror)
3. **a new reason** — a leaf kind, so the ledger can say what a receipt stands on
   without pretending it stands on nothing

When the three dialects converge on one surface, that will be the DSL. Until then
this card is the honest description of what a person can say.
