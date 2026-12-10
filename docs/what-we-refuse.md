# 🚫 what this crate refuses

The positive inventory is the language table in [the-language](the-language.md). This is the other
half, and it is the half that is easier to get wrong: every claim in this crate is a `const fn` that
either hands something over or **panics**, and every type is one that a wrong instance cannot name.

The numbers are **not here**. A count copied into prose is wrong by the next commit — the version of this paragraph
that existed before this one said five tools were missing, and three of them were built. Each number has one place it
can be read:

| what | run |
| --- | --- |
| claims, and whether each is callable, generic, a verdict or vocabulary | `maph claims` |
| `compile_fail` doctests, by module | `maph report` — the refusals section |
| what each claim actually says | `maph claims`, or [the-language](the-language.md) for the shapes |

`maph report --check` compares the generated page against the registries, so the numbers there cannot go stale. These
sentences could, so they carry none.

#️⃣ the four shapes of a refusal

**1. the value is out of range.** `MiddleIsFixed<N>` refuses an odd `N`; `HurwitzBoundsDivisionNotDimension`
refuses 16; `WindsNTimes<0>` refuses a walk with no turn in it; a `Rotor` refuses a denominator of
zero. The refusal is an `assert!` in a `const fn`, so it lands at the call site.

**2. the two things are not the same kind.** `Component::checked_add` refuses to add a value's minus
to a plane's minus. `ZeroFree` refuses a margin the height cannot support. `OutsideHorn` refuses a
point inside the horn. These are the refusals that encode a *distinction*, and they are the ones
worth reading.

**3. the claim is false, so the type is empty.** `claims::False` is uninhabited; `HalfTheBitsWithin`
refuses a slack it cannot deliver; `SameRatio` refuses a pair that is not in the same ratio. No
amount of coaxing produces a value.

**4. the structure cannot be built.** `binary`'s type-level arithmetic refuses a subtraction that
would go below zero (the densest module in the crate for `compile_fail` doctests), and the valve
refuses a type whose recursion grows — `E0747` for a computed const in type position, `E0720` for
opaque types that keep expanding.

# 🧨 why the negative half is the load-bearing half

A claim that cannot fail is not a claim. The crate's own history has two of these, and both were
found by asking what would break:

- `Witnessed<P>` kept the witness in a *value* and the property in a *type*, so it could be filled
  vacuously. Nothing refused anything, and the type looked like a proof.
- five claims in `maph all` survived every mutation the fuzzer could apply. A claim no mutation can
  kill is decoration.

So the refusals are not hygiene. They are the part that makes the positive table mean something, and
they are cheap to add: a wrong instance in a `compile_fail` doctest costs three lines and survives
every refactor.

# ✈️ the inverse of the aeroplane

Wald's aeroplane story is about a **sample**: armour the places the returning planes were hit,
because the planes hit elsewhere did not return, and the sample contains only the survivors. The
mistake is taking the survivors as representative.

This crate runs the picture backwards, deliberately. We are not sampling the planes that came back;
we are **blowing holes in the sky** until the only shapes left are the ones that cannot be shot down.
Every refusal is one hole: this value, this dimension, this sign, this subtraction, this recursion.
A proof is the exhaustion of the holes.

Two things the reverse picture gets right that the original gets wrong:

- **no sampling.** A refusal is not a case that happened to fail; it is a demand on the compiler for
  every instance of a family. `compile_fail` covers the whole family at once, which is why 111 of them
  outnumber any table of examples.
- **each hole has a name.** "This does not build, and here is the sentence saying why" is a fact about
  the language, not about a run. Survivorship reasoning cannot be checked; a refusal can.

And the honest limit: you cannot blow holes in an *unbounded* sky. Each hole is exactly one negation,
so the sky has to be described in families -- odd `N`, dimension not in `{1,2,4,8}`, a minus from the
wrong place. Anything not yet describable as a family is still air.

