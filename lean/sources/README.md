# `lean/sources/`

This directory is tracked because it has to exist: `maph lean` writes `Generated.lean` here, and
`lean/lakefile.toml` points Lake's `srcDir` at it. The generated module itself is gitignored.

`ExprShim.lean` is checked in. It reads the `Expr` graph JSON that
`cargo run -q -p maph --example lean_expr` prints, builds `Lean.Expr` values, and calls
`Environment.addDeclCore`, so the kernel checks the shape without a theorem syntax:

```sh
cargo run -q -p maph --example lean_expr > /tmp/expr.json
lean --run lean/sources/ExprShim.lean /tmp/expr.json
```

A fresh checkout needs one networked step before the `lean` gate can build:

```sh
cd lean && lake update
```

That fetches the pinned toolchain from `lean-toolchain` and Mathlib into `lean/.lake/`, which is
gitignored.
