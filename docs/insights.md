# How this got thought of

Every idea below is yours. The assistant executed, measured, and was wrong about
several things along the way, but the direction of travel in these notes came from
you, and it came in repeatable shapes. This is a record of the shapes, so the next
project can start from them instead of rediscovering them.

> **the log keeps the old name.** The command-line tool was called `carry` until December 2026, when it became
> `maph`. Everything below is a transcript of what was run at the time, so the old spelling stays — correcting a
> record to match a later rename is how a log stops being evidence. Read `carry <verb>` below as `maph <verb>`.

---

## 🧭 Method — how you move when you don't know the way

### Write the dream state first
> "show me our ideal dreamy state: the code we wish worked"

Before knowing what was possible you asked for the code that *should* exist. This
became the whole working style: write the thing that cannot compile yet, then let
the error messages be the to-do list.

### Faith, stated as a method rather than a mood
> "faith = knowing that we're deliberately writing code that won't compile, in
> order to _use_ the error message as guidance"

Naming it turned a bad habit into a technique, and it went into the skill as a
section. It is why `blanks are types` works instead of feeling like failure.

### Start from the hypotheticals
> "let's come from the top this time; let's try implementing a proof by starting
> with the 'hypotheticals' — a bunch of types that either should exist but don't,
> or don't work _yet_"

Top-down from the claim, not bottom-up from the primitives. It produced the
checked / cited / blank leaf taxonomy, because a hypothetical has to resolve into
one of exactly those three.

### Take the limit as an instruction
> "as the bound vanishes, we take the limit and find the ideal cone"

A calculus move applied to a type system: build the finite version, then ask what
it converges to. It is the reason the cone work has a direction rather than a pile
of instances.

### Delete what is in the way
> "you can remove our mesh version, looks like its getting in the way"

A whole geometry pass, deleted on one line, because it was blocking the
picture. The willingness to throw away a working thing is the rarest of these.

### Guard the budget out loud
> "stop with the fucking OSL already!"
> "see how much time youre wasting on this bullshit that only runs on a cpu?"

The second line is the argument; the first is the patience running out. Both were
needed. A CPU-only path cannot serve an interactive art goal, and saying so
plainly ended a rabbit hole that measurement alone had not.

---

## 🗣 Language — the accessibility rule, applied everywhere

### Plain words, no borrowed authority
> "let's define all of our surfaces in more accessible english. not dumbed-down,
> but not academic (or named after people)"

This is a rule with two edges, and you held both: `scalar`, `vector`, `tensor` are
fine; eponyms are not. It produced `SharesOnlyOne` instead of `gcd == 1`.

### Attribution belongs in the docstring, not the name
> "let's not hide Stein, etc. it should be in docstrings. like a
> `/// SharesOnlyOne uses Stein's algorithm to …` kinda vibe"

The compromise that keeps both: readable identifier, credit preserved one line
down. It is now the house style.

### Write for a reader with eyeballs
> "i'm a human with eyeballs and what the fuck am i looking at"
> "just a little something so us meat-neurons can keep oriented"

Said about a graph render and then about a 3D scene. Both times the fix was the
same: make the artefact answer *where am I* before it answers *what is this*.

### The front page is part of the work
> "readme should be gentle, not a deluge of text. if we got scripts laying around,
> put em in one spot and call em out"

2915 words became 495, and the depth moved to `docs/` rather than being deleted.

---

## 🔁 The transfer — the same abstraction, in a new medium

This is the deepest thing in the record, and you did it three times.

### Types are relationships; values are plugged in
> "my guy, it has to be easier to work backwards via nodes like we do via the
> rust. like the nodes define the relationships, then you just go plug in all the
> values?"
> "can you expose the mathematical variables, and then just plug a shader
> together, or geometry node together?"

You recognised that your Rust pattern — the shape of the thing is the program, the
numbers are just inputs — is not a Rust pattern at all. It is a way of building,
and it applies to node graphs in Blender. That sentence is why the zeta surface became
a graph with `T Scale`, `Height`, `Max Height`, `Hue Shift` as sockets instead of a
baked mesh.

### Give the imaginary part an axis
> "let's not leave out imaginary part"
> "hmmm. let's just go ahead and get into 3d and make imaginary the height?"

Every later image descends from this. The 2D colouring was a picture *of* the
plane; putting `Im(s)` on an axis turned it into a place you can stand in.

### Recognise the shape you already know
> "what about a volume shader using emission? almost (or maybe it is) a signed
> distance field type approach"

You named the object before the assistant got there: a scalar over space, and the
picture is where it is near zero. The whole volume rig is that sentence.

### Put the mathematics into the lighting
> "can we multiply by distance from ye olde 0.5 line to highlight the region of
> interest?"

The critical line became a light cue. This is the project's thesis in one move:
the mathematics is not the subject being illustrated, it is the art direction.

### Borrow from your own other projects
> "this smells a whole lot like the ~/src/pocket/ ISA algebra"
> "there's also another pile of almost similar thinking … in ~/src/strata"
> "could we copy that pattern here to build up more of a [context]"

More than once you reached into another codebase of yours for a structure
that already fit. The pattern is portable because you built it more than once.

### A type has no address
> "i submit for the redneck textbook: 'the difference between a type and a value is
> the same as 'im gonna steal _a_ car' and 'im gonna steal _your_ car''"

The joke is a memory-model argument in a straw hat, and it sharpens the entry above
it into a definition. There are three rungs, not two: "a car" is the type — satisfied
by any inhabitant, occupying no address, therefore unstealable, because you cannot
take what is not anywhere. "The car" is the value — definite, one of them, at an
address. "Your car" is the borrow: not yours, exclusive for a window you promise to
close. So the type says *shape*, the value says *this one*, and `&mut` says
*custody*. That is why the chapter heading is "how to take what ain't nailed down"
and `Copy` is what's nailed down: you take it and it is still on their lawn.

### An f64 is a u64
> "An f64 is a u64. The representation is exact — every float is a well-defined
> number, no approximation in the storage. What rounds is the operations."
> "Proving that floating point is not a field is exactly the kind of statement this
> repository is built to hold: a refusal, not a caution."
> "Precision as a type parameter, like Root<Q>, Chi<Q>, Modulo<N>, Root<Q, CEIL>.
> Then 'this bound holds to 2^-20' stops being a comment and becomes an
> instantiation."
> "Frac carries an arbitrary denominator and overflows; Fix<FRAC> carries a fixed one
> and doesn't — it just can't represent 1/3. So the two are complementary."

The move is to notice that the thing everyone calls approximate is exact in the only
place the crate would store it, so `Double(u64)` makes the *operations* the liar and
promotes "floats are not a field" from a warning to a counterexample — the register
`Broken` and `Lying` already live in. `Fix<FRAC>` is the same instinct pointed the
other way: put precision where every other parameter in this crate already lives, so
mixing two precisions needs a declared edge rather than a silent coercion.

Probed on 1.100.1 with a throwaway module: `+`, `*`, `==`, `<`, `to_bits`,
`from_bits`, unary `-` and `f64::NAN` are all legal in a `const fn`. `f64::sqrt` is
refused (`E0015`) — and that error is about a **method that has not been made const**,
not about the arithmetic being unavailable. The distinction is the whole lesson: a
`const fn` may not *call* something unproven, so the answer is to write the algorithm
instead of the call. Newton's iteration is `while`, `*`, `-` and `<`, every one of
which this toolchain allows, so a const square root is a thing you can have. Write the
function you want into the crate and let the compiler be the one to object.

---

## 🔬 Evidence — where the discipline of this repo comes from

### Name the picture in your head, then ask what it is worth
> "i have a picture in my head that im working from, but i do not know what its
> called … so given that we have the ability to talk about points on lines, does
> that provide us any non-tautological insights to contribute to our GRH claim"

The honest form of the question — *what is this thing called, and is it worth
anything* — is what produced the answer that locus membership is tautological. A
less careful question would have produced a diagram and a false sense of progress.

### Mark the trail, don't fence it
> "slap a big sticky note on this in crayon that says 'this is a picture of the
> hypothesis, inferring things from this picture says jack shit about the proof'"
> "is that an accurate warning? i dont want to unduly dissuade anyone from avenues
> of exploration but want to put up signs … mark the trail but dont prevent people
> from falling to their death lol"

The first version was a joke that landed; the second made it fair. Warnings that
forbid are warnings nobody reads.

### Don't trust a broken instrument
> "you shouldn't assume the web page has good values if we've been finding bugs"

Said when the assistant cited the pages as evidence *while debugging the pages*.
That is the moment the alternating-series oracle became the only source of truth.

### Ask for the mechanism, not the look
> "are things converging on black because they're alpha 0 and the background is
> black, or are they emitting black lol"

Two hypotheses, both testable, and the answer changed the design — emission in a
volume is independent of density, which is why the ribbon was washing out.

### Suspect your own scale
> "am I just being a big idiot and zooming way far out _and_ scaling everything up
> to match?"

The measurement said 37×. Asking whether you had made a fool of yourself was
faster than defending the scene.

### Correct the category, not the number
> "the tower can't run on a gpu but it can RENDER on a gpu"

One word separates two things that had been blurred: the arithmetic is not the
drawing. Everything about the eventual architecture follows from that distinction.

---

## 🫘 The beano lineage, since you asked

You named the trick and then kept reaching for it on purpose:

> "let's talk divisibility; we can exploit our binary peano (beano?) powers of 2?"
> "well we can certainly do comparisons with powers of two really simply, right?
> because of the beano"
> "we absolutely have divisibilty by 8 by virtue of the beano binary stuff"
> "I see 'log' and '^2' and I smell binary beano tricks"

That last one is the habit worth keeping: you recognise an arithmetic shape in
prose — a log, a square, a comparison — and ask whether it has a bit-level
reduction before reaching for the general algorithm. Divisibility by 16, the
bit-length bounds, and `DivisibleBy` all exist because of that reflex.

You also knew when to drop it:

> "you were right to identify my stupid bit array idea, we have regular-ass binary
> operations in const fns we dont have to simulate a lisp machine lol"

The beano is not a religion. When `const fn` grew real arithmetic, simulating
Peano became a tax with no payoff, and you were the one to say so.

---

## 🪆 Don't flatten a distinction the domain actually has

Five corrections in a row, all the same move: a type had merged two things that
are not the same in the mathematics, and each one was caught by asking where the
information lives.

### Put the witness in the type
> "how can you get that trait without *already* knowing 7?"

The first `Exists` took the proof and named the number in a value. Saying *"there
is an n"* with the n outside the type is a wrapper; putting it in the type makes
the claim itself say which number. Introduction carries the witness.

### Discovery is a different verb from introduction
> the same question, pushed one step further

Knowing that a property holds for *some* n does not produce n. That gap is not a
flaw — it is the difference between having a witness and finding one. Naming it
separately gave `Find`: a `const fn` the compiler runs, so the witness is
computed rather than declared.

### The unit of expression is one function, not four impls
> "if the structs we need and the fns we use have the same fields and properties,
> then we can use a macro to generate both"

True, and the boundary is sharp: what has the same shape can be generated, and
what does not — a claim type whose fillability depends on a computed constant —
cannot. The macro writes the plumbing; the sentence stays written by a person.

### A statement can be unfinished, and that is neither true nor false
> "is there still an expressive way to write the shapes if you aren't ready to
> fill the body yet?"

`bool` cannot say *not yet*, so a blank body had nowhere to stand and would have
been recorded as either a pass or a failure. Giving it a third answer is what
makes declaring a shape before its mathematics honest.

### Readiness is not truth, and failure is not readiness
> "Futures can also say notReady"
> "`Future<Output = Result<T>>`"

The third answer started as a flat three-way enum, which merged two questions
into one list. The correction is exact: `Poll` outside — *is there an answer
yet?* — and `Result` inside — *and does it stand?* The failure lives in the
finished value, the way a future's error lives in `Ready`.

Every one of these made a type stricter by making it say less at once. None of
them added a feature.

---

## 🪜 Habits worth carrying

1. Write the code that cannot compile yet, then read the errors as a task list.
2. Ask what the thing in your head is *called* before asking what it proves.
3. When one capability lands, name its neighbours before writing any code.
4. Move computation to where it is cheapest — type, vertex, pixel, or light.
5. Choose the tool that already has the affordances; don't rebuild a camera.
6. When a path only runs on a CPU and you need it live, kill it out loud.
7. Delete the thing that is blocking the picture, even if it works.
8. Hold tensions — *solid and ethereal* — instead of resolving them early.
9. Ask for the mechanism behind a colour before accepting the colour.
10. Put the mathematics into the art direction, not the caption.
11. When a type merges two questions, un-merge them — the nesting is the design.
12. **A sentinel is not a value.** `-1` is always the number minus one; "no quotient"
    is always `None`. The moment they share a spelling — `(0, 0)` for "no quotient",
    `(0, 1)` for "zero, sort of" — two languages disagree and the disagreement is
    silent.
