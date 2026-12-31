---
name: maph-verbs
description: Use when you need to know the state of this repo rather than the state of one file — what is built, what a claim rests on, which rules are still prose, where a string edge dangles. The `maph` binary is the interrogation surface; this is the map of it.
---

# maph verbs

`cargo run -p maph --bin maph --features registry,fuzz -- --help` lists 37 verbs. They fall into five questions. Always pass
`--features registry,fuzz`; without them most verbs print "registry feature is off".

**`--json` is global.** `maph --json <verb>` writes exactly one object — `{verb, ok, data, error}` — and nothing
else to stdout. The verbs with a JSON branch are `claims`, `index`, `context`, `deps`, `cites`, `rules`, `nodes`,
`function`, `formula`, `flow`, `fences` and `shapes`; the rest still print tables, and `maph schema` says which is which under
`returns`. The MCP server calls the same functions through `maph::query`, so the CLI and the server cannot disagree.

## what is the state of the argument

| verb | what it answers |
| --- | --- |
| `toolbox` | every tool, `whole`/`part`/`none`, its prerequisites, and **what finishing one brings in a chain** |
| `flow <goal>` | the slime mold: push one unit of demand at a goal, see which tubes carry it. `flow` with no goal lists the goals; `--schedule` prints the build order the adaptation wants |
| `ledger` | every receipt and what it stands on |
| `deps [name]` | the claim graph, walked through the linker; **errors on a dangling edge** |
| `rules` | which rules are checked by a claim and which are still prose |
| `claims [phrase]` | the registry, filtered |
| `cites [phrase]` | every claim that names a source, and every one that does not |

`toolbox` is the one to run first. `is_built` means `whole`, so a `part` tool blocks everything downstream of it —
which is why "0 on the frontier" can be true while twelve tools are startable.

## what does this specific thing look like

| verb | what it prints |
| --- | --- |
| `index [term]` | **start here for a domain**: the claims of one subject or module, with their route, and the gaps (no route, prose rules) |
| `context <name>` | **start here for a thing**: claim, edges, rules, type, function, tool and route in one payload, plus `missing` |
| `function [name]` | one function node or the list: signature, what it takes and returns, `rests on` (derived edges), and each rule with the claim that checks it |
| `formula [phrase]` | **start here for an equation**: every `definition` the registry states, searched by its text in both dialects. `diag` finds `the_monomial`; `gl_3` finds `su3`, because the phrase folds case |
| `nodes [name]` | the **type** graph, read off struct fields — claims and what they are composed of, not function nodes |
| `units` | the unit algebra: implemented products, refused ones, and the pairs the arithmetic cannot separate |

`nodes zeta` answers "no type is named or mentions `zeta`", because ζ is a function node and `nodes` reads claim
types. That is not a bug; `function zeta` is the verb.

## what to write, and how to add it

| verb | what it does |
| --- | --- |
| `shapes [key] [--skeleton]` | the `#[maph]` item shapes, by key, and what each emits |
| `new <shape> <name> --subject <S> [--module m] [--body b] [--route r] [--dry-run]` | scaffold a contribution: the skeleton, the right module, and the metadata. A bodyless scaffold panics, so the build fails until the statement is written |
| `fences` | every `//` comment that calls `X::witness()` and whether `X` still exists |
| `schema` | the command tree as an MCP tool catalog: name, sentence, input schema, `mutates` |

## what does the Lean side have

| verb | what it does |
| --- | --- |
| `write` | the sheet, written back out as Lean |
| `check` | transcribe the examples, build them, and break every one on purpose |
| `lean` | the tree as a Lean module, and `lake` must accept it |
| `prove <claim>` | one claim or idea, handed to Lean |

`check` prints `refused: <claim> — <reason>` and a count — **2 of 4 claim(s) in the sheet have a receipt** — and exits
zero. A refusal is a real gap, not a failure; the gate is on the *count* being visible.

## the gates

`maph verify` runs eight: `format`, `core only`, `suite`, `lint`, `pipeline`, `lean`, `codegen`, `report`. It takes
about 1m30s. `pipeline` is `maph all` (write, check, claims, nodes). `report` compares `docs/report.html` against the
registries.

The `lint` step is deliberately narrow: `-D clippy::eq_op -D clippy::identity_op -D clippy::let_unit_value`, the three
lints that catch a check which cannot fail or a call whose edge was dropped. Every other clippy complaint about this crate is allowed in `lib.rs` with a reason.

## two verbs exist because rustc cannot see the thing

`maph rules` and `maph deps` catch **string edges** — a `rule(..., "ClaimName")` or a `needs = "..."` naming
something that no longer exists. Both have gone stale in this repo while all twelve gates stayed green. See the
`drift` skill.

## flags worth knowing

- `deps --order` — topological order, which is also the cycle check
- `deps --mermaid` — the graph as a flowchart
- `flow --json` / `--html` / `--html-file` — one computation, three renderings. `--html` is a fragment for a chat
  surface; `--html-file` writes `docs/flow.html` and prints only the path
