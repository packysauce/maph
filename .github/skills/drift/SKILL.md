---
name: drift
description: Use when adding or renaming a claim, a tool, a route, or a count that appears in prose. The class of fact rustc cannot see — string edges, comment fences, hand-kept tables — with the verb or test that catches each, and the ones nothing catches.
---

# drift

Everything here is a fact stored as text where a type could have held it. Each one went stale in this repo with **all
eight gates green**, which is the point: a green build is evidence about the things the compiler was told.

## the four that have actually broken

| carrier | how it breaks | caught by |
| --- | --- | --- |
| `needs = "SomeClaim"` | the claim is renamed or migrated to a statement; the string does not move | `carry deps` — it **errors** on a dangling edge |
| `rule("…", "…", "SomeClaim")` | same | `carry rules` — it errors on a name that is not registered |
| a row in `sources/claims.txt` | the claim leaves the sheet; the row routes nothing | `tests/routes.rs`, added after five of seven rows went dead |
| a number in `docs/report.html` | the registry moves | `carry report --check`, the `report` gate |

The first two are the same bug wearing two names, and both were live in one session: `count.rs` and `wobble.rs` named
a claim that had become a statement, and `unitary.rs` named one renamed an hour earlier.

**The rule that follows: a string naming an item is a place to drift.** Prefer an edge derived from the body — a
`where` bound is checked by the compiler, a call is a fact the shape dump can read. `needs` exists only where an edge
is not a call.

## the one nothing catches, until now

A **comment that looks like a doctest**:

```rust
// ```
// use maph::euler::TheProductCollectsEachNumberOnce;
// let _ = TheProductCollectsEachNumberOnce::witness();
// ```
```

`//`, not `///`. It is never compiled, so nothing in the toolchain can see that the type was deleted. Sixty-three of
these across thirty-one files were citing types the migration had removed.

**`carry fences` is the check now.** It walks `crates/` and `examples/`, finds every `//` fence, and asks the registry
whether the name is still live — `Err` when one is not. It does not scan `///`, because a doc fence *is* compiled and a
deleted type already fails the test run.

At the time of writing it reports **54 dead fences**. The fix is not to convert them to `///` — a doctest calling
`witness()` is redundant twice over, because `#[maph]` already emits the `const` and the test. Delete them.

## a claim from outside pins its source and quotes it

When a claim comes from someone else's corpus, the docstring is the only place the provenance can live, and three things
have to be in it or the claim becomes unfalsifiable:

1. **the commit**, not just the repository — `formal-conjectures` at `9097e2f90e66`, linked with the SHA in the URL, so
   the line still resolves when `main` moves;
2. **the statement quoted verbatim**, because a paraphrase of someone else's theorem is a claim about your reading of it;
3. **the status**: open or settled, said plainly. `theorem conjecture : ∃ n > 2, (a n).Prime := by sorry` — the `sorry`
   *is* the problem. Saying "there is no proof to link, here or there" is more useful than a citation to a page nobody
   has proved.

And say what the module **does not** do, in the same breath as what it does. A contribution to an open problem that is
not a solution has to be checkable as exactly what it is, or the next reader will assume more.

## hand-kept tables

The crate's own rule: **a table may hold a judgement, never a restatement**, and *a taxonomy may be hand-typed; its
completeness must be gated*.

| table | status |
| --- | --- |
| `MARKERS`, `DECLARED`, `REFUSED`, `MODULE_SUBJECTS` | deleted — each transcribed what `impl`s and doc comments already said |
| `VERBS` | deleted — the clap tree is the list, and `carry schema` reads it for the MCP catalog |
| `sources/claims.txt` | hand-typed, so its completeness is a test |
| the build-next ranking | moved into `carry report`, because the order is `reachable_after` |

## the check to run before adding a string

1. Can this be a type? (`subject = Physics` is a marker, not a name.)
2. Can it be a `where` bound? Then the compiler holds it.
3. Can it be derived from the body? Then `calls_in` already collects it.
4. Otherwise it is a string, and something has to check it exists — name the verb or the test in a comment beside it.
