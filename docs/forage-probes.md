# Forage probes: a registered oracle and its axis

`structure::forage` answers a one-dimensional question: given an oracle that reports
a behaviour at each level, which adjacent levels differ? It surveys at a stride, then
bisects the brackets the survey left open, so a sparse command table costs
`O(k log n)` probes instead of a sweep.

What was missing was the rider: the report was reachable only from Rust code that
already had an `Oracle` value. A **probe** is the registered form of that value.

## The marker

A probe is a unit struct whose const parameters are the axis. `#[maph(probe)]` reads
`LO`, `HI`, `BUDGET` and `STRIDE` off the type and emits `impl Probe` plus one
`ProbeSpec` registry row:

```rust
use maph_macros::maph;
use maph::structure::forage::Oracle;

#[maph(probe)]
pub struct Nv0073<
    const LO: u32 = 0x0073_0000,
    const HI: u32 = 0x0073_17ff,
    const BUDGET: u64 = 4096,
    const STRIDE: u32 = 32,
>;

impl<const LO: u32, const HI: u32, const BUDGET: u64, const STRIDE: u32> Oracle
    for Nv0073<LO, HI, BUDGET, STRIDE>
{
    type Behaviour = (bool, u32, u32, u32);

    fn observe(&mut self, level: u32) -> Self::Behaviour {
        // the caller's oracle
        unimplemented!()
    }
}
```

The axis is not a second `#[maph(...)]` argument: it is the type. The macro emits
`const AXIS` and a `const CHECK` from the same parameters, so `LO <= HI` and a
nonzero budget/stride are compile-time facts of every instantiation. `DynProbe::run`
evaluates `CHECK` before probing. `maph function Nv0073` prints the parameters, and
the registry row constructs the default instantiation without a table of values.

## The verb

```sh
cargo run --features probes --bin maph -- forage       # list the linked probes
cargo run --features probes --bin maph -- forage Nv0073
```

The walker is an `Iterator`. `Forager::new(&mut oracle, axis)` yields
`(level, behaviour)` one probe at a time, so `take`, `zip`, `fold`, `by_ref`, and
`FusedIterator` all behave; `into_report()` consumes the rest and returns the
`Report`. `run_with` is the non-stepping convenience that constructs one and
collects it.

```rust
let mut walker = Forager::new(&mut oracle, Axis { lo, hi, budget, stride });
for (level, behaviour) in walker.by_ref().take(8) { /* watch it move */ }
let report = walker.into_report();
```

The first real rider is the GA10x GSP NV0073 dispatch table (230 entries, generated
from `RM-CORE.elf`). It is behind `probes` because it is protocol data, not
mathematics. The report says what it proved and what it did not:

```
probe Nv0073: 0x730000..=0x7317ff budget 4096 stride 32
probes 645
boundaries 215 (17 range(s)) 0x730118..=0x730123 ...
unproven 18 0x730000..=0x730117 ...
unverified 5928
```

## The report

- `boundaries`: levels where the behaviour changes, found exactly.
- `unresolved`: brackets known to contain a boundary that the budget did not narrow.
- `unproven`: intervals sampled identically, never proved uniform. A one-sided
  oracle gives a witness for a yes and nothing for a no, so an empty sample is not
  an empty interval.

Two report bugs were fixed on the way in:

1. The three-distinct-behaviours branch pushed both halves to `unproven` **and**
   kept bisecting them, so a boundary found later could sit inside a span already
   labelled "sampled identically". The halves are separating; they now go only to
   the frontier.
2. `merge` joined touching spans across a known boundary, swallowing the boundary
   into an `unproven` interval. Spans now carry their endpoint behaviours, and
   `merge_spans` refuses to join across a behaviour change.

`Report::unverified()` is the honest size of the ignorance: the widths of
`unresolved` plus `unproven`.

## The const boundary

The walker is deliberately not `const fn`. The compile-time half is the beano:
`boundaries_of`, `spread`, and `survey_boundaries` are `const fn` over `u64`
masks. The adaptive walk owns `Vec`/`BTreeSet` and calls a runtime `Visitor`, so
it stays runtime.

A generic `const fn forage<..., V: Oracle>()` was written to see where stable
1.100.1 refuses it. It fails at the trait boundary, not the algorithm:

```
E0015: cannot call non-const method <V as Oracle>::observe
       note: const traits are not yet supported on stable Rust
E0015: cannot call non-const operator  self.at_lo != self.at_hi
E0658: cannot call conditionally-const method <u32 as Ord>::max
```

A concrete version — `const fn observe(level) -> u32`, numeric behaviour,
`const LO/HI/BUDGET/STRIDE` and fixed `[Option<...>; BUDGET]` arrays with inline
`const { None }` — compiles and passes on stable, including the bisection. The
blockers for the generic form are const traits, const comparisons for arbitrary
`B`, and (if the array length is `HI - LO + 1`) generic const expressions. A
separate `const CAP` parameter avoids the last one.

Nightly 1.102 supports `pub const trait` plus `O: const Oracle` behind
`const_trait_impl`, and 1.100.1 backported a fix to the unstable const
`Iterator`; none of that is stable. The boundary is therefore: **concrete,
numeric, fixed-capacity probes can be const; the generic `Probe`/`Forager`
interface stays runtime.**

A second axis is worked out in [tokenizers](tokenizers.md): the token count of `n` repetitions of a unit. It is
piecewise constant, it is **not** monotone (`"a" * 7` is two tokens, `"a" * 8` is one in `cl100k_base`), and
nothing declares where the `a` ladder steps — which is the `unproven` column with a real rider behind it.
