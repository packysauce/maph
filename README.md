# proofcarry

Proofs written in Lean, re-checked by the Rust compiler.

A **claim** is a statement wanting a proof. A **receipt** is a Rust value that
proves one: the claim becomes a type, the proof becomes a value of that type, and
the claim holds exactly when that type is **fillable**. `False` is the claim with
no makers, so no receipt for it can exist, and the compiler refuses the build.

Lean proposes, Rust checks. Everything downstream of `proofsheet.json` is Rust,
including the thing under test.

## 🗺 the map

| where | what it is |
| --- | --- |
| `crates/proofcarry/` | the checker: claims, whole numbers as types, the written form, the transcriber |
| `examples/` | one proof per crate — several checkers side by side for the same claim |
| `web/` | four self-contained pages that compute ζ in the browser |
| `blender/` | the ζ scene you can fly through |
| `docs/` | the long-form: [argument](docs/argument.md), [seeing ζ](docs/seeing-zeta.md), [surfaces](docs/surfaces.md), [running it](docs/running.md), [not yet](docs/not-yet.md), and [how this got thought of](docs/insights.md) |
| `sources/` | `claims.txt` — which claims get a receipt, and by which route |

## ▶️ run it

```sh
cargo run -p proofcarry -- all      # Lean writes the sheet, then build and break
cargo run -p proofcarry -- ledger   # what each receipt stands on
cargo test                          # the harness's own tests

cargo run -p two_plus_two           # look at a proof
cargo run -p generalized_riemann_hypothesis   # a cited root, wired steps, named blanks
```

## 🧰 scripts

Two, both in `blender/`, no dependencies beyond Blender's own Python.

```sh
blender -b --factory-startup -P blender/build_sheet.py
```

- **`blender/build_sheet.py`** — bakes ζ into a domain colouring, builds the
  vaporwave scene, saves `blender/riemann.blend` and renders `blender/preview.png`.
  Open the .blend, `Shift+`` to fly.
- **`blender/zeta_ref.py`** — the float64 ζ and the palette it shares, plus the
  alternating-series oracle every bake is checked against. Not run directly.

`.vscode/mcp.json` points a Blender MCP server at the addon socket on
`localhost:9876`, so an agent can drive a live session instead of rebuilding.

## ⚖️ the rule that makes it worth anything

A receipt that builds proves nothing on its own — the translation could be wrong
and still compile. So every receipt arrives with **broken variants** of itself,
and the build must *fail* on each one. A claim whose broken variants also build is
reported **toothless**, and that is a failure, not a pass.

Every receipt also arrives with a **control** — itself — which must build. If the
control fails, the run is worthless rather than green.

## 🖼 a word about the pictures

The pages and the scene are pictures of the hypothesis, not proofs of it. They can
point at where to look and they can show you a counterexample. They cannot say
anything about all zeros, and the notes on them say so.

Anything the transcriber cannot carry is refused **by name** and written to
[`docs/not-yet.md`](docs/not-yet.md) — a work list, not a wall.