13. **Three ways for something to be absent, and three different shapes.**
    *Overflow:* the answer exists in a bigger structure and we refuse it (`Minus`
    underflow — refuse, don't wrap). *Dimensional:* the operands were never in one
    space, so the expression is ill-typed. *Out of the group:* the element exists in
    the ambient **ring** but not in the **group** you are multiplying in — `C = {0} ∪
    C*`. That third one is a sum type, not an `Option`: `Option` throws away the fact
    that zero is a specific number, and a sum over a full period needs to add it in.

14. **"For all" means three different things, and a project should say which.**

    | the quantification | what it buys | what it costs |
    |---|---|---|
    | `∀ n : usize` — total over machine integers | totality, checked by the compiler | 2⁶⁴ values, not ℕ |
    | `∀ N, ∃ p > N` — a bound in, a witness out | constructive, runnable | the witness must be built |
    | `¬∃ largest` — no maximum | classical, smallest to state | produces nothing to run |

    A runnable proof uses the second row — a function from bound to witness, which is what
    `Progresses` and `change` are. The first row is what Rust can *check*, and it is finite.
    The third row is what a person says out loud when they mean "infinite", and it hands a
    checker nothing. So two sides of a cross-kernel check can agree on the English sentence
    and disagree on the mathematics underneath it, which is exactly the gap that
    `statement::InfinitelyMany::is_proved` returns `false` to mark.

15. **You do not prove that a set is infinite. You prove that nothing finite is big
    enough.** Every obligation in such a proof is finite: a list, a bound, a sum of
    finitely many terms. The shape is `∀ N, ∃ p > N` — for whatever bound you are handed,
    a witness above it — and the witness is *constructed*, not found by searching. The
    infinite never appears on the left of anything; it is the conclusion that every
    candidate falls short. `¬∃ largest` says the same thing in classical logic and is worth
    nothing to a checker, because a contradiction produces no witness and there is nothing
    to run.

16. **Totality is not infinity, and the difference is the domain's type.**
    `fn change(n: usize) -> Option<(usize, usize)>` that never returns `None` is a proof of
    `∀ n` — over `usize`, which is 2⁶⁴ values. That is a very long finite list. Lean's
    `∀ n : Nat` is the real one, because `Nat` is an **inductive type**: the smallest thing
    containing `0` and closed under `+ 1`. Nothing enumerates ℕ; it is generated, and
    `induction` is that generator's elimination rule — one proof, every element. So the
    same English sentence can cover 2⁶⁴ inputs on one side and ℕ on the other, and the gap
    between them is not a detail. It is the reason `statement::InfinitelyMany::is_proved`
    says `false`.

17. **Tail call elimination is the wrong analogy, and being wrong sharpens it.** TCO works
    because the recursive call returns the **same type** — that is what lets the frame be
    reused. A recursion whose type grows has no frame to reuse and no signature to satisfy,
    so the type checker stops it before any question about the stack arises:

    ```text
    Twice<T> for a generic T            ✓ the tower grows a level at a time
    Twice<{ 2 * N::COUNT + 1 }>         ✗ E0747, the type cannot even be written
    fn f<T>(t: T) -> impl Sized          ✗ E0720, cannot resolve opaque type
        { f(Twice(t)) }
    ```

    **Types cannot loop. Values can.** Every unbounded thing in this crate therefore lives
    in a `const fn` body as a `usize`, never as a growing type — which is the beano stated
    as a rule rather than a habit.

18. **The valve is one-way, and it is narrower than "type ↔ value".** Applying a *type
    parameter* is free: `Twice<T>` for generic `T` is a legal type, so the tower grows by
    writing wrappers, one at a time, finitely. What is closed is putting a **computed
    const** into a type position. So a computation can run *down* the tower to a value and
    never climb back up. That is why every gate here that needs a computed shape — 
    `ChiFourAt<3, 2>`, `ZeroFree<1, 200, 1_000_000>` — states the shape and checks the
    numbers instead: the caller names the destination, a `const fn` verifies the
    arithmetic agrees. "State it, it checks" is not a stylistic preference; it is the only
    direction the valve opens.

19. **This tower appends low bits, so a zero base grows nothing.** `Zero::COUNT` is `0`,
    `Twice<N>` is `2 * N::COUNT`, so `Twice<Zero>`, `Twice<Twice<Zero>>` and every deeper
    wrapping are all still zero. Only a `TwicePlusOne` starts a number growing. A demo of
    "the tower grows" that starts from `Zero` demonstrates nothing, and it compiles — the
    failure mode is a test that passes for the wrong reason.

20. **An error bound is a bit-length statement once you take logarithms.** *This one is packy's:
    the framing came from asking whether the hypothesis could be stated for a fixed number of bits,
    and the assistant's first answer was the asymptotic statement restated in different words.*
    "`psi(x) - x` is
    `O(sqrt(x) log^2 x)`" sounds like analysis and reads, in bits, as one sentence: *the
    error in the prime count has half the bit length of the range.* A square root halves a
    logarithm, and a bit length is a logarithm — measured over every `x` below two hundred
    thousand, the gap against `bits(x) / 2` never exceeds **one bit**. The `log^2` factor is
    two times the bit length of a bit length, and it is only noise *asymptotically*: at eight
    bits it costs as much as the range itself, which is the kind of thing a test should pin
    rather than a sentence should gloss. `error::HalfTheBitsWithin` states the slack and
    refuses one that is too tight; `error::HalvingHolds` walks the sweep.

21. **Lower in stages, and let only the last stage know the target's syntax.** The shape this
    repository arrived at by accident is a compiler back end: *HIR* is the claims as Rust
    types (generic, no syntax, checked by the compiler); *MIR* is the recorded algebra
    (`expr::Term` / `expr::Formula`, built with the ordinary operators, every operation a
    node); the back end is one visitor that knows the words `theorem`, `axiom` and `:=`. Each stage
    drops what the one above had, which is the point — and the payoff is that a statement
    cannot drift from its emission, because there is only one place it exists.

    The tell that a stage is missing: a hand-typed string that a second table has to agree
    with. That is what `LEAN_STEPS` was, and deleting it was cheaper than keeping it honest.

    The middle stage now covers `+ * - % ^ < ≤ > = ∧ → ∀` and predicate application, so all
    thirteen leaves of the Dirichlet argument record their statement instead of spelling it —
    the twelve theorems and the cited one, which renders as an axiom. What is left in the back
    end is syntax and nothing else: `Emitter` is the only code in the repository that knows the
    words `theorem`, `axiom` and `:=`.

22. **The same number can be two different objects, and the representation has to say which.**
    *Packy's distinction: `-1` the value and `-1` the answer-is-on-another-plane are different
    representations, and the assistant's job was to find a shape for it.*
    `pi` used as a number is a category error, and so is `i*i = -1` written without saying
    what kind of minus it is. There is a minus that means *a point to the left of the real
    origin* and a minus that means *a plane turned over, your answer is somewhere else*; they
    have the same magnitude, they act the same way on that axis, and they are not the same
    thing. Writing `i*i` with a signed integer silently makes the second one the first, which
    is exactly the fudge the project exists to refuse.

    The fix is not a comment. It is an unsigned magnitude plus a **flip** — *line*, *plane*,
    or both — and the two flips compose as the Klein four-group: two of any minus is positive
    again, which is also why `{1, i, j, k}` multiply like `Z/2 x Z/2`. Adding a line minus to
    a plane minus is *refused*, because a value and a location do not add. The bridge exists
    and is a claim you have to hold: a half turn around a plane **is** a negation when applied
    to a real number, so `APlaneTurnIsANegationOnTheLine` lets you spend one as the other.

    Two implementation traps came with it. First, the product's own minus signs come from the
    table (`i*i = -1`), so they are *plane* minuses — negating them with the line's flip makes
    `i*i` come out as the value `-1` and the bug hides in plain sight. Second, letting the
    product call the bridge's `witness()` to settle a component made `witness()` and `mul`
    call each other forever: the product needs a merge that does not ask permission, and the
    refusal stays where callers can see it.

23. **Doubling works exactly twice, and then the floor gives way.** You can double the reals to the
    complex numbers, double those to the quaternions, and double those to the octonions, and each
    step costs exactly one law: commutativity at 4, associativity at 8. Hurwitz says the list ends
    there -- at 16 you get zero divisors, multiplying stops being reversible, and squaring stops
    being one-to-one. That is the whole "aliasing" story, and it is a statement about dimensions a
    type can refuse: `NormedDivisionAlgebra<16>` does not exist, and asking for it fails the build.

    Two things survive the doubling that are worth having. Every one of the seven imaginary units
    squares to a **plane** minus, so the two-minuses distinction does not blur, it multiplies --
    `SevenPlaneMinuses` checks all seven. And because the algebra generated by a *single* element
    is still associative, powers of one octonion behave: `q^n` splits as `A(a, b) + B(a, b) u`
    again, so real-coefficient functions still cannot see the direction, and zeros arrive as
    6-spheres. The critical hyperplane gets seven dimensions and nothing else changes.

    What genuinely breaks is bracketing, and the counterexample is four characters long:
    `(e1 e2) e4 = e7` while `e1 (e2 e4) = -e7`. In the quaternions a matrix could imitate the
    product; here no associative object can, which is why the octonions show up in places that
    refuse to be represented -- and why a rotor action has to be replaced by the automorphism
    group `G2`, the one that fixes the Fano plane.

24. **Representations that must not be confused will be confused by the compiler's own table.**
    The product's minus signs come from the algebra (`i * i = -1`), so they belong to the *plane*
    flip; a minus you write by hand belongs to the *line* flip. Both spell `-1`, both act as
    negation, and comparing them by representation says "different" in exactly the place a person
    expects "equal". The fix is two predicates and no cleverness: `same_value` compares the
    numbers, `same_as` compares the numbers *and* the provenance. A module that only has one of
    them will teach its reader the wrong lesson, whichever one it picks.

25. **Check the literature before believing you invented it -- and read what it *rules out*.**
    The sphere theorem here was derived from scratch and it is Datta and Nag, 1987: the zero set of
    a quaternionic or octonionic analytic function with real coefficients is a union of
    codimension-two spheres plus real points. Finding the paper did not just confirm the claim, it
    **sharpened** it: the same paper notes that the `n`th roots of a *non-real* element are `n`
    distinct points, so the sphere is emphatically a real-target phenomenon and a sentence like
    "roots alias over the sphere" is only true while the target is central. That correction became
    `OnlyRealTargetsForgetTheDirection`, which is a better claim than the one it replaced.

    The other half of the lesson is what the literature refuses. There is no refereed extension of
    zeta's argument to the octonions, and the reasons are structural, not lazy: slice-regular
    theory is a power-series theory and analytic continuation is not a power series; the
    interesting zeros sit where the Dirichlet series diverges; and non-associativity removes the
    matrix representations that make the quaternionic case work. `docs/literature.md` keeps the
    three tiers apart -- refereed, honest but different, and preprints that should not be trusted --
    because the third tier is loud and the first tier is quiet.

26. **Circulation counts; positivity excludes.** Two integrals get confused because both are
    described as "what the function does along the boundary". The argument principle is a
    circulation: the phase comes back having advanced by a whole number of turns, and that number
    is the zeros inside. Littlewood's lemma is a flux: the boundary integral of `log |f|` gives the
    same count, in real parts. Neither one excludes anything -- they report.

    What keeps zeros out of a region is a **positivity** fact, and for the classical zero-free
    region it is the cosine identity `3 + 4 cos t + cos 2t = 2 (1 + cos t)^2 >= 0` applied to real
    parts of logs. So when a picture suggests "the curl along the cone is what stops zeros", the
    picture is showing the counting half and hiding the excluding half. Both are needed; only one
    of them is ever in the statement of the theorem.

27. **A picture can be a working tool and a genre at the same time.** *Packy's picture: a little
    vortex down in the valley. The question that followed -- does anybody use it, and does it do
    anything -- is what turned it into a search and a module.*
    "Zeros are vortices" is a picture, and it became an algorithm: Delves and Lyness, 1967, count the winding around a box
    and subdivide, which is still how zeros of zeta and its partial sums get located and certified.
    Turing's method is the same idea along the line, with `S(T)` -- the continuous argument -- the
    quantity that turns a computed list into a proof of completeness. So the image earns its keep.

    The same image, unaccompanied by an argument, is also a standing genre of preprint: toroidal
    vortices, mirror axes, destructive interference, no proof. [docs/literature.md](literature.md)
    keeps both, labelled, because the difference between the two is not the picture -- it is
    whether the picture predicts a number that could have come out otherwise.

28. **`O(log T)` is not the hypothesis, and `O(log T / log log T)` is.** The wobble `S(T)` is
    `O(log T)` unconditionally -- Backlund, 1918, and it is the elementary bound -- so quoting it as
    the equivalent of the hypothesis is not a slip of phrasing, it is quoting the wrong rung of a
    ladder whose whole interest is the gap between two rungs. Littlewood's equivalence needs the
    `log log T` in the denominator; the typical size is `sqrt(log log T)`, far below either. Three
    sizes, three different statuses, and a borrowed authority if they get shuffled.

29. **Say whose idea it is, in the artifact.** The bit-length lens in `error.rs` is packy's, and
    for several turns the documents read as though it were the assistant's -- not by any single
    wrong sentence, but by the accumulation of a voice: every explanation told the reader what the
    reading *means* without ever saying who found it. In a project where the point is that a person
    did the thinking and a compiler did the checking, that is the one detail that must not be lost,
    because the checker is reproducible and the thinking is not.

    The rule: when a framing, a question, or a correction came from the user, the module doc says so
    in the first paragraph and the ledger says so in the habit itself. Not politeness -- provenance.

30. **A statement about positions on the line is a tautology; a statement about rates is not.**
    "The zeros are on `Re s = 1/2`" has no content once you are on the line. But
    `Re(zeta'/zeta)` along a line is `(log |zeta|)'`, and its integral is the logarithm back --
    which is precisely the classical zero-free region: the 3-4-1 inequality bounds **real parts of
    logs**, i.e. slopes, just above `sigma = 1`. The method was always a gradient method. The open
    problem is running it at `sigma = 1/2`, not finding a gradient to use.

    And the asymmetry is what makes the question worth asking: a speed bound over a span bounds the
    value (`value <= speed * span`), while a value bound buys only twice the value in speed,
    because a bounded quantity can still jump from edge to edge. Cauchy-Schwarz sharpens it to
    `value^2 <= span * mean square of the slope`, which is exactly how the typical size
    `sqrt(log log T)` appears: the mean square is what is estimated, and the worst height is what is
    not.

31. **The crate had already been making rate bounds under other names.** `SpeedLimitsTheValue` is
    additive, `Progresses` is additive, `WidthsAdd` is additive; `HalvingHolds` is multiplicative,
    a bracket's shrinking width is multiplicative, `ShrinkingPair` is multiplicative. Scattered,
    they read as unrelated tricks; gathered, they are two families and one comparison. A shrinking
    rate beats every additive one within a *logarithmic* number of steps, which is the entire reason
    a halving argument outranks a shrinking-by-a-constant argument and why the bit-length lens
    outranks an additive error bound. The comparison is checkable -- search for the first winning
    step and report it -- so the module does not assert the ordering, it finds it.

32. **A bound on the wobble narrows nothing -- it *is* the statement.** `S(T)` and `psi(x) - x` are
    two coordinates of one object, so "bound the wobble" and "bound the prime error" are one problem
    with two spellings. The reason to care is not narrowing: Turing's method turns an explicit
    inequality for `|S(t)|` *plus* a computed list into a proof that the list is complete, which is
    why there is a refereed literature of constants for that inequality (Trudgian, twice; Amberger;
    Brent-Platt-Trudgian) instead of a table of measured maxima. A computation knows only the heights
    it looked at; a bound covers the gaps.

    Worth saying plainly because the opposite impression is easy: bounding the wobble buys certified
    counts and conditional theorems. It does not buy the hypothesis -- nothing about a count says
    where the zeros are.

33. **Zero is a value; null is not; and the reciprocal is what makes the difference matter.**
    Three outcomes at a point -- an ordinary value, a zero, no value at all -- and conflating the
    last two makes "no zeros here" sound like a claim about holes. It is not: `1/zeta` has poles
    exactly at the zeros of `zeta`, and a zero exactly at 1, so the reciprocal *swaps* the two
    interesting cases. The classical zero-free region contains `s = 1` and is not thereby
    incomplete.

    Programmers have this one for free, which is why it is worth name-checking: `0` is a value,
    `None` is the absence of one, and this crate's `claims::False` is *uninhabited* -- no value to
    hold at all -- while `SameNumber<0, 0>` has a witness like any other equality. Zero is
    inhabited; false is empty. Reading a zero as a null is how a correct theorem gets called
    incomplete.

34. **A limit is not a sample, so an approach cannot see the line.** The values `1/n` are never zero
    and their limit is zero. Every argument of the form "slide towards the critical line and see what
    the values do" is therefore empty: nonzero samples say nothing about the boundary value, and a zero
    at the boundary says nothing about the samples. Zeta is analytic on the open strip, so the
    one-sided limit *is* the value -- true, and worth nothing.

    The general lesson is about proofs, not about zeta: when a claim is about a set, an argument that
    only ever samples the complement cannot settle it, however fine the sampling. That is also why
    zero verification needs a *bound* covering the gaps rather than a table of measured values
    (habit 32) -- the same error in a different costume.

35. **Count the refusals, not just the claims.** The positive inventory of this crate is a table
    anyone can read off; the negative one had never been counted, and it turned out to be
    seventy-five `compile_fail` doctests and a hundred and thirty-eight refusal messages across
    forty-six modules. Ruling things out is the half that keeps the other half honest -- and it is
    the half a reader can check without trusting the prose, because a program that must not build is
    a fact about the compiler.

36. **Survivorship bias, run backwards.** Wald's aeroplane is an argument about a *sample*: the ones
    that returned are not representative. A proof by refusal inverts it -- instead of reasoning from
    the survivors, blow holes until only the shapes that cannot be shot down remain. Two things make
    the inversion sound: there is no sampling (a `compile_fail` is a demand on the compiler for a
    whole family, not a case that happened to fail), and every hole has a name (a refusal is
    checkable, survivorship reasoning is not).

    The limit is worth stating too: each hole is exactly one negation, so the sky must be describable
    in families. Odd `N`, dimension outside `{1,2,4,8}`, a minus from the wrong place -- those are
    holes. What cannot yet be described as a family is still air, however many examples have been
    shot down.

37. **The exponent `1/2` in the 2026 proof is a trade, not a coincidence.** Reading Rubinstein's
    outline of the Alpöge-Claude development: each of `m` theta lifts buys the inert-prime
    divisibility once more, so the gain is **linear in `m`**, while the accumulated cost of the chain
    is **quadratic in `m`**, against a budget fixed by the range. The longest usable chain is
    therefore `sqrt(x)` and the per-step allowance is a square root. That is the same shape as every
    other `1/2` in this repository -- the square root in `error`, the `sqrt(log log T)` of the wobble,
    the `sqrt(x)` of the prime error -- and it comes from the same cause each time: a linear gain
    meeting a quadratic cost.

    Also worth recording, because summaries of the result keep merging them: the August 2026 result
    (41.6% to 67.2% of zeros known to lie on the line, via a rank inequality on the Weil form) is
    *not* the November proof, and Anthropic says itself that the technique does not point at the
    hypothesis.

38. **A toolbox built for fun turned out to be shaped like a proof.** Of the six moves in the 2026
    argument, five already existed here as types -- one-sidedness, a character twist, Chebyshev's
    principle, a norm that charges size, and after today the Gram sandwich and the square-root trade.
    Nothing was built with the proof in mind; each piece was built because a question in this
    conversation made it the next honest thing to check.

    The lesson is not "we predicted it". It is that the *shape* of an argument is much cheaper to
    acquire than its content, and shapes are what a type system is for: a refusal is reusable, an
    estimate is not. The two genuinely missing pieces -- CM theta derivatives with controlled Galois
    conjugates, and theta lifts with the seesaw identity -- are the ones that are not type-shaped at
    all, and saying so is the difference between a map and a boast.

39. **Two pins and a string is an ellipse; two pins and a product is a lemniscate.** The shape has a
    one-line description that is not an equation: foci at `+/-1/sqrt 2`, and the product of the
    distances is a half. The ellipse keeps a *sum* constant; this curve keeps a *product* constant,
    and of all the ovals that can be drawn that way it is the one passing through the midpoint
    between the foci -- which is why the two lobes meet at the origin instead of staying apart.

    It is also the smallest honest instance of complex multiplication forcing divisibility: `sl` is
    the elliptic function of a curve with CM by the Gaussian integers, its Taylor coefficients are
    solved for out of `(sl')^2 = 1 - sl^4` in exact fractions, and every prime `3 mod 4` divides the
    derivative of every order at least itself, while primes `1 mod 4` need not. Nothing is tabulated;
    the coefficients come out of the differential equation and the divisibility is read off them.

40. **Measure the gap against the other side's gaps, not against the whole problem.** Of the 2026
    proof's eighteen named openings -- a twist-density estimate, a seesaw identity, three theorems
    outlined but not proved in the exposition, and thirteen numbered hypotheses -- **none** is
    type-shaped. The three items still buildable here are arithmetic bookkeeping that would improve
    the map and move the proof by zero. The intersection of "we can build it" and "they left it open"
    is empty.

    That is worth computing once, precisely, because "how far are we from X" is almost always asked
    as if the distance were along a route. Sometimes the answer is that the two things are separated
    by a boundary, not by a distance, and the useful action is to label it and stop measuring.

    *Correction (184): one opening **is** type-shaped — the rate. `ratio::TheRatePinsTheLine` checks it,
    so "none is type-shaped" was wrong at exactly one item.*

41. **Curry-Howard guarantees the argument is in the term, not that the term is an argument.** A
    formal proof of GRH is a term, and the term is the proof -- so "the representation is in there"
    is literally true. But a tactic-produced term records the order goals were discharged, not why
    they were true; the 2026 development is 17 million lines, or 76,000 compacted, and nobody reads
    either. What is extractable is finite and specific: the **type** (what was proved, checkable
    against a challenge file), the **axioms** (what it was proved from, so a fourth axiom means a
    different theorem), and the **dependency graph**.

    And the sentence that carries the idea -- "the exponent `1/2` is a trade between linear gain and
    quadratic cost" -- is in none of those. That is why the expository papers exist and are still
    drafts, and why "mirror the statement, audit the axioms, do not read the term" is the honest
    division of labour between a type system and a proof assistant.

42. **Compressing the source does not compress the proof.** The 2026 development went from 17.4
    million physical lines to about 113,000 in Sernau's compact edition -- 0.65%, a factor of 150 --
    and the **fully elaborated** export went from 4.49 GB (readable) to 5.17 GB (compact). It grew.
    Source is notation plus tactic scripts; the term is the proof, and it was never in the line count.

    This is the Curry-Howard lesson with numbers attached: the representation is in the term, the term
    is gigabytes, and no amount of source golfing changes that. What is finite and checkable is the
    statement (a few lines, compared against a challenge file) and the axiom list (three). Line-count
    claims are, in Morrison's phrase on the Lean Zulip, "usually a sign that the claims are nonsense"
    when the code is not published.

43. **No tables of prose in code, not even for a laugh.** A module called "golf" shipped a
    `const CANDIDATES: [Candidate; 4]` whose entries were *sentences* with byte counts, and a claim
    that walked them. It was a joke about compressing a proof statement, and it was the exact object
    this repository has deleted twice: a table standing where a rule or a paragraph belongs. Prose in
    a `.rs` file is prose in the wrong file -- it cannot be checked by the compiler, cannot be derived
    from anything, and quietly becomes an authority nobody re-reads.

    The test, applied to every const table in the crate: **can the compiler derive it from a rule?**
    then derive it (the inert and split primes are `p % 4`, found by trial division, not typed in).
    **is it a sentence?** then it belongs in a doc comment or in `docs/`. What survives is data with
    no shorter description -- the Fano plane triples, the Pythagorean directions -- and those are
    carrying a multiplication table, not an opinion.

    The joke landed better in the conversation than in the repository, which is where jokes about
    proofs belong.

44. **Inventory the tools, not the verdicts.** Asked what an analytic proof needs, the useful answer is
    a list of objects with a have/missing mark, not an opinion about difficulty. Twenty-one tools,
    eight present in some form, thirteen absent -- and the absences are specific enough to act on: no
    Euler product object (though four modules cite one), no derivative operator (only an inequality
    about slopes), no `Re log`, no contour integral, no `chi_d` past `q = 4`, no `L(s, chi)` object, no
    conductor uniformity, no `N(T)`, no density estimates, no Poisson summation, no modularity, no
    lifts, no Euler systems.

    The inventory also *orders* the work, which a verdict never does: the Euler product first, because
    it is the premise four modules already lean on without having it.

45. **Check the inventory against the crate before publishing it.** A list of what is missing said
    `q = 4 only` for characters and `no Gamma` along with it; the crate has `Principal<Q>`,
    `Multiplicative<Q, A, B>`, `SumsToTotient`, `Orthogonal`, a full `ChiValue` arithmetic with
    `multiply` and `sum_directed`, `turn`, `period_sum`, and `symbol::Gamma` with three rules -- one of
    them checked against the tower's own factorial by `GammaAtWhole`. Worse, `progression` already
    carries `EulerProductLog`, `ZetaPole`, `BoundedAtOne` and `SeriesValue` as `Citation` objects that
    name their arithmetic core, which is the crate's whole way of holding a fact about an object it
    does not have.

    Two failures in one page: not reading the modules before describing them, and forgetting the design
    -- facts live in citations, so "the function is absent" and "the fact is absent" are different
    rows. The count moved from 8/21 to 10/21 with no new code at all, which is the tell that the
    measuring was wrong rather than the crate.

46. **One behaviour per family, keyed on the marker's constants -- and three walls that decide the
    shape.** A generic outer type reading a marker trait's **associated constants** is the whole
    pattern, and this crate already had it once without naming it: `progression::Cited<C>` defines
    `witness`, `arithmetic`, `says` and `source` once for every citation there is.

    The walls are what stop it being more general than it is, and each is a compiler error rather
    than an opinion. A **trait method cannot be const**, so behaviour that must run in a `const fn`
    has to be a constant, not a method. **Two blanket impls for one outer type overlap**, and
    coherence refuses them even when no type could be both -- so the cases must be disjoint markers,
    not two traits that happen to be. And **a const generic cannot depend on a generic parameter**:
    the marker may change a value, never a type. Writing `type X<T> = Array<T::N>` compiles; using it
    where a length is needed does not.

    What is left is exactly the useful part: constants on the marker, one generic `const fn`, and a
    family that can be *counted* for completeness rather than assumed.

47. **A generic fact is only as strong as its axioms, and only as wide as its members.** `impl<F:
    Field> InversesExist for F` works exactly as hoped: one impl, every lawful member, and the inverse
    is *found by search* rather than looked up. Two things have to be checked or the fact is empty,
    and both are now claims.

    **One member makes it a singleton.** A generic impl over a trait with one implementor has been
    proved about one object. `TwoHonestMembers` refuses two fields with the same modulus, and refuses
    a family whose only "field" is the one being discussed.

    **Axioms that contain the conclusion make it a tautology.** If `Field` *required* invertibility,
    then `Field => Inverses` would prove only its own premise. So the axioms are the ones that
    distinguish the family, and every law -- inverses, distributivity, commutativity -- is demonstrated
    by the implementor searching its whole modulus in a `const` block. The ring mod six passes
    distributivity and commutativity and fails invertibility, which is what a law should look like:
    it separates the members it should separate.

48. **The family trick lands on the missing tools that are *families*, and nowhere else.** Of the
    eleven items the toolbox listed, the ones it reaches are the ones with members: a quadratic
    character per modulus, an `L`-function per character, a functional equation per conductor. It
    does nothing for a contour integral, Littlewood's lemma, or limits, because those are single
    objects and there is nothing to be generic over -- which is a fact about the tools, not about the
    trick.

    `quadratic` is the demonstration: five laws (signs only, zero exactly off the coprimes,
    multiplicativity, periodicity, and the parity at minus one) written **once** for every character,
    and each character contributing only its own table -- derived from a rule in a `const` block, a
    quadratic-residue search for a prime modulus and a residue test for four and eight. The wrong
    table is refused in a `const` context, and four characters with four different periods keep the
    family from being a singleton.

49. **That which cannot be a float can still be exact.** `zeta_5` is not a real number, so a Gauss sum
    "checked" numerically is checked in floating point, which for a proof is checking nothing. But the
    sum lies in `Z[zeta_q]` -- polynomials in one root of unity of degree below `phi(q)`, integer
    coefficients, reduced modulo the cyclotomic polynomial -- and conjugation is a permutation of
    monomials. So `tau * conjugate(tau) == q` is an integer identity, and it is *proved* here for four
    characters: mod 3, 4, 5 and 8, with `tau(chi_4) = 2i` coming out as `(0, 2)` in the basis.

    The reflex "irrational, therefore numeric" is the same one that turns `pi` into a decimal. The
    right question is not whether the object is a real number but whether the *identity* is arithmetic,
    and a cyclotomic integer ring is where this one lives.

50. **Emit what Lean can check, and say what it cannot state.** The Gauss dumper writes the four
    character tables out of `quadratic::QuadraticCharacter::VALUES` -- never retyped -- and emits
    multiplicativity and the coprimality law as `by decide` theorems over two periods each, so Lean's
    kernel re-checks the same data the Rust witness checked. Broader checks were available: two
    periods in each argument is enough to catch a table that is wrong anywhere.

    What it does **not** emit is the identity that matters, and the generated file says so in the
    source: `tau * conj(tau) = q` lives in `Z[zeta_q]`, and Lean core has no cyclotomic integers, so
    the line would be a comment pretending to be a theorem. The honest split is the one this
    repository keeps arriving at -- the checker states what it can prove, names where the rest was
    proved instead, and leaves a pointer rather than a gap dressed up as coverage.

51. **Zero dependencies is a thesis, and it has a price tag you can point at.** No Mathlib here means
    `lake-manifest.json` lists no packages and `#print axioms` means something exact -- three axioms
    and nothing else. The price is precise too: `tau * conj(tau) = q` cannot even be *stated*, because
    Std has no cyclotomic integers, so the dumper emits the character laws and a comment saying where
    the identity is really proved.

    The trade is worth naming because both sides are true: Mathlib would let Lean prove the Gauss
    identity and talk about zeta, and it would simultaneously make Lean the authority instead of the
    second opinion, which is the one claim this repository is built on. A project that says "the proof
    is a Rust type" cannot outsource the proof to a library and still be saying it.

52. **The trust argument cuts both ways, and it always does.** Writing "a million lines nobody would
    audit" about Mathlib invited the obvious reply: then why trust the ten thousand lines *here*, written
    in a week by two parties who have both been wrong repeatedly today? The reply is correct, and the
    argument was badly put. Mathlib is more trustworthy per line than this repository is; it has been
    read by better mathematicians and built in CI for years.

    What the argument was actually about, once stated properly: the *audit* is only as long as the base,
    and the *claim* changes with the tool. A theorem whose `#print axioms` names three axioms and stops
    can be checked by one person; a theorem resting on a library cannot, however good the library.
    And once Mathlib supplies the lemmas, the proof is Lean's and the Rust side is a sketch -- a fine
    project, but a different sentence on the tin.

    Corollary worth keeping next to it: what makes small code trustworthy is not competence, it is being
    small enough to read and being written down when it fails. Authority is not the only currency.

53. **The standard is one person's grokkability, not the world's.** Not "is this a contribution" and not
    "would a referee take it" -- *can the person who wrote it read the whole thing and believe it*. It
    is a lower bar than publication and a higher one than passing tests, and it settles arguments that
    neither of those settles: a dependency goes out when it makes the audit longer than one person can
    follow, however good the dependency; a claim is worthless when it cannot fail, because an
    unfalsifiable check reads as reassurance; and a mistake gets written into the ledger rather than
    quietly repaired, because the ledger is the one thing that cannot be re-derived from the code.

    Worth naming because it is the criterion the whole repository has actually been using, and stating
    it stops the work drifting toward either of the two louder standards -- publishable, or green.

54. **Credit is a generated list, not a feeling.** "Thanks to everyone" is a sentence; naming Euler for
    the product, Dirichlet for the character, Hadamard and de la Vallee Poussin for the region,
    Littlewood for the equivalence, Selberg for the mean square, Turing for the certification, Datta
    and Nag for the spheres, Hurwitz for the divisibility, and Alpoge, Rubinstein, Sernau, Sutherland,
    Arledge and Naskrecki for the proof and its checking -- that is a list you can audit, and
    `docs/thanks.md` builds it out of the citations already in the repository rather than out of
    memory.

    The correct ratio is worth stating in the artifact too: the mathematics is theirs, most of it done
    without a compiler and some of it by people who are dead, and what this repository adds is shapes,
    refusals and a ledger of its own mistakes. Humility here is not a formality; it is arithmetic.

55. **The beano has a literature, and its name for the idea is "interval propagation".** Bracket rather
    than compute, push the bracket through the expression, and refuse when it gets too wide -- that is
    Gappa and Flocq (Boldo, Melquiond, de Dinechin) for floating-point programs, VCFloat2 (Appel and
    Kellison) for C, and Johansson's arbitrary-precision work for zeta, L-functions and Gamma, where the
    unit of cost is the bit.

    Two things this changes: it makes the trick a technique rather than a quirk, and it shows the two
    functions we are missing to be one -- `Bracket::div` and `Bracket::intersect`. Everything else the
    interval machinery needs is already there, including the width law that makes composition sound.

56. **The operators you are told are missing are usually already there in another module's clothes.**
    "The interval module needs division and intersection" was half wrong: `SignChange` is an interval,
    `BracketClearsHorn` is the empty-intersection case, and Stern-Brocot's mediant is the refinement
    step. What was actually absent was the *join* (max of lows, min of highs, refusing disjointness) and
    the *scaling* (divide by a bracket whose bottom is positive, refusing the one that touches zero).

    Both came out as const fns returning tuples rather than `Bracket<...>` types, because the ends are
    products of the parameters and a computed const generic is refused. That is the valve again, and it
    is worth noting how often the *shape of the missing thing* is decided by a compiler rule rather than
    by the mathematics.

57. **A competition memory fuses two tricks, and one of them is false as remembered.** "Big exponents by
    bits" is exponentiation by squaring: read the exponent's bits, square for every bit after the top
    one, multiply for every set bit, at a cost of `bits + popcount - 2` multiplications -- logarithmic,
    with the bit length as the price tag. The divisor formula is a *different* trick with no bits in it:
    `d(N^b) = prod (a_i b + 1)`, a polynomial in `b` whose degree is the number of primes.

    And the memorable claim -- that `d(N^3)` determines `d(N)` up to two values -- is **false**. Three
    factorisations share `d(N^3) = 256` and give `d(N)` equal to 16, 24 and 36: exponents (1,1,1,1),
    (1,1,5) and (5,5). Brute force found it in a minute, and no amount of remembering would have.

    The lesson is not "don't trust memory" -- it is that the refutation is *cheap* and the artefact is
    better for containing it: `AtMostTwoIsFalse` computes all nine numbers from the three tuples, so the
    counterexample cannot rot.

58. **Change the base and the bracket survives; the polynomial appears only when you evaluate digits.**
    `beta^(b-1) <= n < beta^b` is the beano with `2` replaced, and the sweep over bases 2 to 16 confirms
    nothing in it was special to binary -- only the *convenience* was, because `2^(b-1)` is a shift.

    `digits(n, beta)` itself is a **staircase** in `beta`, not a polynomial: constant between edges and
    one lower past each one, and the edges are exactly the roots of `beta^d = n`. So digit-count questions
    become questions about powers. What *is* a polynomial in the base is the digit **string**:
    `a0 + a1 beta + a2 beta^2 + ...`, of degree equal to its length, which is why writing a number in a
    base and reading it back is a polynomial evaluation followed by an inverse -- and that round trip
    holds in every base up to the sweep.

    Two doc bugs on the way, both mine: `1000` has *two* digits in base 32, not three, because
    `32^2 = 1024`; and I wrote the digits example most-significant-first against a function that is
    least-significant-first.

59. **Binary is cheap because the two arguments of a monomial collapse into one position.** A term is
    `coefficient * base^exponent` -- two numbers, plus a base the sum shares. Store it densely and the
    exponent becomes the index and costs nothing, leaving the coefficient; store it sparsely and both
    must be written, so the exponent must be *evaluated* by squaring at `bits(e) + popcount(e) - 2`
    multiplications. In base two the coefficient is one bit and the exponent is where that bit sits, so
    `0b1011` is `1 + 2 + 8` and membership is `(mask >> k) & 1`: a **coefficient read, costing no
    multiplications at all**.

    That is the whole reason the beano is cheap, stated in the language of the thing it is a special case
    of. And it predicts where it stops being cheap: as soon as the coefficients need more than a bit, or
    the exponents are large and sparse rather than positional.

60. **A tower of two fields into one word works by interleaving, and fails by packing into `i`.** Put the
    coefficient's bit `k` at position `2k` and the exponent's at `2k+1`, and both membership tests keep
    working with a **stride of two** -- nothing evaluated, nothing lost, and no savings either: two 32-bit
    fields make a 64-bit word.

    Pack them as `coeff + i * exp` instead and the storage is exact but the *arithmetic* is gone:
    `(2+i)(3+i) = 5 + 5i`, while componentwise would give `(6, 1)`, so neither coordinate survives. That is
    not a flaw in packing, it is what complex multiplication is.

    The repair is to use an algebra that **splits**: `a + bj` with `j^2 = +1`, whose idempotents
    `(1 +/- j)/2` send it to the independent pair `(a+b, a-b)` where multiplication is componentwise. And
    the price is the halves: an idempotent needs `1/2`, so a split tower in integer arithmetic carries a
    standing factor of two, and every product has a denominator to clear. Half the benefit of a bit is
    spent on the half.

61. **A camera can be a type, if the direction is Pythagorean.** Distance along a ray is a square root in
    general, which kills exactness. Restrict the direction to `(3,4)`, `(5,12)`, `(8,15)` and `|dir|` is an
    integer, so a wall's distance is `(w - pos) . dir / |dir|` -- a rational -- and "nearest" is an integer
    comparison. The projection `scale / distance` is then a rational over a rational, which is exactly what
    `Bracket::divide_by_positive` was built for an hour earlier. The camera is `Sight`, the claim is
    "this wall, and nothing nearer", and every number in it is exact.

    And the cost is worth stating: a lattice ray is a **sparse fan**. It visits the cells on its line and
    nothing else, so a direction whose line leaves the grid between cells sees nothing, and `look` refuses
    rather than inventing a hit. A real raycaster marches every pixel column; this one can only speak about
    the lines it can name -- which is the honest boundary between a renderer and a claim.

62. **The better line algorithm for occlusion is not Bresenham.** Swapping the brute scan for
    Bresenham is the obvious improvement -- O(steps) instead of O(width x height) -- and it is the wrong
    one for a raycaster, for a reason a demonstration makes obvious rather than an argument. Bresenham
    visits **one cell per step**, and when the ideal line passes exactly through a corner it must choose
    one side: the two cells meeting at that corner are never examined. Put walls at `(2,1)` and `(1,2)`
    and look along `(1,1)` from `(1,1)`, and Bresenham sails through the gap while the ray genuinely
    touches both walls.

    Supercover -- every cell the ray touches, corners included -- closes it, and the corner test is a
    cross-multiplication with no rounding: a tie *is* the corner. Three algorithms, three honest
    positions: the brute scan is sound but pays the whole grid; Bresenham is fast and leaks; supercover
    is fast and sound. "Better" needed a criterion before it needed an implementation.

63. **Measure a detour against the list.** After a long rabbit hole of bits, Morton codes, a raycaster and
    Bresenham, the honest count against the twenty-one missing tools is: one moved (the polynomial
    derivative, via `TheDerivativeIsTheLinearTerm` -- Taylor as an exact divisibility rather than a limit),
    one half-moved (the contour integral has gained its *path enumerator*, and still lacks an integrand),
    one gained a second instance of a principle it already had (counting is sound, sampling is not), and
    sixteen untouched.

    Worth doing once per detour, because a good afternoon with a fun problem feels like progress and the
    list is the only thing that can say whether it was. A line algorithm cannot supply an Euler product,
    and the fact that both are "algorithms" is not a connection.

64. **The power rule is a `Pred`, not a bit shift, and that distinction is the whole of it.** Peeling one
    exponent is one constructor off a Peano number; a bit shift would divide the exponent by two, which is
    `Twice`, not differentiation. The coefficient is a multiply, and that is where the rule stops being
    structural -- which is exactly the boundary between what a type can carry and what arithmetic has to
    do.

    The product and chain rules are then checkable outright, because for polynomials there is no error
    term: `(fg)' = f'g + fg'` and `(f o g)' = (f' o g) g'` hold at every integer, so a sweep is a proof
    for the degrees tested. And integration is the interesting one: it is a **relation**, not a function,
    because the constant is lost -- `antiderivative` returns `None` when a coefficient refuses to divide,
    and two different polynomials share a derivative. Same shape as zero-versus-null, one derivative up.

65. **Growth plus an integral is integration by parts, and the discrete version is the one that matters
    here.** Knowing one factor's derivative touches the product's integral, and the price is the other
    factor's derivative -- which is why the identity *transfers* a derivative rather than removing one.
    Stated so the lost constant cannot bite: `f' g` and `(f g)' - f g'` agree at every integer, so the
    integrals differ by a constant, and no polynomial ever has to be subtracted (the first version
    subtracted one and overflowed, because coefficients are unsigned).

    The discrete form, `sum (f(k+1) - f(k)) g(k) = [f g] - sum f(k+1) (g(k+1) - g(k))`, is a telescoping
    identity: exact in integers, true for every range, and it is the tool that turns a sum over `n` into a
    sum over primes. So the second item on the missing list is no longer missing its *identity* -- only
    the analytic input that says the weights are von Mangoldt.

66. **A bit sequence's Fourier transform is a Gauss sum, and Parseval is a popcount.** The DFT of a 0/1
    sequence is `sum over set bits of zeta_N^(m k)`, so one set bit contributes **one monomial per
    frequency** -- the `(coefficient, exponent)` pair of `monomial`, with a bit for a coefficient and
    `m k` for an exponent -- and the whole spectrum lives in `Z[zeta_N]`, which is the ring the Gauss sums
    already built. So nothing here is a float.

    Parseval then reads: `N * popcount = sum |X(k)|^2`. For `0b1011` over four points the spectrum is
    `3, 1, -1, 1`, twelve in squared magnitude, and `4 * 3 = 12`. And when the sequence is a character's
    table the transform *is* the Gauss sum, which makes `gauss::SquaredModulusIsTheModulus` the one theorem
    already standing behind the transform.

67. **`i`, `j`, `k` are planes, not axes, and the typestate that follows is one `xor` plus one sign.**
    `i` does not move `x`; it turns `y` into `z`. So the honest name for `i` is the **`yz` plane**, and
    naming the types `Yz`, `Zx`, `Xy` makes the correction structural -- there is no way to write a type
    that means "the x axis" and accidentally get `i`. Then the product rule is one sentence: two distinct
    coordinate planes give the third, and a plane with itself gives `-1`, which is not a plane.

    Number them `yz = 1`, `zx = 2`, `xy = 3` and the direction of a product is the `xor`, with `xor` zero
    exactly when the answer is real. So the structure group of the smallest non-abelian group is the bit
    trick this crate keeps meeting in `divisors` and `radix`: `(Z/2)^2`.

    The sign is the *order* and cannot be moved onto the letters -- `NoRelabellingFlattensTheSign` checks
    all sixteen candidate labellings, and enumerating a sixteen-element space is a proof, not a sample.
    With `Minus<P>` in the type, nine `Mul` impls carry the sign, and **chaining works for free** because
    `a * b * c` parses as `(a * b) * c`, so a produced sign is only ever the *left* operand -- which is
    the one shape a single generic impl covers. A minus on the right is refused twice over (E0210's
    uncovered parameter forbids the generic shape, and `Minus<P>` has no impl as a right operand), and the
    fully general version -- `type Output = Plane<{ A ^ B }>` -- is E0747, the same computed-const wall as
    ever. So the law stays a table of nine, and nothing in the table is typed: every row is read back off
    the `Mul` impl and compared against `Quaternion::mul`.

68. **Rolling the plane into a sphere holds the argument, not the function.** Inverse stereographic
    projection is three rational numbers, and once the plane is centred on `1/2` the critical line lands
    in a plane through the centre of the sphere -- so the line is a **great circle**, and one quarter turn
    makes it the equator. The sphere's first coordinate has the sign of `Re s - 1/2`, so the two
    hemispheres are exactly the two half-planes. The quaternions are not in the sphere at all; they are in
    the *rotations* of it, and the functional equation is conjugation by `k`. `q` and `-q` giving the same
    rotation is the whole of "4D then 3D then 2D": `4 - 1 = 3` free numbers, `3 - 1 = 2`, and the lost one
    is the sign.

    What the sphere cannot hold is the function. The zeros are infinite, and on a fixed arc points
    separated by a fixed distance are finite, so any compactification of the line has to put an
    accumulation point of zeros inside the domain -- which a meromorphic function cannot survive unless it
    is identically zero. The picture is honest about what it is: a sphere for the argument, a plane for the
    function, and a ruler at the bottom for where the zeros actually are.

69. **The cone at a zero points *in*, and the sphere can only hold books that balance.** A zero is a
    pit: `|zeta|` is zero at the tip and grows away from it. The spikes point *out*, and `zeta` has
    exactly one, at `s = 1`. So "the cones point out of the sphere" is two corrections at once -- the
    wrong sign, and the wrong object, because the cone is a height over the argument and the sphere's
    surface has already spent all three coordinates on the argument.

    The sharp version is a counting theorem, and it is stronger than the arc refusal:
    **on a closed surface the pits and the spikes balance exactly**, because the divisor of a
    meromorphic function has degree zero. For a rational function that is visible with no theory --
    with `p` of degree `a` and `q` of degree `b`, both counts are `max(a, b)`, because the longer
    polynomial puts its extra roots at infinity. `zeta`'s books are one pole against infinitely many
    zeros, so no closed surface carries it, at any size. Three refusals, three different failures:
    the arc runs out of length, the counts never match, and even if they matched the turns would run
    out -- `sum (order - 1) = 2d - 2`.

70. **"Retaining the normal" is the double cover, and the winding's parity is the whole invariant.**
    Walking around a cone of order `m` turns the frame by `2 pi m` -- a whole number of turns, so the
    *surface* closes for every `m`. Lift that frame through the 2:1 angle map and the same holonomy is
    `m` **half turns**, which closes only when `m` is even. So an odd cone comes back with the normal
    reversed, and the reversal is the crate's own `Flip::Plane` -- the minus that is not a value but
    "you are on the other sheet". A simple zero is an odd cone, so every simple zero is a point that
    flips the normal, which is the Ramond-type point of the orbifold literature.

    Only the *parity of the count* survives, because flips cancel in pairs, and that is why the useful
    question is "how many odd cones" and not "which ones". It is also the third thing the double cover
    turned out to buy, after the two in `cover.rs` -- and the first one that is about a surface rather
    than an angle.

71. **A rate in the height is a potential at the pole, and compactifying only relocates it.** From the
    lift, `1 - z = 2 / (t^2 + 1)` exactly, so `log t = -log(1 - z)/2 + O(1)`. A bound of the form
    "grows like `log t`" is therefore a statement about the singularity at the point the closure adds:
    no worse than `-log(1 - z)`, which is the Green's function of the sphere with its pole there. And
    Littlewood's `log t / log log t` says the singularity is *softer than that logarithm* -- softer than
    a pole (a power) and softer than a cone (a finite turn count), i.e. a shape neither of the two
    integers in `cone` can name.

    The refusal is one line and it is the useful part: the sphere is compact so it is bounded
    (`|coordinate| <= 1`, checked), and the wobble is not, so no compactification can *remove* a rate.
    It can only move it from `t -> infinity` to `z -> pole`. **The error term is the hole.**

72. **`sqrt(x)` is a rotor, and `HalfTheBitsWithin` was the double cover all along.** `x^rho` with
    `Re rho = 1/2` is `x^(1/2)`, and a half is `Rotor<1, 1>` -- a turn by `K/(2N)` with `K = N = 1` --
    whose square is a whole turn, i.e. the main term `x^1`. So the gap between the known exponent and
    the hypothesised one is **exactly one rotor**, and squaring the error lands on the main term with
    `isqrt`'s bracket making the half unique. The bit-length statement in `error.rs` is the same
    sentence in another unit, and its `SLACK` is the rounding that a 2:1 map cannot avoid -- which is
    the same slack the cover forces everywhere else.

    Found by asking whether the dimensions bought anything. They did not buy the rate; they named it.

73. **A swirl revisits *directions*; only a cover revisits *points*; and a geodesic does neither.** Asked
    about winding the line around the sphere with a slant so that it "swirls the same points". Three
    objects got separated: a **geodesic** is a great circle, so it closes after one lap and its revisit
    count is one; a **loxodrome** spirals to the pole at constant bearing, crossing every meridian
    infinitely often but at a strictly new radius each time, so the directions repeat and the points
    never do; and a **degree-m cover** is the only one of the three that hits the same point repeatedly,
    which is what `cone::ThePowerMapWrapsOneTurnPerSheet` counts. The slant itself is free and exact:
    the lift satisfies `x/y = a/b`, so every vertical line arrives at the pole along its own direction,
    and with `b` growing that direction flattens to the equator's -- all the lines are tangent at
    infinity and nowhere else.

74. **"Between a wavelet and a modulus" is not between: `|zeta|` is a wavelet coefficient.** The
    approximate functional equation writes `zeta(1/2 + it)` as a sum of about `sqrt(t/(2 pi))` terms, so
    the position is `t`, the scale is `sqrt(t)`, and the value is one coefficient per index -- which is a
    wavelet index, and a modulus is what a wavelet coefficient looks like when you plot one number
    against its position. And the scale is the **half** of the height, the same half as the error
    exponent and the same `Rotor<1, 1>`: quadrupling the height doubles the length, which is
    `TheTruncationIsTheRootOfTheHeight` with no square root taken.

    What the pole buys is a compact index -- `t` becomes a bounded angle, so "uniform in `t`" becomes
    "uniform on a closed interval", which is the only thing compactness ever gives a bound. It does not
    close the swirl.

75. **The error term is the part of the phase the circle cannot see.** `S(T) = arg zeta / pi`, so the
    error is a phase counted in **half turns** -- the same unit `cone::half_turns` uses -- and an angle
    lives on a circle, so `S` and `S + 2` are the *same phase* and *different errors*. Therefore no
    bound `|S| <= B` is a property of the phase: two lifts of one phase differ by 2, so one is inside
    any bound and the other is outside it. **The error bound is characteristically the data a compact
    surface discards**, which is why every compactification in this crate has ended in "the rate
    relocates" rather than "the rate shrinks". That is a sharper statement than any of the three
    refusals before it, because it does not depend on how the surface is built.

76. **Cylinder, not torus, and no attractor at all.** `log zeta = log|zeta| + i arg zeta`, so the image
    is `S^1 x R`: the angle periodic, the height not, because every zero is a trip to `-infinity` and
    the pole is a trip to `+infinity`. A torus is `S^1 x S^1`, which needs the height bounded, which
    needs finitely many zeros -- the same books-do-not-balance refusal, now stated on the magnitude
    instead of the count. And the Lorenz comparison fails for a simpler reason: an attractor is the
    omega-limit set of a flow, while `t -> zeta(1/2 + it)` is a **graph over a strictly increasing `t`**,
    so its omega-limit sits at `t = infinity`, outside the space. No attractor; a curve with a limit at
    infinity, which is the error-is-the-hole sentence one vocabulary over.

77. **The winding is free on a cylinder and only becomes a debt on a torus.** The `2 pi` in "angle times
    line" is a **unit, not a threshold**: a full turn is `2` in half turns, `4` in quarters, `2 pi` in
    radians, and all three are the same circle. What makes the cylinder is the **gluing of the ends**,
    not the distance between them -- `TheAngleIsAUnitNotAThreshold` checks that the phase is unchanged by
    rescaling the circle.

    The correction underneath: the circle is in the **value**, not the **parameter**. `arg zeta` is
    multivalued mod a turn, so the value's factor wraps, while `t` never returns. The object is therefore
    a **helix** -- it winds, the phase repeats every two half turns, and the height strictly increases,
    so no two laps can be the same point. Winding on a cylinder is *unconstrained*; there is nothing to
    pay. Close the height as well and the winding is **forced to return**, at a lap count that is
    computed rather than chosen (`period / gcd(period, pitch)` rounded up to a whole turn). `zeta` has no
    period, so it never has to answer that question -- which is the same reason the cylinder never had
    to answer for its laps.

78. **The tube analogy holds, and `truncation` was the turning point all along.** A speaker in a tube
    sends a wave that round-trips; in the Dirichlet series the same trip is `n -> t/(2 pi n)`, and the
    product is **constant**, so the pairing is an involution. An involution with a constant product has
    one shape of fixed point: `n = sqrt(t/(2 pi))`, which is exactly `wavelet::truncation`. So the
    length of the approximate functional equation is not a cutoff, it is **where the wave turns
    around** -- and the tube's own bookkeeping rule holds: every term below the turning point reflects
    to one above it, so keeping `n <= N` keeps exactly one of each pair.

79. **And the tube's size is the error term.** A tube of length `L` has `2 L T` modes below `T`, linear
    with `L` as the coefficient; the zeros are `(T/2 pi) log T`. Equating them cancels `T` and leaves
    `L = log T / (4 pi)`. So the size of the tube *does* set the reflections, and that is exactly why no
    fixed tube works: the length has to grow with the height, and it grows like the error bound. The
    error term has now been four things -- a potential at the pole, a rotor's half, a discarded phase,
    and the length of a resonator -- and they agree because they are all the same logarithm.

    One caveat worth keeping: a capped tube quantizes because a length *can* close; `zeta` has no length
    to close, which is why the tube has to grow rather than resonate.

80. **A graph owes one check per loop, and non-commutativity is its curvature.** Written as a graph
    rather than a tree, a premise is one node with several outgoing edges, and the shape has an
    invariant a tree does not: `loops = E - V + 1`, the first Betti number. A tree has none, so it
    proves every fact once; every extra edge is a loop, and **a loop is an obligation** -- you have to
    show that going round it returns you to the same node. So a graph does not make a proof cheaper, it
    makes it shorter and more checked, and the exchange rate is `E - V + 1`.

    Whether the loops actually close is the second number, and `planes` is the cheapest graph that does
    not: `i * j * k = -1` one way round the triangle and `i * k * j = +1` the other. Same three nodes,
    same three edges, two answers differing by a sign. **That sign is the curvature of the typestate
    graph**, in the same sense as a cone's holonomy, and it is the smallest non-zero curvature there is.
    Which means the order-dependence of `i * j` versus `j * i` is not an annoyance in the multiplication
    table -- it is the statement that this graph is curved, and a commutative graph would have every loop
    close and prove its paths once.

    packy's framing, kept because it is the reason the module exists: values are positions, edges are
    transformations, and a proof is a path. The tree renderer in `derive` is the span of this graph; the
    loops are what the span cannot see.

81. **A toolbox is a graph of impls, and it is quadratic in its declarations.** packy's "piling up a
    toolbox": an observation like "this number is related to that one by this property" is a relation,
    and a relation with a name is a trait, so `impl ConvertsInto<Signed> for Whole` is a **directed edge**
    and writing it is the whole act of adding it. Nodes are types, labels are traits, edges are impls,
    and an **observation is a path**. A chain of `n` nodes declares `n - 1` edges and reaches `n(n-1)/2`
    pairs, so **the pile is quadratic in its declarations and linear in its audit length** -- leverage
    `n/2`. That is the "one redneck's grokkability" standard as arithmetic: what a person reads grows by
    one per node, what they get grows by the node count.

    The adjacency's `true`s are the compiler's answers (`edge::<A, B>()` only compiles when the impl
    exists), and the closure is Floyd-Warshall in a `const fn`, so a deleted impl fails at the edge rather
    than at the count.

    And the two asymmetries, which are the honest part. **Presence is free; absence costs a test** --
    nothing makes the compiler enumerate the edges it did *not* make, so a toolbox proves everything it
    claims and cannot prove its own completeness. And **Rust refuses multigraphs**: the same trait on the
    same pair twice is E0119, so the pile cannot hold a duplicate observation, which is a gift.

82. **A JSON Schema already is a node graph, and `$ref` is the identity a `Serializer` cannot express.**
    packy's "use serde for the rendering side, each object its own node" -- and the correction is
    `schemars`, not `Serializer`. A `Serializer` has words for structure and no word for *that output
    socket*, so a link (one output feeding many inputs, **by reference**) is unwritable in serde's data
    model on purpose. A JSON Schema has `$defs` for the node table, `$ref` for a link by identity,
    `properties` for the named input sockets, `type`/`format` for the wire type, and
    `additionalProperties: false` for the arity -- so the whole mapping falls out, and
    `#[schemars(extend("x-node" = ...))]` is the "each object knows its own node" dispatch. The crate
    keeps the derive out of the default build because a proc macro is an audit cost it will not pay for
    a picture; the *tables* it would generate are what `nodegraph` consumes.

    And the consequence is the opposite of "the picture loses the loops": a **recursive `$ref` is a
    loop**, so the schema keeps every obligation. What loses them is the *numbering* -- a picture may only
    link backwards, and a numbering exists **iff** there is no cycle. So the renderer's rule is not
    arbitrary, it is acyclicity, and `TheNumberingExistsExactlyWhenThereIsNoCycle` checks that with two
    independent algorithms (a reachability closure and a peeling sort) over all 729 three-reference
    tables on three definitions. One algorithm and a claim would have been the lazy version.

83. **A rendering dependency is downstream of every claim, so it cannot make one false.** The crate's rule
    is that a dependency is out if it makes the audit longer than one person can follow, and packy's
    correction is the right boundary for it: that rule is about the **proof path**. `schemars` generates
    node tables that no claim reads, so it can be afforded where a math dependency cannot -- and what it
    buys is not convenience but the *same* guarantee `bare_name_of` buys: the schema is **derived from the
    types**, so it cannot drift from them. A hand-written node table would be exactly the kind of table
    habit 43 forbids.

    Two things kept it honest anyway. It sits behind a `schema` feature, and **the `suite` gate now runs
    `cargo test --workspace --all-features`**, because a feature nothing builds is a check that cannot
    fail -- which is the crate's own aphorism turned on its own build. And the check is small on purpose:
    the root is the graph, `$defs` are the nodes, the root links them by `$ref`, and the `x-` extensions
    survive the derive. Small enough to read, and it fails if a variant is renamed.

84. **Link-time registration, and the one table it lets you write is checked.** A suite of nodes needs a
    list, and a hand-maintained list is the thing this crate keeps deleting. `inventory` is the right
    answer: `#[derive(Node)]` emits an `inventory::submit!`, the linker collects them, and adding a node
    edits nothing central. `carry nodes` walks the lot and prints the graph.

    The derive takes one declared thing -- `#[node(refs(..))]` -- and it would be a lie waiting to happen,
    so the CLI checks it against the **derived** schema instead of trusting it.

    And the check found the real structure on its first run: `schemars` puts the **transitive closure**
    into `$defs`, so reading the whole document made `Graph` look like it referred to `Source` three
    steps down. The direct edges are the `$ref`s *outside* the definitions table. So a schema carries two
    different graphs at once -- **direct edges in `properties`, the closure in `$defs`** -- and a picture
    has to unroll the second. Reporting both separately is the honest form of the table.

    Same asymmetry as ever, now at link time: **presence is a `submit!` and absence is silence**, so a
    node behind a switched-off feature is invisible and unreported.

85. **A preview is a choice from the type, and admissibility is a preservation test.** At Blender time a
    node wants to show itself, and both halves of that are answerable without taste. The *choice* must
    come from the shape and not the data -- otherwise two nodes with the same schema could preview
    differently and the picture would be claiming something the schema does not -- and Rust gives that
    for free, since `preview_for` is a `const fn` of the shape and cannot see a value.

    *Admissible* is the real rule: a shape **needs** certain information kept, a preview **preserves**
    certain information, and the test is `preserves & needs == needs`. So a complex node may be a polar
    plot or a colour wheel (both keep magnitude and hue), and may **not** be a bare swatch (hue only).
    A texture ties with the wheel, which is exactly why choosing between them is taste and not
    correctness. That is the whole of packy's question answered by one bitmask.

    And the punchline is the recursive shape: its only need is *structure*, only the graph preview keeps
    structure, and a picture cannot hold a cycle -- so **the nodes that most need showing are the ones a
    picture cannot show**, and the tool for them is `graph`'s loop count rather than a renderer. The
    display rule and the acyclicity rule turn out to be the same rule.

86. **The round trip has two currencies, and I had the wrong rule.** I wrote "the handoff goes out and not
    in, because a float cannot enter a claim", and packy's correction is exact: Blender is for rendering
    and tree-fiddling only, the inaccuracy of the *values* does not matter, and we want to come **back**
    to Rust through the nodes. The mistake was treating the handoff as carrying values both ways.

    It carries two things. A **value** is an integer exported as a float -- lossy by a known, bounded
    amount (the mantissa), and **disposable**, because nothing reads it back. The **structure** is the
    graph: nodes, kinds, links -- and it comes home, exactly. What returns is a *program*, and Rust
    re-evaluates it in `usize`/`i128`, so no float ever reaches a claim even though the picture was made
    of them.

    And the real hazard is not rounding at all: **a renderer is a compiler too.** Blender folds constants
    and drops unused outputs, so a tree can come back with fewer nodes. Usually a gift; in one case a
    disaster, because **folding a node inside a loop closes the loop and deletes an obligation**. So the
    importer's guard must not be "the node count matched" -- a fold outside every loop is harmless and
    should pass -- but **"the loop count did not fall"**, which is `graph`'s `E - V + 1` again. Third time
    the same count has decided something: it is the shape of a proof, the shape of a screen, and now the
    shape of what may come back.

87. **The toolbox is a graph now, and the advice is computed.** Each of the twenty-one tools has a `have`
    column and a `needs` list, `needs` being the edges; `carry toolbox` reports the frontier (not started,
    prerequisites built), the blocked, and the **closure** each unfinished tool would bring. It is a
    closure and not a step, because finishing the Euler product builds the `L`-function, which builds
    uniformity in the conductor, which builds Landau -- counting one edge would undervalue exactly the
    tool the argument needs most. The answer: **the Euler product brings five**; Poisson and `Re log`
    bring three; everything else startable brings two or fewer. Two of the four roots -- contour integral
    and limits -- unlock nothing on their own, which is also worth knowing before starting one.

    Two of my own first guesses were wrong and the computed table fixed them: `L(s, chi)` looked like the
    best next edge (four behind it) until the rule said a half-built tool whose own prerequisite is
    missing is **not startable** -- and `argument principle` needed `contour integral`, an edge I had left
    out of the table entirely.

88. **Encoding the rate of each error term found three nodes, not an edge.** packy's idea, and it works
    the way he meant: write the *shape* of the rate beside each error term and the omission shows up. Two
    error terms -- the counting error at `T^(1/2)` and the wobble at `log T` -- are different shapes, so
    they are two nodes; the thing that joins them is the explicit formula, which the twenty-one-item list
    never contained. **A missing edge became a missing node**, and a node is what a graph can act on.

    And two things about the encoding itself. The shapes are ordered **in windows, not eventually**:
    bit lengths keep whole bits, so at 64 bits `log log T` is three and `log T / log log T` is four, but at
    128 both are four. The functions are ordered for all large `T`; the measurement is not -- which is
    worth a claim, because every rate statement in this crate is a measurement, and `error`'s ladder is
    safe only because it compares *the same encoding* on both sides. And the two error terms are an order
    of magnitude apart (7 bits against 32 at a height of 64), which is exactly why nothing cheap can
    compare them: the explicit formula is the only honest join.

89. **The slime mold's computation applies: push demand and let dead tubes die.** `Physarum` solves
    network problems by flowing fluid and pruning what carries nothing, and the toolbox graph is the same
    shape, so the same step applies. Demand starts at a goal; a **built** tool absorbs what reaches it
    because it can already satisfy the ask; an unbuilt tool splits its demand among its needs; a tube
    carrying zero is a dependency no goal uses.

    Asking for Landau: `L(s, chi)` carries **a whole unit and is stuck**, because the Euler product is
    missing; the Euler product carries **half a unit** and is the busiest thing that can be built; and
    **seventeen of twenty-four tubes are dead**. That is a better diagnosis than the closure count gave,
    and it is a different kind of statement: not "eight tools are missing" but *one blocked tube carries
    everything*. The closure count said what is missing; the flow says where it is stuck.

    Two laws kept it from being a heuristic shaped like a physics: demand is **conserved** (a built tool
    absorbs, an unbuilt one passes on exactly what it holds) and the even split returns its remainder to
    the first need, so nothing is lost to truncation. Without conservation the numbers would only look
    like a flow.

90. **The Euler product is a counting fact, not an analytic one, and the counting half is checkable.** What
    makes `sum a(n)/n^s = prod_p (sum_k a(p^k)/p^(ks))` true is that every whole number has exactly **one**
    vector of prime exponents -- the product over primes assembles each `n` once and no `n` twice. So the
    object built here is `euler::{from_exponents, exponents_of, series_value, local_value}`: the number and
    its exponent vector determine one another, and `a(n)` computed by counting prime factors equals `a(n)`
    computed as a product of local values, at all 256 numbers of a four-prime window. The convergence is
    cited, because there is no zeta in this crate to converge.

    Two things kept the check from being vacuous. It runs for **Liouville** as well as for `1`, so the
    agreement is not `1 == 1` all the way down; and the local factor's telescoping is stated so that no
    limit is taken -- `(1 - Ax)(1 + Ax + ... + A^(k-1)x^(k-1)) = 1 - A^k x^k` exactly, in `Frac` -- which
    is the whole content of the geometric series that the analytic hypothesis would then need to finish.

    And the graph moved on its own. Marking node 1 `Whole` made `L(s, chi)` startable, took it from
    blocked to the busiest buildable tube in the flow, and dropped `reachable_after(1)` from 5 to 0 --
    without a line of prose being edited. The claim that used to say "the Euler product carries the
    congestion" is now `TheCongestionMovedToTheL`, because a computed graph makes a *movement* the thing
    worth asserting.

91. **The graph tells us what it wants only about structure we asserted, and the compiler only ever says no.**
    packy asked whether, between the graph and the compiler, the machinery now tells us what to do. It does
    not, and the boundary is worth writing down because it is three different kinds of knowledge wearing
    one word.

    **The graph** answers questions about an edge set **we wrote**: the frontier is topology, the flow is a
    conserved quantity, the leverage is a closure. All of it is exact given `needs` and `have`, and none of
    it can discover that `L(s, chi)` needs the Euler product -- somebody asserts that. **The compiler** only
    refuses: it will not tell you what to prove, it tells you the thing you wrote is not it. Together they
    are a consistency checker and a refuter, not an oracle.

    Two things made that concrete enough to be a claim. **With no goal the graph is silent**: `load_for(0)`
    is zero everywhere, nothing is heaviest, and every unbuilt tube is dead -- so `carry toolbox` now takes
    the goal as an argument and prints a menu when it is not given, because choosing the goal is the
    reader's first job and not one the tool can do. And **the answer is a function of the goal**: toward
    Landau the busiest buildable tube is `L(s, chi)`; toward the theta lifts it is Poisson at a whole unit.
    Same graph, two answers, and nothing in the crate can say which goal matters.

    Which leaves the standing loop: **we guess the node and the edge, the graph ranks the guess, the
    compiler vetoes it.** The one input the crate cannot supply is what the work is for.

92. **Following footsteps is cheap *because* they cost energy to make, and that is the premise of everything
    here.** packy's framing, and it is better than the trust argument that preceded it. A proof is a
    witness, and checking a witness is cheaper than finding one: Dirichlet found the way through, and every
    step he left justifies itself **locally** -- checked against its own statement and premises, never by
    re-deriving the trail -- so it replays in an order the finder never had. That is why a seventeen
    million line proof is readable by a person at all, and why this crate's audit is linear in claims
    rather than exponential in search.

    The toolbox graph is that made explicit: the `needs` edges *are* somebody's footsteps, `carry toolbox`
    replays them, and the frontier -- four roots with nothing in front of them -- is exactly where the trail
    stops. Everything the graph decides is derived from energy somebody else spent.

    And the caution that keeps it honest: **a rut looks like a footstep.** Bresenham is cheap and skips the
    corner; the brute scan is expensive and sound. Counting rather than sampling, and making every assertion
    able to fail, is how you tell a trail from a worn groove. Energy spent is evidence something was there,
    not that it led anywhere.

93. **No -- the eighteen-wheeler was carrying a different load. The 2026 argument's own steps were not
    nodes.** packy asked whether every step we suspect was on the table. It was not, and the gap was
    structural: the twenty-one were the **classical inventory**, and the paper's contribution is precisely
    the moves that inventory does not contain. Adding them took the table to 34 and put **one** of the ten
    already in place -- `rate::QuadraticCostMeetsBudget`, which is move six stated as an equation and had
    been sitting in `rate` since the beginning with nobody connecting it.

    The flow to the conclusion is the payoff, and it says something about the *shape* of the argument:
    demand thins to a **sixteenth** by the paper's middle moves, so the load sits in the classical inputs
    underneath. **Most of the work, measured this way, is not the new steps but the machinery they stand
    on** -- which matches the compression numbers, where the new mathematics is a thin layer over
    Mathlib-scale foundations.

    Two limits got promoted to claims rather than caveats. The split is **equal** because nothing here
    knows a prerequisite matters more, so a sixteenth means "one of sixteen equally weighted paths"
    (`TheFlowIsUniformlyWeighted`). And the earlier "the goal is ours" now has a companion: **the weights
    are ours too**, and neither can be checked.

    The size refactor paid for itself immediately: two loops in `reachable_after` still said `21`, so it had
    been **blind to nodes 22-24** since they were added. Naming the length as `COUNT` found it, and the same
    class of bug is what the `style` scan and the `nodes` check exist for.

94. **A transcendental number needs a symbol with rules, not a value -- and I refused something that only
    needed a symbol.** I wrote that the Chowla--Selberg period "cannot be an object here" because it is
    transcendental, and added a `Have::Refused` state so the graph would stop recommending it. packy's
    correction: *transcendentals aren't numbers, treat them as an opaque symbol with rules like pi*. He is
    right, and `Pi` had been in the crate since the beginning saying so -- `pi` is transcendental, has no
    ratio and no decimal, and is carried as a marker whose work is done by integer angle arithmetic.

    The period needs exactly two rules, and both are exact: a **group law** on one discriminant, and
    **cancellation** from both sides of an inequality because the symbol is positive. The second is the move
    the argument makes -- the period arrives on the prime-sum side and has to go away -- so the symbol is not
    a stand-in for a value, it is the thing the proof manipulates. What is cited and not checked is that the
    constant `L'/L(1, chi_d) - gamma` *is* that period.

    The over-refusal is the lesson: "no value exists" and "no object is possible" are different sentences,
    and only the first was true. The `Have::Refused` state stays -- it is a good state -- but nothing is in
    it, which is the honest measure of how wrong the first answer was. And the narrower refusal survives as
    `kronecker::ThePeriodIsTranscendental`, uninhabited, saying only that no *value* is available.

95. **Three "impossibilities" were one law, and the tell is that each one is an unknown that must vanish.** The
    period has no value, the main term `h` is never evaluated, and the conductor `q` must not appear -- three
    sentences that each read like a missing type. They are one algebra. A `Bound` is a coefficient times an
    `Unknown`, and the only operation that matters is **cancellation**: divide two bounds carrying the same
    symbol and the symbol goes, leaving exact arithmetic in `Frac`. "Uniform in `q`" is then not a quantifier
    order at all, it is **`q` absent from the answer** -- which is a property of the answer's shape.

    `ratio_cancelling` refuses two different unknowns, and that refusal is the honest half: a ratio of two
    *different* unknowns genuinely depends on theirs, which is the question, not the answer.

    Three nodes moved to part-built on one fifty-line module, and the pattern is worth remembering as a
    question to ask of any node that looks impossible: **is the obstruction a value, or the absence of one?**
    If it is the absence, the symbol algebra usually already has it. The remaining real obstacles in the table
    are the three theorems, which are analysis and not representation.

96. **A foundation with no outgoing edge is a table error, and the display was hiding it.** `limits` had been
    the crate's oldest refusal -- "the reals are complete" as a named principle and nothing else -- and
    building it turned out to be a bracket problem, not a real-number problem: a limit is a **nested family
    of brackets that shrinks**, epsilon is `1/k` for a whole `k`, and the limit is what survives the
    intersection. `Nest::<8>::around_one()` has width exactly `1/k` per step, which is what makes "beats
    every 1/k" a statement about integers.

    But the real find was in the graph. `10 limits` had **no outgoing edge at all**: every analytic tool rests
    on limits -- a continuation is a limit, a sum over zeros is a limit, an integral is a limit -- and the
    table had it as a leaf, so its advice recommended branches and never foundations. Five edges were
    missing (3, 9, 24, 19, and 15 which needs the argument principle rather than limits directly).

    **The advice moved.** Poisson had been the top recommendation at three, and dropped to one, because theta
    modularity also needs limits: Poisson alone was never going to unlock anything. `limits` took the lead.
    A missing edge does not just understate a node, it *misattributes* the recommendation.

    And two display bugs are why it went unnoticed for several rounds: a half-built tool printed `part`
    whether or not its own prerequisites were met, so a blocked prerequisite looked like progress. It now
    says `part, blocked` or `part, ready`. **A column that cannot show a distinction is how the distinction
    gets lost.**

97. **"What is left" is a question that should produce a list, and the list was two structural gaps and one
    convention.** Node 10 is `part`, which is my judgement; stating it turned up:

    **Two signed rationals.** `signed::Directed` is a flag plus a magnitude, `lemniscate::Frac` is a signed
    `i128`, and `limit` picked `Frac` -- so a nest's ends are `Frac`s while `interval::Bracket`'s ends are
    `usize`. `Bracket` is unsigned, so a limit's bracket cannot be the crate's bracket, and the right shape
    is `Bracket` plus a direction: exactly packy's "rate and directionality". That needs one signed rational
    to *be* the signed rational first.

    **`signed` had no comparison.** Addition, multiplication, reciprocals, a canonical form, and no way to
    ask which of two numbers comes first -- which is why `limit` grew its own `le`. Now `signed::compare`
    exists and `DirectedNumbersAreOrdered` checks it against the integers on a sweep, including the case that
    catches sign comparisons in practice: minus a half is *below* minus a third even though a half is above a
    third.

    **A convention nobody stated.** `Nest::intersects` takes the widest common bracket, which is closed-
    interval arithmetic; for `(0, 1/k]` the closed reading has `[0, 1/8]` and the open reading has nothing,
    and the arithmetic cannot tell. So `contains_open` asks the strict question and `TheEndsHaveToBeInIt`
    shows the two disagreeing on identical numbers. **A module that picks a convention has to say which one**,
    and mine did not.

    The mathematics was never what was left: a nested family has a common point and the limit is unique, both
    checked. What remains is one number type and one comparison, which is a refactor.

98. **Two signed rationals is not a duplication to resolve -- it is the rule applied correctly.** I called it
    "two signed rationals, and `limit` picked one", as though the fix were to merge them. It is not. The crate's
    split is **a type parameter for what is known, a value for what is computed**:

    ```text
      Directed<NEGATIVE, N, D>   the sign is a TYPE    a statement: "this is negative"
      lemniscate::Frac           the sign is a VALUE   a number: add two, the sign falls out
    ```

    `Directed<true, 1, 2>` is not a number that happens to be negative, it *is* the assertion, and applying a
    type parameter is free. `Frac` is for arithmetic, where no sign is known in advance -- and a **computed**
    sign cannot be a type parameter, which is E0747 and the reason a nest of eight brackets cannot be built
    out of `Directed` at all. So `limit` is right.

    The replacement for `Directed`'s promise is not a merge but a *layer*: `interval::Bracket` is
    **`usize`-only**, so a limit's bracket cannot be the crate's bracket, and the missing object is a signed
    bracket -- `Bracket` plus a direction. That is the real gap, and it is one object wide.

    And the comparison is now settled the way a duplicate should be: `signed::compare` is *the* order, `limit::le`
    is an adapter, and `TheFracOrderIsTheSignedOrder` converts one dialect to the other across four
    denominators on both sides of zero and insists they agree -- **a cross-check, not a delegation**, because
    delegation hides the duplicate and agreement proves it harmless.

99. **Signedness was already there, by proximity to beano, and I built a second one before noticing.** packy's
    question. [`crate::binary::Minus`] is signedness by proximity: a subtraction that refuses to underflow and
    canonicalises `2 - 2` to `Zero` rather than `Twice<Zero>`. That is **the same decision** `signed::Directed`
    makes explicit -- a negative magnitude is unrepresentable, and there is one zero and it is unsigned -- so
    the two layers are one rule at two levels, and `TheTwoCanonsAreOneRule` puts the same numbers through both.

    What this session actually added was not a sign. It was a **comparison** (`signed::compare`, which was
    genuinely absent) and a **place for the sign to be a type**. The sign itself had been in the crate since
    the beano layer, which is the third time in this session that the answer to "we need a new object" was
    "we already have it, at a different level": the period needed a symbol, uniformity needed an absence, and
    the sign needed the subtraction that refuses.

    The check that makes it real is the double negation, because that is where sign rules are usually wrong:
    `-6/-8` is `+3/4` in `Frac` because the denominator's sign folds in, and `(true,3,1) * (true,1,4)` is
    `(false,3,4)` here because two negatives multiply to a positive. Same answer, different machinery.

100. **Matrices give monster nodes without any cleverness, because every statement about a square system is an
     integer identity once denominators are cleared.** Three claims cover the whole of what a square system
     does: `det(AB) = det(A)det(B)`, `A adj(A) = det(A) I`, and `Ax = b` has one solution exactly when
     `det A /= 0` -- which is Cramer's rule, written down and **substituted back**.

     That last check is the one that earns the module. A sign error in the adjugate, a transposed index or a
     swapped cofactor all survive every argument; they die the moment the answer goes back into the equations
     and is compared with `b`. So the module's real test is not "does Cramer's rule look right" but "does the
     number it produced obey the system", which is the only question a linear system ever asks.

     Two mechanical notes worth keeping. Array equality is **not const-stable**, so a matrix claim compares
     entries one at a time -- the same wall as tuple equality and `Option` comparison. And the honest refusal in
     `solve2` is `None` rather than a least-squares answer or a pseudo-inverse: a singular system may have none
     or infinitely many, and a function that does not know which should say so.

     [`crate::gram`] already had the argument's one matrix. What was missing underneath it was exactly this:
     that a determinant is multiplicative, and that an obstruction to a system is a determinant and not a
     coincidence.

101. **A complex matrix buys two things that are still integer statements, and one of them the crate already
     had.** `det(A adj(A) = det(A) I` is a **ring** identity -- it needs no field and no square root -- so it
     survives the move from `Z` to `Z[i]` verbatim, which is why a determinant never needs division. And
     "unitary" becomes checkable because `|det|^2` is a **sum of two squares**, a whole number: the
     determinant of a unitary is a unit complex number, and a unit is `1` in a whole number's clothing.
     `AUnitaryGaussianMatrixHasAUnitDeterminant` sweeps unitary Gaussian matrices and checks `|det|^2 = 1`,
     and deliberately keeps `[[1, i], [0, 1]]` in the sweep: **det 1 and not unitary**, so the claim cannot be
     mistaken for an equivalence.

     The punchline is the unitary matrix the crate already had. The DFT's entries are `zeta^(j k)`, and
     `F F* = N I` is exactly the **orthogonality of roots of unity**:
     `sum over k of zeta^(k m)` is `N` when `m = 0` and `0` otherwise. So the reason [`crate::spectrum`]'s DFT
     can be inverted is a sum of cyclotomic integers coming out a whole number -- not an analytic fact about
     integrals -- and the `1/N` in the inverse transform is the diagonal `N` divided back out.
     `TheDFTMatrixIsUnitary` checks every `m` for the four fields the crate carries.

     Which is the pattern again: the object was already in the crate, and what was missing was the sentence
     that says the two modules mean the same thing.

102. **`Option` was the wrong type and the right one is a generator.** I wrote "a singular system may have none
     or infinitely many, and a function that does not know which should say so" -- and then returned `None`,
     which is exactly the function that does not say which. packy spotted it.

     The solution set of a square system is an **affine subspace**, so there are four answers and not two:

     ```text
       rank A < rank [A|b]     ->  none
       rank A = n             ->  exactly one, by Cramer
       rank A = rank [A|b] < n ->  a base point plus the kernel
       rank A = 0             ->  the whole plane, or none
     ```

     And the second arm is not a list, it is a **generator**: one base point and one direction. The thing that
     killed uniqueness -- the kernel -- is exactly what produces the solutions, which is worth saying out loud
     because it is the reason a singular system is not a failure but a *family*.

     The check that earns it: put `base + t·direction` back in the equations **for every integer `t`**. Plus two
     facts that make it a line and not a coincidence -- the direction satisfies `A v = 0`, and the base point
     satisfies the system -- and one that separates the two singular cases: when `b` is not zero the line does
     not pass through the origin.

     And the consistency test was wrong on the first attempt. I used a minor that is not a minor. The correct
     condition is that **both 2x2 minors of the augmented matrix vanish**, which is `rank [A|b] <= 1` written
     out -- `x + y = 3` with `2x + 2y = 6` is consistent, and my test called it inconsistent until it was fixed.

103. **The DFT thread finished, and it ended on a genuine theorem plus a bug the round trip caught.** Unitarity
     gave `F F* = N I`; the *inverse* then follows for the same reason, and the round trip
     `inverse(dft(x)) = N x` is checked with the division postponed -- the same move as the adjugate. The
     round trip immediately found a bug: my scaling loop added `times` copies of a term, which **silently does
     nothing when `times` is negative**, so every negative entry of an input sequence vanished. The fix is a
     `scale(i64)` on the cyclotomic element with the sign handled, and a note that this is worth not writing
     twice.

     And the thread's real payoff: **the trace of the DFT matrix is a quadratic Gauss sum.** `crate::gauss`'s
     `tau` weights roots of unity by a *character*; the diagonal of `F` weights them by the *square of the
     index*. So the trace is `sum of zeta^(j^2)`, and its squared modulus comes out

     ```text
       N odd                 |trace|^2 = N        (3 and 5 here)
       N divisible by four   |trace|^2 = 2N       (8 and 16 here)
     ```

     which is why the fourth and eighth roots of unity carry a `sqrt(2)` that the third and fifth do not. Same
     shape as `|tau|^2 = q`: a cyclotomic integer's modulus coming out whole, and the whole number being the
     phenomenon rather than an approximation to it.

104. **Curry--Howard: "it is analytic" was the wrong objection, and the seesaw is a quantifier order.** I wrote
     that the seesaw and the three theorems are "genuinely analytic, and no `const fn` will move them". packy
     called it: a proposition is a type and a proof is a term, so anything *statable* is implementable. The
     obstruction was never analysis -- it was that the types which turn analytic statements into types did not
     exist. `limit::Nest`, `bound::Bound` and `interval::Bracket` now do.

     And the seesaw is exactly such a statement:

     ```text
       exists c, for every m:  I(m) = c D(m)      the theorem
       for every m, exists c:  I(m) = c D(m)      true of ANY two sequences
     ```

     **The content is the order of the quantifiers**, and that is checkable in the sharpest useful way: a pair
     proportional at every step *but one*. The weak form holds, the strong form fails, and any argument short
     of checking all the steps -- which is every argument that swaps the quantifiers -- would have called it
     proved. `has_a_single_constant` *produces* the `c`, because a proof of `exists` should produce its
     witness.

     And the constant is the period, so "fixed" is `bound`'s absence: the unknown does not appear in the
     answer. Which is the fourth time this session that one idea turned out to be another one at a different
     level -- the period cancels, `h` cancels, `q` is absent, and the seesaw's `c` does not depend on `m`. One
     law, four names.

     The lesson worth keeping: **"this is analytic" is a statement about the mathematics a proof needs, not
     about whether a type can hold the statement.** The honest version is "I have not built the type that makes
     this statable", which is a to-do and not a verdict.

105. **The tool two blocked nodes needed and neither listed: the second moment.** Asked what nodes we need, the
     frontier was thin but the *gaps* were not. The outline says theorem B is "a second-moment argument", and a
     zero-density estimate for twists is the same technology over a family -- and the table had no node for it,
     because **a second moment does not look like a tool, it looks like a definition.**

     It is a tool, and the reason is one inequality: **the number of members at least `t` is at most the second
     moment over `t^2`.** That is Markov, and it converts an *average* into a *count* -- which is exactly what
     "enough forms" and "almost every twist" are. Nothing statistical is involved: over a finite family it is
     arithmetic, and `a_second_moment_bounds_a_count` checks it by counting.

     And the crate already used the second moment in three places under three names -- `gradient`'s mean square,
     `spectrum`'s Parseval, `unitary`'s unitarity -- which is precisely why nobody noticed the tool was missing.
     `ParsevalIsTheSecondMomentComputedTwoWays` now says `sum of |X(k)|^2 = N sum of |x(j)|^2` once, because a
     reader who meets three of them separately will implement a fourth.

     The graph grew by one node and two edges (26 and 31 both need it), plus one missing edge of the `limits`
     family: **16 zero density needs 24 the explicit formula**, since a density estimate IS the explicit formula
     summed over zeros.

     The general lesson, which now has three instances: **when two blocked nodes need the same thing and neither
     lists it, the table is missing a node.** The rates found 22-24 that way; the second moment found 36.

106. **A count is not an ordering, and that is the whole difficulty in the explicit formula.** Node 24 was
     `None`; the two things it needed were not the same kind of thing.

     The first is arithmetic: over `F_q[t]` the explicit formula is `sum over d dividing n of d * I(d) = q^n`,
     with **no error term at all**, because the dual index set is finite. `explicit` checks it for four fields
     and twelve degrees, and computes `I(d)` two ways -- necklace and polynomial division over `F_2` -- because
     a count that everything rests on needs something to disagree with.

     The second is the one I nearly wrote down wrongly. I first built truncation as "a test function with band
     `m` needs the first `m` zeros", and the const-eval refused it: a real sequence of length 8 has a
     **conjugate-symmetric** spectrum, so a prefix closed under `k -> 8-k` is either one frequency or all eight.
     The example that survives is sharper than the version I intended -- an alternating sequence has a band of
     **two**, live at `{0, 4}`, and keeping "the first two" loses everything while the true prefix is **five**
     long. So the band is a count and the zeros need an ordering, and they are different theorems. The statement
     everybody quotes needs both and only names one.

     Two more small ones from the same hour: `mu(1) = 1` by convention while `1` is everybody's square, so a
     "Mobius vanishes on squares" sweep has to start at two; and a `dft` of length 8 needs `Zeta8`, since
     `Zeta4` reduces `jk mod 4` and silently gives a **different transform** than the one you asked for.

107. **Chebyshev's bias, caught by a build.** Writing the inert-prime count I asserted the obvious thing: among
     the primes, `+= 1` and `-= 1` classes trade the lead, so the error is even-handed. The build refused. For
     `d = -4` the inert primes are `p = 3 mod 4`, and they lead at four fifths of the limits below four hundred
     while the `1 mod 4` side leads at **none of them**. I then widened the window to three thousand in a
     scratch script and it still held, which is when I stopped calling it sampling noise and called it
     Chebyshev's bias.

     So the claim became the true one: the lead has a **preferred side**. And the reason it matters here is the
     sentence it separates: **the residue classes halve exactly over a period** (checked, all twelve
     discriminants) and **the primes inherit the halving only on average**. "The density is one half" and "the
     count is half" are different statements, and the gap between them is exactly what node 22 and node 23 are.

     Two mechanical notes. A prefix count recomputed at every limit blew the const evaluator's step budget
     (`long_running_const_eval`), so the sweep keeps a **running total** instead -- the same numbers, one pass.
     And `inert`, `split`, `ramified` partition the primes by construction, which is a cheaper check than any
     bound: `inert + split + ramified == prime_count`, so nothing can fall between the classes.

108. **Poisson is the engine, so it deserved to be a node.** `18 poisson` sat on the frontier with nothing unmet
     while three other nodes leaned on it by implication. The identity "sum over the lattice = sum over the dual
     lattice" reads like analysis and is **duality**: on `Z/8` the dual lattice is the other seven frequencies,
     and the two faces of it are one line each.

     Periodising a block of four **samples** its spectrum -- every second frequency survives, doubled, and
     everything between is exactly zero. Decimating by two **folds** it -- itself plus its translate by four.
     Neither needs an integral, and both are exact.

     The part worth keeping is the negative check. Each test also asserts that the identity **fails** without
     the factor of two, so the constant is load-bearing rather than a coincidence of zeros. This crate's rule
     is that an assertion must be able to fail; the cheapest way to prove that for an identity is to run it one
     notch wrong and watch it go red.

109. **The polygon is not the curve.** The argument principle as an integer identity -- winding number = root
     count -- is exact and checkable, and it held at steps one and two on a square from the origin to eight. It
     failed at step four, and the failure was mine to learn from, not a bug: at four corners a side the polygon
     is a **chord** between two points of the image, the chord cuts across the curve, and the winding number
     drops to zero while two roots are still inside.

     So `RefinementChangesNothing` is true only **once the polygon is fine enough**, and the test pins the edge
     of that window rather than hiding it. This is `explicit`'s band in another coordinate system: an
     approximation is exact on a window, the window has an edge, and the edge is where the theorem lives.

     **And then the code forgot it.** The insight was right and the type went back to asserting equality over a
     table of four comfortable sets, so by the crate's own standard the check could not fail -- it had been
     narrowed to exactly the region where it is true. The repair is one-sided: `refining_never_loses_a_zero`
     asserts `coarse <= fine` over seven sets, three of which a step of two undercounts, and
     `refinement_changes_nothing` is kept as its **fault** -- agreeing on the four comfortable sets, dying on the
     crowded ones. Adding those sets made the old claim a build error, which is what it should have been all
     along. A fact recorded in prose and not carried by a check drifts; this one drifted for ten insights.

     Two smaller ones. `dft` is only the DFT when `LEN == F::ORDER` -- `Zeta4` reduces `jk mod 4`, so a
     length-eight transform through it is silently a different operator. And a square **walked through the
     origin** has no winding number around it, so a doctest polygon must be built off the ray, not on it.

110. **The frontier emptied, and the claim about it had to change.** Node 7 was the last unstarted tool with
     nothing unmet. `TheFrontierIsWhatHasNothingMissing` asserted `frontier_size() >= 1` "because an empty one
     would mean the table had gone stale" -- which was a guess, and the guess expired.

     The replacement is the sharper sentence the graph is actually making: **every unstarted tool waits on
     another unstarted tool**, so the remaining half of the argument cannot be scheduled from inside the table.
     It has to be forced from outside, by a claim about the mathematics rather than a claim about the graph.

     And the first attempt at the replacement was wrong in an instructive way: I swept every tool that is not
     `Whole` and found one with all prerequisites met, contradicting `frontier_size() == 0`. The distinction is
     that a `Part` tool is **already in hand** -- its prerequisites may all be met and it is still not a start,
     because it has been started. Unstarted is `Have::None`, not "not whole".

111. **A finite window makes "converges" nearly vacuous, so the claim has to be about the RATE.** With twelve
     terms, `N = 12` satisfies every epsilon, so `converges` returned `Some` for sequences that go nowhere. Three
     claims failed before I saw it, and the fix is not a smaller window -- it is to make the claim
     `N <= k + 1` for `1/n`, `N <= 1` for a constant, and `N > k` for the alternating sequence. That last one is
     the sharp form: the alternating sequence's witness grows with the **window**, not with `k`, and that
     distinction is the whole difference between converging and ending.

     The related bug: `settle` walked backwards and let a qualifying early term **resurrect** a bound that a
     later failure had already killed. The bound is one past the **last** failure. Both bugs were mine, both were
     caught by a claim I could have written vacuously, and neither would have been caught by a test that only
     asked "did it return Some".

112. **Three loops still said twenty-four while the table held thirty-six.** `reachable_after` and the two
     functions under it bounded their scans by a literal `24`. The compiler cannot see this: `24` is a valid
     bound into a 36-element array, so nothing went red -- the advice table simply stopped counting half the
     nodes. Naming the length `COUNT` caught the first instance of this months of work ago; **three more were
     hiding behind it**, and fixing them changed the rankings, because nodes 26, 28, 31, 33, 35 and 36 had been
     invisible to the closure the whole time.

     A literal that matches an old array length is the quietest possible bug: correct, compiling, and stale. The
     general rule is to sweep for every literal in the range of an index into a table that has ever grown.

113. **An `is_some()` is a pattern match that throws the answer away.** Asked whether any of them could be
     matches instead, the sweep found the real ones: `has_a_single_constant(...).is_some()` in the **seesaw**
     discarded the constant, which is the entire theorem. `pattern Binding` in a signature is illegal in Rust --
     `fn exists(Some(n): Option<T>)` is `E0005: refutable pattern in function argument`, and `Option` exists to
     force the `None` arm -- but `let Some(x) = ... else { ... }` says the same thing inside a body and **does**
     work in a `const fn`. A **single-variant enum** also works in a signature, because one variant is
     irrefutable: `fn exists(Witnessed::Value(n): Witnessed)` compiles.

     So the rule: match at the boundary, assert the **witness** rather than its existence, and let narrowed
     types make the pattern irrefutable downstream. Three places got the treatment -- the seesaw's per-step
     constants (now shown to agree for two lifts and disagree at the third, which is the sharpest form of the
     quantifier difference), three `converges(...).is_some()` in `converge` (now assert `n = k + 1` exactly), and
     `checked_add(a, -a).is_some()` in `quaternion` (now asserts the sum *is* zero).

114. **`TheSqueezeHolds` did not squeeze.** It checked that the floor, the lower wall and the upper wall each
     converged *separately* -- three facts, none of them the squeeze theorem. The repair derives the witness:
     take the later of the two walls' bounds, show the squeezed sequence is inside the band from there **because
     it is between them**, then check the derivation costs nothing (`own <= derived`). The first version of that
     last assertion was `derived <= own || own < derived`, a **tautology** -- a check that cannot fail, which is
     the exact mistake `qed` was written to catch and which clippy cannot see because it is not `eq_op`.

     Same audit, same hour: `ADroppedTermChangesNothing` asserted `cropped <= full` where cropping three terms
     moves the bound back by **exactly** three, and `TwoLimitsAgree` had three hand-picked wrong limits -- one of
     which the window literally ended on, so it could never have been refused.

115. **The inverted normal.** Asked whether an attribute lets a matcher skip the arms it does not cover, I reached
     for `#[non_exhaustive]` -- and it is the same attribute, pointed the other way. It does not waive coverage;
     it **demands** a wildcard across a crate boundary, and on a single-variant enum it is the one thing that
     stops the pattern being irrefutable. The name is a normal form, not a statement about matchers, and the flag
     is a flag on the *type*, not on the *match*.

     This is the same failure as the tautology I wrote an hour earlier: `derived <= own || own < derived`. In both
     cases a phrase whose **default polarity** felt obvious meant the opposite, and in both cases one compiled
     example settled it in seconds. The compiler is the only party here that cannot invert a normal quietly.

     So the habit is small and mechanical: when a keyword's meaning turns on a negation -- `non_exhaustive`,
     `deny`/`allow`, `unsafe`, `must_use`, `impl Trait` vs `dyn` -- **write the two-line probe before the
     sentence**. Two files, two `rustc` calls, one of which is supposed to fail. The probe costs less than being
     confidently wrong in prose, and it is the same trade this crate makes everywhere else: a claim is cheap
     because checking it is cheaper than finding it.

116. **A slider that cannot go bad is showing you a proof, not a demo.** The animation makes a bound *felt* --
drag past it and "shit goes bonkers" -- but which of two things it is doing changes everything. If the slider
can break it, you are testing a **guess**, and one broken position kills the guess outright. If it cannot, you
are showing a **theorem**, and the animation is decoration: pretty, convincing, and establishing nothing.

`demo` holds both: `count(t) * t^2 <= moment` survives every position of the slider for every family, and
`count(t) * t^3 <= moment` breaks at an exact threshold for a concentrated family and never breaks for a flat
one. So the contrast is in the table, not in the narration. The point that a picture can establish and a proof
cannot is the falsifying half: **a single counterexample kills a claim, and no number of frames ever establishes
one.**

My first attempt at the breaking guess was a halved constant, and it broke for *every* family -- including one
that should have survived -- so there was no contrast at all. The claim failed on that, which is the check doing
its job: a demo whose boundary is everywhere has no edge to show.

117. **Inserting a module next to a gated one steals its gate.** `pub mod demo;` inserted between
`#[cfg(feature = "std")]` and `pub mod derive;` gave `demo` the attribute and left `derive` ungated, so
`core only` broke. This is the *second* time this exact hazard has bitten this crate, which means the habit is not
"be careful" but "**anchor the insertion on the item together with its attribute**" -- never on a bare module name
that happens to follow one.

118. **The sentinel `-1` is the same mistake as `bool`, one altitude down.** Both put an out-of-band answer
     in-band. `-1` is answerable: `sentinel_quotient(-3, 3)` is a perfectly good `-1`, so no caller can tell a
     refusal from a result. The typed version separates `Some(-1)` from `None`, and the one case the sentinel
     cannot survive is the one where the answer *is* the sentinel.

     And one number cannot hold the three sentences. "It exists in another plane" (complex where a real was
     asked), "it is outside our standard model" (out of domain), and "it is not defined here" (forbidden) are
     three different facts, and any projection onto one fixed carrier must drop the payload. `Verdict` is the
     same lesson at a higher altitude: three outcomes, and the third is a refusal to judge rather than a second
     kind of false.

     Then the correction, which was right: **the `-1` should not have existed even as a foil.** This crate's own
     idiom for a thing with no value and real rules is the symbolic one -- `symbol`'s markers with a stated
     status, `period`'s "no value is not no object". So `NoAnswer` now **carries what it has**: `Elsewhere`
     holds the complex value that was in the other plane, `OutOfModel` names which model it left, and only
     `Forbidden` holds nothing -- and each kind declares whether its status is `Forced` or `Chosen`, because
     calling a zero denominator "outside the model" is a decision, not a theorem. Writing the mistake down as a
     number was a second mistake dressed as documentation.

     The general shape, which now has four instances in this crate (`Solutions`, `Verdict`, `NoAnswer`,
     `bound::Unknown`): **when a type can only say two things and the world says three, the extra meaning does
     not vanish -- it moves out of band and every caller has to remember it.** The fix is never a bigger number;
     it is a variant.

119. **`-1` is not an invalid; it is where the exit lands.** The correction that mattered: the sentinel is a
     *coordinate*, not a null. Every axis beyond the reals squares to `-1`, so `-1` is the **shadow** an
     out-of-dimension answer casts back on the line. That is why it reads as "no answer" from inside -- you are
     seeing the projection, not the thing, and the projection forgets which axis it came from.

     So `NoAnswer::Elsewhere` carries an `Axis` and not a number: `i`, `j` and `k` are three distinct directions
     that all square to the same `-1`. The claim `ThreeSentencesNeedThreeCarriers` now checks that the three axes
     are distinct while their squares are identical, which is the whole content of "the sentinel indicates
     out-of-dimension but cannot say which dimension".

     The general lesson, and it took three attempts to get here: **a sentinel is information about the space,
     not an error code about the operation.** `-1` as "invalid" is a lossy reading of a statement that is
     actually exact -- *the answer moved one unit against the axis*. The first version wrote `-1` down as a
     constant; the second carried a complex pair; the third carries the axis, which is the fact.

120. **"Array equality is not const-stable" was too broad, and it cost a reusable function.** The `==` *operator*
     is not const -- `PartialEq` is not yet a const trait, tracking issue rust-lang#143874 -- but **comparing**
     always was: a bounded loop over the entries is ordinary `const fn` work, and it nests, so `[[T; N]; N]` is
     comparable too. My probe confirmed all three cases at once: `M == M` in a const errors, `agree_rows(&M, &M)`
     in a const returns `true`, and `const` items built from it are ordinary constants.

     The cost of the over-broad note was concrete: `linear` and `unitary` both wrote the comparison out inline
     entry by entry, twice, rather than calling one function. `matrix::agree` is that function now, and both
     claims use it.

     The habit: **name the thing that failed, not the idea it was part of.** "Array equality" failed as an
     *operator*; the *comparison* never did. A wall recorded one word too wide sends the next session around it.

121. **`const N` beats a declared capacity, and the sentence changes with it.** `Matrix<const N> = [[i64; N]; N]`
     makes the size part of the type, so `identity::<5>()` is a value the compiler builds and nothing needs a
     ceiling. Then the claim can say something honest and stronger: the law is **generic in `N`** -- one proof
     term, monomorphised -- and what is finite is only **where it is instantiated**, which `CHECKED_SIZES`
     declares. "Generic, checked at one through five" has no ceiling in it to drift; "checked at four sizes" had.

122. **Claims inherit visibility; graphs do not.** Measured rather than asserted: 93 modules, 51 with claims,
     156 claim impls, 36 toolbox nodes. The claim registry is **derived** -- it began as `carry style` scanning the
     source for `witness()`, and is now `#[maph]` submitting each claim to the link-time registry. The toolbox is a hand-written
     table of *techniques* and the type graph is a four-node demonstration, so a new module shows up in neither
     unless a row is written.

     That asymmetry is mostly correct: `sphere`, `quaternion`, `octonion`, `planes` and `tower` are
     **representations**, and the table lists **moves**. But counting found one real hole: `linear algebra` was
     not a tool at all, despite `linear` (5 claims), `matrix` (3) and `unitary` (5) -- so `gram determinant` was
     waiting on a foundation it never named. Node 37 with an edge from 28.

     The general form, and it is the third instance: **a table of techniques under-reports its foundations,
     because a foundation does not look like a move.** `limits` had no outgoing edge; `linear algebra` had no row.

123. **`decide` over a window is a beano trick.** The first Lean-coverage route I wrote up said: every claim is a
     finite check, so render the same finite check and let `decide` close it. It compiles. It is also worthless --
     re-running sixty-four enumerations in a second kernel proves nothing a reader cares about, and it is this
     crate's own "a rut looks like a footstep" failure wearing a kernel's clothes.

     The test is not *"is the witness finite"* but **"is the claim itself finite"**. `D_VALUES` is twelve
     discriminants and the claim is about those twelve; enumerating them **is** the statement, and `decide` is
     authentic. `∀ v : Nat, v ≠ 0 → v % v = 0` is about every natural, and the window is a weaker **shadow** of it.
     Proving the shadow is not coverage.

     So the value of a second kernel is exactly the part the first one could not reach: the infinite domain. Three
     lines of `Nat.mod_self` say something; sixty-four cases say nothing. Which is the same lesson as the
     Bresenham-versus-brute-scan note, arriving from a new direction: **a proof that reproduces the search has
     reproduced the mistake, not the result.**

124. **Refs read off the fields, and the graph finally exists.** The type graph sat at four demo types against 93
     modules, and the reason was mechanical: `derive(Node)` builds a JSON Schema and reads `$ref`s back out, so
     registering a type meant paying for the schema feature. `#[derive(Refs)]` reads the **Rust field types** instead
     -- through `Vec<T>`, arrays, slices, references, tuples and generic arguments, skipping params and containers --
     and submits a `TypeSpec`. No dependency, works in a core build, and an edge cannot be claimed that a field does
     not have.

     36 types, 4 composed, 32 atoms. And the atom count is the answer to the question that started it: *where do
     `Real` and `Period` live?* At the bottom, as types whose fields are primitives -- not as rows in a toolbox
     table, and not as constants with values.

125. **The fuzz-o-matic for edges: arithmetic is total, the table is declared, so the difference is the finding.**
     `Dim` multiplies exponents and always answers; `Multiply<A, B>` is a set of `impl`s somebody wrote. So the pairs
     that *ought* to compose into a named unit can be enumerated with no type-level machinery at all, and the table
     can be asked which of them it has. What is in the first set and not the second is an edge nobody wrote down.

     First run: **46 silent holes.** Most were the identity and the radian -- both are the same exponent vector, so
     every product through them looked like `U * 1 = U` -- which is why the detector reports *collisions* separately
     rather than burying the real findings in noise. That split is the useful part: `Radian == Dimensionless` is the
     units bug arriving as arithmetic instead of prose.

     Second run, 6 holes, and **six real edges came out**, three of which are theorems:

     ```
     Newtons * Seconds    = Momentum     impulse equals change in momentum
     Newtons * Velocity   = Watts        mechanical power, F v
     Momentum * PerSecond = Newtons      Newton's second law as a rate, dp/dt
     PerSecond * Acceleration = Jerk     the inverse of the differentiate edge
     Acceleration * Momentum  = Watts    a p = P, power by another route
     ```

     None of those were deduced; they were **found by asking the table what it was missing**. Then the claim flipped:
     `TheProductTableHasNoSilentHoles` says every pair is declared, refused, or not a named unit, and there is no
     fourth state. Silence was the failure mode all along -- `limits` had no outgoing edge, `linear algebra` had no
     row, and this table had 46 pairs nobody had thought about.

126. **A status page is a generated artifact, not a paragraph.** I had been writing the session's progress as hand-made
     HTML, which is the same mistake as hand-writing the toolbox table: it can say whatever I believe. `carry report`
     renders `docs/report.html` **from the registries** -- claim count, mirror count, the unit table with its hole
     column, the collisions, the type graph with its atoms, the Lean theorems, the fuzz population, the toolbox -- and
     `carry report --check` is the eighth gate, so a stale page fails the build exactly like a stale codegen.

     The consequence worth keeping: **the page cannot claim progress the crate has not made.** A number on it either
     came out of a registry or it is not there. That is the same asymmetry as `PresenceIsFreeAndAbsenceCostsATest`,
     one level up: a generated figure is a `submit!`, and a figure I typed is a sentence I can be wrong about.

     It also removes a real cost. Writing the page by hand took as long as a small module and produced one use; the
     verb takes one command and produces a use per change.

127. **A failing claim is evidence about the machinery before it is evidence about the claim.** When the tool table moved
     from line order to sorted names, `load_for` — a single backwards pass justified by the comment *"nothing needs a
     tool numbered after it"* — silently stopped propagating. `the h cancels` sorts before `theorems A and B`, so the
     pass had already walked past the recipient and the drop landed where nothing carried it further. **Seven of
     thirty-seven tubes carried, where twenty should.**

     And I made it worse in the honest-sounding direction: the claim said "the L-function carries a whole unit", I
     measured half, and I **rewrote the claim to say half** — "asserting a whole unit was asserting something the graph
     never said." It was the graph that was wrong. The whole unit is real: Landau splits its ask in half, and the other
     half reaches the L-function through the uniform conductor, so both halves land on the same tube.

     The lesson is narrow and worth keeping: **when a claim that used to pass starts failing after a refactor, suspect
     the refactor.** A claim is a check on the code; a check that disagrees after a change is usually right. "Fix the
     test to match the behaviour" is how a suite stops being a check at all.

128. **The machinery must be able to show its working.** Diagnosing that took four throwaway probe programs —
     `examples/p.rs`, `q.rs`, `r.rs` — each printing numbers I then read by eye. That is the same vice as hand-writing
     the status page: the machinery knew the numbers and the person did the arithmetic. `carry flow <goal>` prints
     every tube by name with its load, and finding the bug was then one command. A `const fn` panic can only take a
     `&'static str`, which is exactly why the diagnostic belongs in a verb rather than in the assertion.

129. **I counted users in `src/` and then deleted a macro that had one in `examples/`.** `#[fuzzable]` had zero uses in
     the library and exactly one use in `examples/bertrand_bounded/tests/attribute.rs`, so the sweep that retired it
     broke the workspace suite. The count was not wrong about `src/`; it was wrong about where users live. **A usage
     count is only as good as the directory you took it from**, and "zero in `src/`" is not "zero".

130. **A `#[cfg(feature = "…")]` in macro output is evaluated in the *user's* crate.** `#[fuzzable]` emitted its
     `Mirror` and `Mutation` impls behind `#[cfg(feature = "fuzz")]`, which works inside `maph` exactly once and
     is false everywhere else — the example crate has no `fuzz` feature, so it got the struct and none of the traits
     that make it useful. The mirror of a mistake about macro hygiene: **a macro writes code into someone else's
     crate, so every path and every cfg it writes is about that crate, not this one.** Same reason the claim impls had
     to say `::maph::claims::…` rather than `crate::claims::…`.

131. **A function is not a proposition.** Migrating the example forced the right boundary into view. `#[maph]` on a
     `struct` emits the four impls a claim needs plus a `ClaimSpec`, because a claim is a type. `#[maph]` on a `fn`
     now emits the holder, `VARIANTS`, `Mirror`, `Mutation` and a `FuzzSpec` — and **deliberately no `Claim` impls and
     no `ClaimSpec`**, because a callable twin is the shape a claim is *fuzzed through*, not the claim. Before this,
     a `fn` claimed to be a claim and the count included it; now `carry claims` counts propositions and the fuzzer
     counts mirrors, and the report says "mirrors under the fuzzer" instead of "claims with a mirror".

132. **The sweep counted a spelling, not the thing.** `#[maph]` sat on 218 claims and `carry claims` printed 218, which
     looked like the whole crate. It was not: **63 more claims were hand-written**, and every one of them was
     generic, because the migration matched `impl Claim for Name {}` **on one line** while a generic claim says
     `impl<const N: usize, ...> crate::claims::Claim for` and then the name on the next line. 218 of 281.

     Same shape as insight 129, different axis: there the count was scoped to a directory, here it was scoped to a
     syntax. **A count is only as complete as the pattern that produced it**, and a human reading a complete-looking
     number does not ask what it was counted with. The way out is the same both times -- ask the linker, not the
     text -- and the tell is a number that is round where the code is not.

133. **A field everybody leaves empty is a derivation nobody wrote.** `ClaimSpec.says` was `Option<&str>`, filled by
     `says = "..."`, and `carry claims` reported **0 with a sentence** for as long as the field existed. The
     sentences were already written: the first paragraph of every claim's doc comment. The attribute now takes the
     first sentence of the doc comment (skipping headings and fences, dropping `**` and backticks) and `says = "..."`
     is only an override. 281 of 281 say what they are.

     The rule generalizes past this crate: an optional field with zero users is not a low-priority field, it is a
     **missing derivation**. Somebody wrote that information somewhere -- and the somewhere was directly above it.

134. **A list of what the program can do was hand-typed in three places, and two of them were wrong.** `main.rs`'s
     dispatch, the `unknown command` hint, and `docs/running.md` each kept their own verb list. The hint was missing
     `codegen-check`; the doc was missing eight verbs and still offered four that had been renamed. There is one
     `VERBS` table now: the hint renders from it, the status page renders it, and the doc points at the page. **A
     list of verbs is a fact about the program, so it belongs next to the dispatch.**

135. **`assert!(MARKERS.len() >= 15)` could not fail.** The array is `[(&str, Dim); 15]`: the compiler had already made
     that assertion, so the line was the `(12 = 12)` theorem wearing a const's clothes -- in a witness whose entire
     purpose is to be able to refuse. Removed. The two loops under it check something the type cannot: that every
     declared row names a marker that exists and multiplies to the output it claims.

136. **A reverse lookup needs the macro, and only for the address.** The type graph records one edge -- `Refs` writes
     "this type's fields mention `Complex`" -- so "who is made of this" is a scan over the same table, not a second
     registry. What a scan could **not** answer was *which field*, because the derive deduplicated its findings to a
     set of type names and threw the path away. The name and the type are in view at exactly one place, the derive,
     so `complex.im` was unreachable until the edge carried `("im", "Complex")`. `carry nodes i64` now answers
     `Complex.im, Complex.re, Knot.x, …`.

     The general shape: **a relation emitted without its address is only half a relation.** Whoever asks "who holds
     this" usually needs to be told where, and the place that could have said so is the place that saw both ends.

137. **The seal was the interface, and it only worked from the inside.** `#[maph]` emits
     `impl ::maph::claims::sealed::Sealed for X`, and `sealed` was `pub(crate)`. A proc macro's output is
     resolved **as if written at the caller's site**, so privacy applies to it: the first downstream crate to write
     `#[maph]` got `module 'sealed' is private` and nothing else. The whole advertised interface failed on line one,
     and no test in this repository could see it, because every test lives inside the crate where the private path
     resolves fine.

     The lesson is about where a test can look, not about the seal: **a public macro needs a probe crate**, since
     `cargo test` inside the defining crate can never exercise the caller's view of the expansion.

138. **A `#[cfg(feature = ...)]` in macro output is a question about the caller's manifest.** Moving the gate into
     `macro_rules!` helpers (`__claim_spec`, `__type_spec`, …) fixes it because a `macro_rules!` body is resolved at
     **definition** time, so the `cfg` is asked about `maph`'s own features. Two definitions per helper -- one
     that submits, one that accepts the same arguments and expands to nothing -- and the caller's `#[maph]` never
     mentions a feature at all.

     The same fix removed `unexpected cfg condition value: registry` from every downstream build, which was a warning
     on the student's first keystroke. **A warning is the tool apologising for existing.**

139. **Registration is a default, not an opt-in.** `#[maph]` was the interface and `registry` was a feature, so the
     simplest possible use -- throw the attribute on a type, ask the tool what it has -- silently produced nothing.
     `registry` is in `default` now, and `--no-default-features` is still the dependency-free core the `core only`
     gate builds. An opt-in whose absence looks like a bug is a trap, and the trap was invisible from inside the
     crate for the same reason as 137.

140. **`#[maph]` does not launder a leftover.** Measured in a probe crate, because I had asserted the opposite twice:
     a private tagged type that nothing constructs still gets `dead_code` -- the submission uses `stringify!` and a
     const, never the type, so the lint is right that nothing uses it. What actually silences the lint is `pub` in a
     library, which makes the compiler blind on purpose.

     So the two failure modes need different guards and I had been running them together:

     - **Leftover** -- a function or type nobody uses. The compiler catches it, and only `pub` takes that away.
     - **Absence** -- a claim nobody wrote. Nothing to lint, so no lint can catch it; only a count can.

     `pub` is therefore the one move that trades a real check for nothing. Spend it deliberately.

141. **A box that cannot fail is decoration.** The status page had figures -- nine numbers, all true, none of them
     measured against anything. A quick hit is a derived number next to a **stated target**, which is the only
     arrangement where a dashboard can go red: `theorems nobody has named: target 0, now 2, gap`. Four of the seven
     rows are checks; the rest exist to be seen. The target is written by hand, which is fine -- a target is a
     promise, and a promise is exactly the thing a human should have to write down.

142. **A taxonomy is a judgement; its completeness is not.** `MODULE_SUBJECTS` files seventy-four modules into eight
     subjects, and every one of those assignments is arguable -- `moment` is analysis here and could be number
     theory. What is not arguable is whether a module is missing: `every_module_has_a_subject` names it, so a new
     module cannot quietly become a ninth bucket called "unassigned". The table is hand-typed on purpose; the gate is
     what makes hand-typing safe.

143. **The subject is a marker type, and the marker wins.** `#[maph(subject = Analysis)]` emits
     `impl Metadata for X { type Domain = Analysis; }` and stores `<Analysis as Subject>::NAME`. A type rather than a
     string means a misspelt subject is a compile error, and `Metadata<Domain = Physics>` is a bound somebody can
     write. The module table is the default because asking 281 claims to restate their neighbours would be 281 lines
     of one judgement; the mark is for the claim that disagrees, and one does -- a derivative fact living in
     `answer` now says `Analysis` and the report moves it there.

144. **`DECLARED` was both the claim and the evidence.** The unit table was fifty-four hand-typed rows, and `holes()` --
     the detector written to find missing edges -- read that same table to decide what was missing. So the table could
     not be wrong, only incomplete, and it was: the census the impls now provide counts **64** products, and one of
     them, `Watts * PerSecond = Joules`, disagreed with the exponent arithmetic outright (a watt per second is
     `M L^2 T^-4`; a joule is `M L^2 T^-2`). Nothing had ever compared the table with the impls in this direction.

     The fix is to notice that **a proc macro sees each impl as it is written**. `#[maph]` on
     `impl Multiply<Rhs> for Left { type Output = Out; }` now files the edge, so the registry is a compile-time census
     of what the crate actually multiplies, and `holes()` compares the arithmetic against *that*. The table is gone.

145. **A local alias breaks a census, because `stringify!` records spelling.** Two products were reported as holes
     because the impls spelled the unit `Length` (`use crate::units::Metres as Length`), and the registry compared
     names. The alias was harmless to the type system and fatal to the table. The macro now records the **last path
     segment**, which fixes `crate::units::X` too, and the crate stopped aliasing a unit. A name that is compared
     anywhere has to be the one name.

146. **The audit I wrote to catch this was itself a beano, and I reported it as done.** A `const _: () =
     { probe::<A, B, Out>(); }` block of fifty-four lines looked like the compiler checking the table; the block was
     cut out by a later edit, my two follow-up probes silently matched nothing, and `cargo check` passing told me the
     impls existed when they did not. **A check whose absence is invisible is worse than no check**, and "it compiled"
     was me reading a no-op as a passing test.

147. **Two const tables in the unit layer were transcriptions, and both are gone.** `MARKERS` was fifteen rows of
     `(name, Dim)` next to fifteen `impl Unit for X` blocks that already said the same thing; `REFUSED` was six rows
     next to the impls that refused. `#[maph]` now files a `MarkerSpec` from each `impl Unit` (with
     `<X as Unit>::DIM`, so the dimension cannot be typed twice) and a `refused: true` flag on the impl that refuses.
     `marker()`, `markers()` and `refusals()` read the census.

     The rule that decides which tables may stay: **a table may hold a judgement, never a restatement.** `REFUSED`
     looked like the first and was the second -- the impl already said the product existed, and the const said the
     crate would not name it, and nothing kept them together. A refusal written on its own impl cannot drift from it.

148. **A const claim cannot have a registry as its subject.** `TheProductTableHasNoSilentHoles` was a `const fn` that
     consulted `MARKERS`, `DECLARED` and `REFUSED` to say every pair was declared, refused, or not a named unit. Once
     the data moved behind `inventory`, the claim could not read it -- and the honest move was to delete the claim, not
     to weaken it or to keep a table alive for its sake. The invariant still runs, in `units_frontier`, against the
     impls. **A claim may only assert what its own context can see**; a `const fn` over a link-time census was a
     category error that only worked while the data was hand-typed.

149. **The last table described where the code was, not what it said.** `MODULE_SUBJECTS` mapped seventy-four modules to
     eight subjects, and every claim had to be looked up in it to learn what it was about. Two hundred and seventy-nine
     claims now carry `#[maph(subject = crate::subject::Analysis)]`, and the lookup is gone: the fact lives on the
     thing it is a fact about, and a new claim cannot land in a bucket nobody chose because it must name one.

     What stayed typed, and why: `VERBS`, because a list of the program's own dispatch arms has nothing to be discovered
     from. Everything else that used to be a table is now a census -- claims, tools, types, mirrors, products, markers,
     refusals, subjects. **The test for a table is whether the code already says the same thing somewhere else.**

150. **A citation is a type, not a sentence.** The crate named its sources in prose -- `Rule::status` carries "Madhava
     of Sangamagrama (c. 1400); Leibniz (1674)" -- and prose is not queryable: nothing could ask which claims rest on a
     nineteenth-century source, or which rest on none. `cite(authors = "...", year = "...", title = "...",
     venue = "...")` on `#[maph]` files a `Citation` with four fields and two renderings (APA and MLA), so
     `carry cites` answers both questions and the report grows a table.

     `venue` is the one field allowed to be empty. A result attributed to a person with no publication behind it is
     still a source, and demanding a journal would invite a fancier lie than the gap it closes.

151. **Walk the graph until the missing data is what you chose to leave out.** The first pass over the metadata found
     four things absent that cost nothing to add: a type's own sentence (the same doc-comment lift a field gets), a
     tool's citation (a technique rests on a source as much as a claim does), and the two calls that make both
     queryable -- `carry nodes <name>` prints what a type is, `carry cites` prints who says so for claims and tools
     alike.

     What stayed empty is the interesting list: 274 of 280 claims have no citation because their evidence is this
     crate's arithmetic, and most have no Lean statement because a second kernel has not been asked. **Empty is only
     a finding once something could have been filled.**

152. **A `// --- name ---` banner is a module that has not been moved yet.** `main.rs` was 2,617 lines with five such
     banners in it -- verbs, pieces, reporting, codegen, the report -- so the seams were already drawn and the split
     was a cut, not a design. It is 52 lines now: `mod carry;` and the dispatch. The sections kept their names.

153. **The command line was typed three times and `clap` makes it once.** A `match args.first()`, a `VERBS` table, and a
     `try:` string inside the error message. A `clap` tree is all three: the variants are the verbs, their doc comments
     are `--help` *and* the table the status page renders, and an unknown verb gets a suggestion. The gate that runs
     `cargo run ... -- report --check` did not change, because `cli` is a default feature.

154. **The conveniences live behind a feature, because a claim must not pay for a CLI.** `clap`, `anyhow`, `tracing`
     and its subscriber are all `cli = [...]`, off the library's path: `--no-default-features` still builds with zero
     dependencies, which is what the `core only` gate proves. The binary requires `cli`; nothing else may.

155. **Clippy's 69 warnings were 8 real and 61 the crate's idiom.** The real ones were a stale doc comment, a
     `sort_by` that wanted `sort_by_key`, a `format!` inside `println!`, and a `const` evaluated only for its panic.
     The rest were `assertions_on_constants` -- an assertion over a constant *is* the check, and clippy's suggestion
     (move it into `const { }`) would have been an improvement, but the file-level allow with a reason says what the
     test is doing. Zero warnings now.

156. **A regex over code is a regex over comments, strings and macros too.** Converting forty `Result<_, String>`
     signatures to `anyhow` looked mechanical: replace the signature, `Err(format!(..))` becomes `bail!(..)`,
     `map_err(|e| format!(..))` becomes `with_context`. It mangled `println!("    {}", says.unwrap_or("(no sentence)")`
     on the way, because the pattern that closed a `bail!` also closed a `println!` one paren short. Twelve errors in,
     the tree was worse than when the pass started and the fix was a revert.

     The rule the compiler was already enforcing: **a script that edits expressions has to be driven by the compiler,
     one error at a time** -- which is the same conclusion as the probe audit in 146, from the other side. `anyhow`
     stays where it earns its keep (the one boundary where a process chooses an exit code); the verbs keep returning
     sentences.

157. **A cdylib copied by hand is not a wheel.** `target/debug/libmaph_py.dylib` records an install name pointing
     back into `target/`, so copying it to `maph.so` made the interpreter load a *second* copy of the Rust
     statics -- and macOS killed Blender with `Killed: 9` and **no output at all**, which read like a crash in our code.
     `otool -L` says it in one line. maturin's wheel links `@rpath/...` and the system libraries, and imports cleanly.
     **The distribution artifact is the thing to test, not the build artifact.**

158. **The Rust lib name and the Python module name are different names.** The crate is `maph_py` (or `use
     maph::...` resolves to itself), and the `#[pymodule]` keeps `maph` (or a Blender user types
     `import maph_py`). maturin needs `module-name` in `pyproject.toml` to agree with the `#[pymodule]`, and says
     so -- "Couldn't find the symbol `PyInit_maph_py`" is that mismatch, not a build failure.

159. **The extension manifest is validated by a command, so validate it.** `blender --command extension validate <dir>`
     caught two rules a TOML parser does not: `tagline` must be ≤ 64 characters **and must not end with punctuation**.
     Then `--command extension build` caught a third: `wheels = ["./wheels/…"]` is relative to the **extension**
     directory, so a wheel kept beside it is not found. Three errors, each one line, each cheaper than a user with a
     zip that will not install.

160. **A symbol is a shape, not a value.** `Pi` was a marker struct, a `RULES` table of `(says, status)` pairs, and a
     `RulesAreSymbolic<COUNT>` claim whose const generic had to equal the table length -- three pieces, with the count
     typed twice. `#[symbol(name = …, rule(…), rule(…), subject = …)]` emits all three, so adding a rule changes a type
     parameter and the claim breaks by construction. `SU3` is the second symbol and the first one defined only because
     a doc table needed somewhere honest to live.

161. **A quaternion can be exact; a unitary group cannot.** `Quaternion` is four rational `Component`s with the sign
     carried as `Flip::{Plain, Line, Plane, Both}` -- the Klein four-group, which *is* the sign structure of
     `1, i, j, k` -- so its product is `const` and checkable. A general element of `SU(3)` has complex entries that no
     const arithmetic here can hold, so what is checkable is the **integer arithmetic of its structure**: `n² - 1 = 8`
     parameters, rank `n - 1 = 2`, Weyl order `n! = 6`, and `3 ⊗ 3* = 1 ⊕ 8` because `9 = 1 + 8`. A group enters this
     crate as consequences, not as a matrix.

162. **`sin` is a relation, not a function.** A `sin` that returns a float is a number pretending to be a meaning: the
     value at one radian is a decimal with an error term, and the crate's rule is that a decimal in a rule means the
     constant was swapped for a number. So `Sin` and `Cos` are **symbols** with rules -- half a turn reflects, a
     quarter swaps, the pair is on the circle -- and the only values ever computed are at turns where the answer is
     whole. At the four quarters the pair is `(1,0) (0,1) (-1,0) (0,-1)`: integers, and Pythagoras holds exactly on
     each. Everything else composes from the rules without a decimal appearing.

163. **The "magic transform" is made of turns.** The `(k,n)` entry of a discrete Fourier transform is the point at
     the turn `kn/N`, and at a rational turn that point is a **root of unity** -- exact algebra the crate already
     carries as `RootOfUnity<N,K>`. So the transform never needs `cos` at all: it needs the count `N^2` entries, `N`
     of them the identity, and the rows pairing off as conjugates. That is the whole checkable content, and it is
     integer arithmetic.

164. **"Cannot be a const type" meant "cannot be an `i64`".** I said a general `SU(3)` element was out of reach three
     times, and the third time I had already built the answer: `#[symbol]`, whose entire purpose is to carry a value
     the arithmetic cannot hold. The crate's answer to an irrational is a **symbol**, and its answer to a symbol is a
     **rule**; `sin` and `cos` became symbols one module later, which is exactly the machinery a general element
     needs. The tell was the sentence "no const arithmetic here can hold it" written next to a file that exists to
     hold what arithmetic cannot.

     What is representable, stated properly:

     - a **monomial** element (permutation times roots of unity) is a `Matrix<3>` plus three exponents, and
       `det = det P * w^(sum e)` splits into two integer statements -- `matrix::determinant` does the first.
     - a **general** element needs one thing the crate lacks: an expression algebra *over* symbols. `Formula` is for
       statements, not values, so `cos t` cannot be added to `i sin t` today. That is a missing type, not a
       missing proof.

165. **A split into two integer statements is stronger than a claim about complex numbers.** `det(clock) = 1` reads as
     one fact about `SU(3)`; written as `det P = 1` and `sum(e) = 0 mod 3` it is two facts the crate can compute --
     and the permutation determinant comes from the same Leibniz formula that proves `det(AB) = det A det B` at
     every size. The complex number never had to appear.

166. **A generated file cannot be edited by hand, and will not tell you when it isn't.** I added
     `crates/maph-py` to `exclude` in the root `Cargo.toml`, which carries `# @generated by carry`. The next
     `carry all` rewrote the file from `write_workspace` and dropped the exclusion -- **with no diff to notice**,
     because the file then matched what was committed. The fix is in the generator: it now emits
     `exclude = ["fuzz", "crates/maph-py"]` with the reason.

     The general rule this repository keeps re-learning: **the source of a generated artifact is the generator.** An
     edit to the artifact is a note to yourself that nobody reads, and the tell is a build that behaves differently
     after a command you did not think was involved.

167. **A theorem about every pair is checked on every pair you can enumerate, and the sentence says which.** Sylvester's
     two-coin formulas -- `g(a,b) = ab - a - b` and `n(a,b) = (a-1)(b-1)/2` -- are universal, and this crate checks
     them for the **34** coprime pairs up to twelve by two independent methods: a closed formula on one side, an
     enumeration of what is actually payable on the other. 34 is not a proof and the module says so; what it buys is
     that the formulas are wrong nowhere a machine looked, and that a wrong search bound shows up as a failure rather
     than as a wrong number.

     The edge cases are worth their own claim because they are where a formula would silently lie: a coin of one has
     no gap, and a pair with a common factor has no largest gap either -- `2` and `4` pay only even amounts, so `1001`
     is unpayable however high you climb. `ab - a - b` is a positive number for such a pair and means nothing.

168. **A function's shape is its signature, so the macro should not be told what `syn` already holds.** `#[maph]` reads
     the name, the arity, each argument's name and type, and the return type out of the `ItemFn` it is attached to, and
     generates the typeified node (`zeta` the `fn`, `Zeta` the type) from them. The attribute holds only what a parse
     tree cannot: the two renderings and the rules. Every extra string in an attribute is a second transcription of the
     source, and the second transcription is the one that goes stale.

     The contract is three refusals, and each names a shape that claims more than it holds: a non-`const` fn cannot be
     asked anything at compile time; an fn with no generic parameter is a constant wearing a signature; and a return
     type that mentions no parameter leaves the arguments as decoration. All three are `compile_fail` doctests, so the
     boundary is a claim rather than an accident.

169. **`todo!()` is the honest body for a function whose definition is its rules.** `zeta` has no finite expression;
     returning anything would be asserting an evaluation that does not exist, and `todo!()` is the one body that cannot
     be mistaken for one. The definition lives in the generated `Zeta::RULES` -- textbook equations, each naming the
     claim in this crate that checks the arithmetic underneath it, or empty when the rule is still prose. `carry rules`
     counts both kinds, and `carry function zeta [--tex|--typst]` prints the node *as the function*: the equation, not
     the letter.

     The one thing that can fail about a function node is where its rules point. `TheRulesNameClaims` walks the table
     and refuses a name that is not registered -- which it did, first run, on a plausible-looking `Reflected` that was a
     type rather than a claim. A rule that names a claim nobody has is worse than a rule with no claim, because it
     *looks* checked.

170. **Write the ideal body first; the compiler's missing-symbol list is the dependency graph.** `sine` was written as
     `exponential(turn).imaginary()` before `exponential` existed, and the build named exactly two things: the function
     and the return contract. That is the same loop as the type-level probes, one level down -- at the value level the
     error list is a *shopping list of functions*, and each one is built only when a body asks for it.

     The contract this exposed: a function must return **its own node applied** (`sine` returns `SineAt<N, D>`), which is
     now an error message rather than a convention. `#[maph]` generates both halves -- the node `Sine` that holds the
     rules, and the application `SineAt` that the function returns -- and refuses any other return type. A node that
     holds no data and a value that cannot be computed are the same object seen twice.

171. **Sine and cosine are one exponential read down two axes, and saying so is shorter than saying anything else.**
     `sin(t) = Im(e^(it))` and `cos(t) = Re(e^(it))` are the definitions; the bodies are the calls, the printed
     equations are the projections, and the rules that survive (`sin^2 + cos^2 = 1`, the half-turn sign, the quarter-turn
     swap, the zeros at whole turns) are each checked by a claim the crate already had. Nothing about a series, a degree
     or a decimal appears anywhere in the module.

     What is exact is exactly what the exponential makes exact: four quarter turns, where `exact()` reads the pair off
     the table after reducing the turn by whole turns. `4n == kd` decides it, not a division -- `1/6` is not a quarter
     turn and rounding would say it was.

172. **Deleting an old model is how you find out what depended on it.** The exponential existed twice -- a hand-written
     `symbol::Exponential` with four prose rules, and `exp::exponential` with a shape. Merging the rules into the
     function and deleting the type broke three call sites immediately (`carry rules`' table list, `UnitModulus::rule`,
     and two imports in `tests/character.rs`), which is the useful kind of breakage: the compiler enumerated every
     place the old model was still being consulted. Kept in the tree, both would have drifted apart quietly.

     `UnitModulus::rule()` used to return `Exponential::RULES[3]`. It now searches the table for the rule that says
     "size exactly one" -- an index is a fact about a table's order, and the table's order changed the moment the two
     models met.

173. **A test that has never failed is a sentence, not a check.** `tests/functions.rs` walks every declared function and
     refuses a rule or an edge that names no registered claim. To find out whether it could fail, a `needs` name was
     misspelled on purpose:

     ```text
     `exponential` rests on `ExpTurnTypo`, which is not a registered claim
     ```

     Then the sabotage was reverted -- and the test kept failing, because `mv` restored the backup's *original mtime*
     and cargo decided the artifact was newer than the source. `touch` fixed it. Both lessons are the same lesson: a
     green run only means something once you know what red looks like, and the build cache has its own opinions about
     when to check.

174. **The rules can outlive the type that held them, and the gate is what notices.** `Gamma` was never a `#[symbol]` --
     it was a hand-written struct whose doc comment was a copy-paste of `Pi`'s, complete with `IS_A_REAL_NUMBER` and
     `IS_HALF_A_PERIOD` describing a circle. So `carry rules` never counted it, and its three rules were invisible. It is
     a `#[maph]` now, and the prose that described `pi` is gone with it.

     Moving it exposed one more: `GammaAtHalf` named rule three of the table but had no `#[maph]`, so it was not a claim
     -- `carry rules` refused the table outright with *"names claim `GammaAtHalf`, which is not registered"*. The fix was
     not to drop the name but to make the type a claim, with the only witness a citation can have: the rule exists, it
     names a source, and the source is not a decimal.

175. **A name is a key; the markup is the mathematics.** `logarithm` is registered as `logarithm` and prints as `\log`.
     An earlier test asserted `NAME == "log"` because the symbol had been named by hand; the function's name comes from
     the `fn`, so the assertion moved to the two facts that are actually true -- the registry key is the identifier, and
     the LaTeX is `\log`. Nothing about the mathematics changed, and nothing had to be kept in sync by hand.

176. **Two arguments is where a shape stops being a synonym for a name.** `l_series(s, chi)` is the first node whose
     identity depends on *what* is being summed as well as where: `LSeriesAt<RN, RD, IN, ID>` carries the point, and the
     character is in the signature. The macro needed no change -- `args` is a slice and the return check only looks at the
     head -- which is the test of whether a model is real: the second case cost nothing because the first case was
     general.

177. **An assertion comparing a value to itself is not an assertion.** The first version of the arity check in
     `tests/functions.rs` read `assert_eq!(spec.args.len(), spec.args.len())` -- it type-checks, it passes, it proves
     nothing, and I wrote it to make a red test green. Replaced with the contract it was supposed to be testing: the
     return type's head must equal `Pascal(name) + "At"`, derived in the test rather than read back from the macro.
     The tell is the shape of the expression: a comparison between two reads of one field is a typo, not a check.

178. **A constant is a function with no arguments, and that is what killed the last two symbols.** `pi` and `su(3)` take
     nothing, so `#[symbol]` was the only way to record them -- until the function attribute stopped refusing the
     zero-parameter case. `pi()` returns `PiAt`, `su3()` returns `Su3At`, and both register in the same table as `zeta`.
     The refusal that remains is the one that was always the point: *a function that takes an argument must be generic
     in it*, or the shape is one point and the node is a value wearing a signature.

     The `#[symbol]` attribute is deleted, along with `SymbolArgs` and the `<Name>IsStillSymbolic<COUNT>` claim it
     emitted. `carry rules` now walks one population instead of two lists, and the hand-written table array is empty --
     which is the shape a registry should have when everything registers itself.

179. **The paper's experiment found that the compiler's limit is a clock.** Raising `sylvester::CHECKED_TO` and
     rebuilding gives 1.6 s at 12, 1.5 s at 24, 4.6 s at 48, and at 96:

     ```text
     error: constant evaluation is taking a long time
       --> crates/maph/src/sylvester.rs:34:5
     ```

     Not a recursion limit. Not a step count. The evaluator gives up on **wall time** and reports no number, so a
     build that refuses to check something larger cannot tell you how much work it had done. That is the whole
     argument for `COST <= BUDGET`: an assertion with two integers turns an invisible timeout into a sentence. Until
     one exists, `CHECKED_TO = 12` means "where cargo got slow" and cannot be distinguished from "where the formula
     stops being checkable".

180. **Compile is not verify, for prose either.** The paper's page 11 said *"this report does not read that split
     yet"* -- true when written, false an hour later once `report.html` grew the two cards. The build had nothing to
     say: a stale sentence type-checks. Rendering the page and reading it is what found it, and it is the same failure
     as a reply that drops the bars from a chart while claiming to show them.

     The fix is the paper's own rule applied to itself: the sentence now interpolates `facts.stats.claims_checked`
     and `vocabulary_not_checks`, so it can only be wrong in the same way the registry is.

181. **A claim is not a noun.** `TheEighthRootHasOrderEight`, then `TheRootsOfUnityCloseAt<F>`, then
     `TheEighthTurnHasAnExactCosine` -- three sentences wearing a `struct` and a `witness()`. The owner's
     correction: *"it's definition is a trait and an impl on the generics (that is the math part), and the long
     name is the test."*

     The distinction the sentence-as-type collapsed: a `struct TheX` is a **noun in the vocabulary**, so it appears
     in `carry claims`, in the graph, and in the report next to real mathematics -- and it means nothing. What the
     crate actually has is an operation and a check on it.

     So, in order:
     - the **trait and its impl** are the mathematics (`trait ExactTurn { const DOUBLED_COSINE_SQUARED: i64; }`,
       implemented for `Root<8>`, computed by `whole_square` inside the field);
     - the **long name is a `#[test]`** -- `fn the_eighth_turn_has_an_exact_cosine()`, which asserts the two
       computed squares and their sum. The sentence is `#[test] fn`, the check is the trait's evaluation;
     - a **refusal** stays a `const fn` that panics, because that is what makes the test able to fail at all.

     The two claims that prompted this (`…HasOrderEight`, `…CloseAt`) did not need a better name, they needed to
     stop existing: the order is now a const generic parameter and the table is computed from it, so there is no
     pair of numbers that could disagree. A claim about a definition that cannot be wrong is prose.

182. **Two graphs, not one.** The hunt for non-`#[maph]` shapes found 38 tool markers and 11 function nodes, and
     the obvious migration -- make each tool a function -- fails three separate ways:

     | derivation | what it gets wrong |
     |---|---|
     | `have` from the body's shape | `l_series` calls the exponential, so it reads `whole`; it is in fact written for one modulus. The limit is in the **signature's family**, which no property of the body can see. |
     | `needs` from `calls` | `N(T)` rests on more than it calls. |
     | `needs` from `where` bounds | `zero_count` is defined by `wobble` and `wobble` by `zero_count` -- the derived toolbox would cycle, and `load_for` asserts a cycle away because a pushed-back load never settles. |

     That third one is the clean statement of the difference. A **mutual definition is legal** (it is what
     `Defined` exists for: `E0080` for a value loop, silence for a bound loop) and a **cyclic load is not**. So
     "defined by" and "must be proved before" are different edges with different allowed shapes, and a tool marker
     is not a duplicated function node -- it is the acyclic graph.

     Both halves are now a test (`a_definition_may_be_mutual_but_a_load_may_not`): the cycle is asserted present in
     the function graph, and every goal's load is asserted to settle. Deleting either assertion would let the next
     person try the merge again.

183. **The sentence is a function, not a test.** `sentence!(the_x, { ... })` still failed the owner's test: it is a
     `const` plus a test about one type, and its edges live in a `needs = [..]` array nobody checks. The shape that
     does the work is generic:

     ```rust
     pub fn the_eighth_turn_has_an_exact_cosine<T: ExactTurn>(_: PhantomData<T>) {
         assert!(T::DOUBLED_COSINE_SQUARED + T::DOUBLED_SINE_SQUARED == 0, "...");
     }
     ```

     A **bound is the dependency**: `where T: SomeOtherLaw` cannot be skipped, while `needs = "X"` can be misspelled.
     One body, monomorphised per instance, with the `const`s evaluated during the build. And the refusal is `E0277`,
     which is an error message rather than a green test -- `the_eighth_turn_has_an_exact_cosine::<NotATurn>` fails to
     compile, exactly like a missing `Defined` node.

     Three attempts before this one kept the registry: `TheEighthRootHasOrderEight`, then
     `TheRootsOfUnityCloseAt<F>`, then `sentence!`. Each was a struct or a const trying to be a proof; the trait plus a
     bounded `fn` is the smallest thing that states the arithmetic and cannot be instantiated without it.

184. **The rate of the error term is type-shaped; #40 was wrong about one opening.** The explicit formula turns a
     rate bound into a zero bound: if the error is `O(x^R)`, every zero has `Re rho <= R`. The functional equation
     reflects the zero to `1 - rho`, so the same bound applies to the mirror. Writing `r = N/D`, the two premises
     are `2N <= D` and `2(D - N) <= D`, and together they are `D <= 2N <= D`. The solution set is empty for
     `R < 1/2`, a **point** for `R = 1/2`, and an interval for `R > 1/2`. So the pinning step is not a blank:
     `ratio::TheRatePinsTheLine` refuses any rate but one half and any off-line zero, and
     `a_half_rate_leaves_only_the_line` is the equivalence as a **verdict** — `(below && mirror) == (D == 2N)` for
     every pair — with `the_half_rate_window` sweeping 64 rows through it while the crate builds and a damaged
     sibling that drops the mirror bound, which `N = 0` kills.

     What stays cited is the bridge itself — "error rate `R` implies every zero is at most `R`" — which is the
     explicit formula. The improvement is narrow and real: the gap between "a sharp error" and "pinned zeros" was
     two things, one analytic (cited) and one arithmetic (now checked). #40 counted the openings as blocks; the
     rate is the one that splits.

185. **`carry flow` is the fixed point of the slime mold, not the slime mold.** The prior art names each half:
     Tero, Kobayashi and Nakagaki (2007) model the tubes with Darcy flow plus `dD/dt = f(|Q|) - D`, and
     Bonifaci, Mehlhorn and Varma (2012) prove that the adaptation converges to the shortest source-sink path.
     `flow::ride` is the *hydraulic* half -- the instantaneous push -- and `heaviest_startable` is one
     hand-applied step of the adaptation. No tube grows, no dead tube stays dead: the built set is maintained by
     hand and `dead_tubes` is reported, never pruned. The first move is therefore cheap and unglamorous (let the
     loop run), the second is the one the crate already names as its blind spot (weight the tubes), and only the
     third inherits a theorem -- which also means it is the one that has to leave `const`. All three, with their
     costs, are in [`slime-mold-lineage.md`](slime-mold-lineage.md).

     The identity that makes the uniform weighting honest is worth typing rather than repeating: each unit of
     demand picks one of its needs uniformly, so `load(v) / DEMAND` is the probability that a random walk from the
     goal visits `v` before a built node absorbs it. That is Kemeny-Snell occupancy, and through Doyle-Snell it is
     an electrical flux with every conductance one. Uniform weighting is then not a caveat about the number -- it
     *is* the walk. A load says "this share of a random proof attempt passes here", which is why the ranking is a
     fact about shape, and why a supplied weight would be a different theorem rather than a tweak.

186. **The weight is a trait method and the loop is a function.** Two of the three moves in the lineage doc are
     code. `Flow::conductance(at) -> u32` defaults to one, so every existing impl and every equal-weight graph
     kept its numbers; `shares` is the one split, and `masked` calls `portion`, so the compile-time path and the
     runtime path are the same arithmetic rather than two implementations that look alike. `schedule` is the
     adaptation: build the most-loaded startable node, record the tubes that stop carrying, relax again.

     Two things kept it from being decoration. The remainder is below the **number of tubes**, not below the
     total weight, because each floor loses less than one unit -- so a weighted split has exactly the drift the
     uniform one had, and `a_split_returns_the_ask` sweeps every residue under coprime weights. And the plan's
     first pick is compared to `heaviest_startable` in a test, because a `Refused` tool carrying demand is the
     day the two rules would disagree.

     The surprising part is a direction: **building a dependent can kill its own prerequisites for that goal.**
     `carry flow <goal> --schedule` prints it as a column -- once a node absorbs, the tubes that were only
     feeding it stop carrying, and the plan says which. That is the prediction the snapshot could not make, and
     it is checkable the next time the flags move, which is the only reason to print it.
