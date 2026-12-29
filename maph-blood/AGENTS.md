This is a Blood package (`package.blood` + `.blood` files).
Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
Run `blood check` and `blood test` after edits (both auto-sync disk).

# maph-blood

Blood rewrite of `maph`, starting from a native UI (Blender x Mathematica).
The Rust source of truth for algorithms is one directory up in `../crates/maph`.

- **Method:** compiler-guided proofs / error-driven development. Write the desired test or API first, let compiler errors drive implementation, then `blood check` + `blood lint`.
- **UI:** `maph/studio.blood` (`ui` package, headless tests with `ui.Scene` + `ui.FakeShell`).
- **Core:** `maph/frac.blood` (exact rationals), `maph/expr.blood` (parser/evaluator), `maph/circle.blood` (roots of unity), `maph/claims.blood` (claim ledger).
- **Port rule:** keep math exact; cite or leave a typed/visual blank at analytic boundaries instead of silently approximating.
