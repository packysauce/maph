# maph-blood

The Blood rewrite of maph: a cross between Blender and Mathematica.

This starter slice has a native `ui` shell with four panes:

- **Outliner** — the claim registry: checked, cited, and blank leaves.
- **Viewport** — the unit circle with `N`-th roots of unity on a `ui.canvas`, wired to exact root arithmetic.
- **Inspector** — the selected claim, with a live `N` slider and polygon/grid toggles.
- **Notebook** — an exact rational expression evaluator (`+ - * /`, parentheses, unary minus).

## Modules

- `maph/frac.blood` — exact rational arithmetic (sign in numerator, lowest terms).
- `maph/expr.blood` — recursive-descent evaluator over `Frac`.
- `maph/circle.blood` — roots of unity and their geometry.
- `maph/claims.blood` — claim ledger (the maph `checked` / `cited` / `blank` leaves).
- `maph/studio.blood` — the `ui` state machine, drawing, and message handler.
- `maph/studio_tests.blood` — headless UI and math tests.

## Run and verify

```sh
blood test
blood check
blood lint
blood run          # opens the studio window
```

## Method

- Write the wished-for claim or UI test first; compile errors are the work list.
- `blood check` + `blood lint` are the finish gate; `blood test` is the inner loop.
- Mirror maph's math from `../crates/maph` and keep arithmetic exact until a boundary is named.
- The maph method lives in `../.github/skills/compiler-guided-proofs/SKILL.md`.
