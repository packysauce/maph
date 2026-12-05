# foundations.py

Which claims rest on nothing, and which only *look* like they do.

Rust has no `pure` keyword, and it does not need one here: every witness is a `const fn`, so the compiler has already
forbidden the impurity a purity annotation would promise. What is left to decide is **what the body appeals to**, and
that is decidable by reading it.

```sh
python3 classify.py
```

```
claims with a witness: 289
  ★  gold    rests on no other claim:                 260
  ★★ diamond gold, calls nothing but arithmetic:       20
  derived    calls a claim or another module:          29
```

- **★★ diamond** — loops, integers, comparisons and assertions, with no helper assumed. The literal gold star.
- **★ gold** — calls a `const fn` on the crate's own number types (`Frac::add`, `Composition::holds`) but no other
  *claim*. Arithmetic through a helper is still arithmetic.
- **derived** — calls another claim's `witness()`, or reaches into `crate::`. These should declare `needs`, and the
  classifier prints the reason so the edge can be written.

## why a source scan is allowed here

`carry` refuses to grep the source, because macro output is invisible to a grep — the registry exists to replace that.
This is the other direction: a **classification to be baked in**, not a runtime query. It proposes; the `needs` and
`foundation` attributes are what the compiler and the graph then see.
