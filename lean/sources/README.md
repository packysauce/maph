# `lean/sources/`

This directory is tracked because it has to exist: `carry lean` writes `Generated.lean` here, and
`lean/lakefile.toml` points Lake's `srcDir` at it. The generated module itself is gitignored.

A fresh checkout needs one networked step before the `lean` gate can build:

```sh
cd lean && lake update
```

That fetches the pinned toolchain from `lean-toolchain` and Mathlib into `lean/.lake/`, which is
gitignored.
