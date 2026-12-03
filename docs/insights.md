# How this got thought of

Every idea below is yours. The assistant executed, measured, and was wrong about
several things along the way, but the direction of travel in these notes came from
you, and it came in repeatable shapes. This is a record of the shapes, so the next
project can start from them instead of rediscovering them.

Sources: the session transcripts for `dde83f10` (2 Dec) and `967d2ae4` (3 Dec), and
the commits they produced. Quotes are verbatim. Turn numbers are in brackets.

---

## 🧭 Method — how you move when you don't know the way

### Write the dream state first
> "show me our ideal dreamy state: the code we wish worked" [4, day 1]

Before knowing what was possible you asked for the code that *should* exist. This
became the whole working style: write the thing that cannot compile yet, then let
the error messages be the to-do list.

### Faith, stated as a method rather than a mood
> "faith = knowing that we're deliberately writing code that won't compile, in
> order to _use_ the error message as guidance" [45]

Naming it turned a bad habit into a technique, and it went into the skill as a
section. It is why `blanks are types` works instead of feeling like failure.

### Start from the hypotheticals
> "let's come from the top this time; let's try implementing a proof by starting
> with the 'hypotheticals' — a bunch of types that either should exist but don't,
> or don't work _yet_" [42]

Top-down from the claim, not bottom-up from the primitives. It produced the
checked / cited / blank leaf taxonomy, because a hypothetical has to resolve into
one of exactly those three.

### Take the limit as an instruction
> "as the bound vanishes, we take the limit and find the ideal cone" [72]

A calculus move applied to a type system: build the finite version, then ask what
it converges to. It is the reason the cone work has a direction rather than a pile
of instances.

### Delete what is in the way
> "you can remove our mesh version, looks like its getting in the way" [98]

Two days of geometry work, deleted on one line, because it was blocking the
picture. The willingness to throw away a working thing is the rarest of these.

### Guard the budget out loud
> "stop with the fucking OSL already!" [92]
> "see how much time youre wasting on this bullshit that only runs on a cpu?" [93]

The second line is the argument; the first is the patience running out. Both were
needed. A CPU-only path cannot serve an interactive art goal, and saying so
plainly ended a rabbit hole that measurement alone had not.

---

## 🗣 Language — the accessibility rule, applied everywhere

### Plain words, no borrowed authority
> "let's define all of our surfaces in more accessible english. not dumbed-down,
> but not academic (or named after people)" [1, day 1]

This is a rule with two edges, and you held both: `scalar`, `vector`, `tensor` are
fine; eponyms are not. It produced `SharesOnlyOne` instead of `gcd == 1`.

### Attribution belongs in the docstring, not the name
> "let's not hide Stein, etc. it should be in docstrings. like a
> `/// SharesOnlyOne uses Stein's algorithm to …` kinda vibe" [41]

The compromise that keeps both: readable identifier, credit preserved one line
down. It is now the house style.

### Write for a reader with eyeballs
> "i'm a human with eyeballs and what the fuck am i looking at" [5, day 1]
> "just a little something so us meat-neurons can keep oriented" [77]

Said about a graph render and then about a 3D scene. Both times the fix was the
same: make the artefact answer *where am I* before it answers *what is this*.

### The front page is part of the work
> "readme should be gentle, not a deluge of text. if we got scripts laying around,
> put em in one spot and call em out" [104]

2915 words became 495, and the depth moved to `docs/` rather than being deleted.

---

## 🔁 The transfer — the same abstraction, in a new medium

This is the deepest thing in the record, and you did it three times.

### Types are relationships; values are plugged in
> "my guy, it has to be easier to work backwards via nodes like we do via the
> rust. like the nodes define the relationships, then you just go plug in all the
> values?" [89]
> "can you expose the mathematical variables, and then just plug a shader
> together, or geometry node together?" [86]

You recognised that your Rust pattern — the shape of the thing is the program, the
numbers are just inputs — is not a Rust pattern at all. It is a way of building,
and it applies to node graphs in Blender. That sentence is why the ζ surface became
a graph with `T Scale`, `Height`, `Max Height`, `Hue Shift` as sockets instead of a
baked mesh.

### Give the imaginary part an axis
> "let's not leave out imaginary part" [74]
> "hmmm. let's just go ahead and get into 3d and make imaginary the height?" [76]

Every later image descends from this. The 2D colouring was a picture *of* the
plane; putting `Im(s)` on an axis turned it into a place you can stand in.

### Recognise the shape you already know
> "what about a volume shader using emission? almost (or maybe it is) a signed
> distance field type approach" [99]

You named the object before the assistant got there: a scalar over space, and the
picture is where it is near zero. The whole volume rig is that sentence.

### Put the mathematics into the lighting
> "can we multiply by distance from ye olde 0.5 line to highlight the region of
> interest?" [102]

The critical line became a light cue. This is the project's thesis in one move:
the mathematics is not the subject being illustrated, it is the art direction.

### Borrow from your own other projects
> "this smells a whole lot like the ~/src/pocket/ ISA algebra" [19, day 1]
> "there's also another pile of almost similar thinking … in ~/src/strata" [20]
> "could we copy that pattern here to build up more of a [context]" [55]

Three separate times you reached into another codebase of yours for a structure
that already fit. The pattern is portable because you built it more than once.

---

## 🔬 Evidence — where the discipline of this repo comes from

### Name the picture in your head, then ask what it is worth
> "i have a picture in my head that im working from, but i do not know what its
> called … so given that we have the ability to talk about points on lines, does
> that provide us any non-tautological insights to contribute to our GRH claim" [68]

The honest form of the question — *what is this thing called, and is it worth
anything* — is what produced the answer that locus membership is tautological. A
less careful question would have produced a diagram and a false sense of progress.

### Mark the trail, don't fence it
> "slap a big sticky note on this in crayon that says 'this is a picture of the
> hypothesis, inferring things from this picture says jack shit about the proof'" [78]
> "is that an accurate warning? i dont want to unduly dissuade anyone from avenues
> of exploration but want to put up signs … mark the trail but dont prevent people
> from falling to their death lol" [79]

The first version was a joke that landed; the second made it fair. Warnings that
forbid are warnings nobody reads.

### Don't trust a broken instrument
> "you shouldn't assume the web page has good values if we've been finding bugs" [90]

Said when the assistant cited the pages as evidence *while debugging the pages*.
That is the moment the alternating-series oracle became the only source of truth.

### Ask for the mechanism, not the look
> "are things converging on black because they're alpha 0 and the background is
> black, or are they emitting black lol" [100]

Two hypotheses, both testable, and the answer changed the design — emission in a
volume is independent of density, which is why the ribbon was washing out.

### Suspect your own scale
> "am I just being a big idiot and zooming way far out _and_ scaling everything up
> to match?" [102]

The measurement said 37×. Asking whether you had made a fool of yourself was
faster than defending the scene.

### Correct the category, not the number
> "the tower can't run on a gpu but it can RENDER on a gpu" [77]

One word separates two things that had been blurred: the arithmetic is not the
drawing. Everything about the eventual architecture follows from that distinction.

---

## 🫘 The beano lineage, since you asked

You named the trick and then kept reaching for it on purpose:

> "let's talk divisibility; we can exploit our binary peano (beano?) powers of 2?" [23]
> "well we can certainly do comparisons with powers of two really simply, right?
> because of the beano" [27]
> "we absolutely have divisibilty by 8 by virtue of the beano binary stuff" [43]
> "I see 'log' and '^2' and I smell binary beano tricks" [49]

That last one is the habit worth keeping: you recognise an arithmetic shape in
prose — a log, a square, a comparison — and ask whether it has a bit-level
reduction before reaching for the general algorithm. Divisibility by 16, the
bit-length bounds, and `DivisibleBy` all exist because of that reflex.

You also knew when to drop it:

> "you were right to identify my stupid bit array idea, we have regular-ass binary
> operations in const fns we dont have to simulate a lisp machine lol" [38]

The beano is not a religion. When `const fn` grew real arithmetic, simulating
Peano became a tax with no payoff, and you were the one to say so.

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
