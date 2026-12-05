---
name: carry-verbs
description: Use when you need to know the state of this repo rather than the state of one file — what is built, what a claim rests on, which rules are still prose, where a string edge dangles. The `carry` binary is the interrogation surface; this is the map of it.
---

# carry verbs

`cargo run --bin carry --features registry,fuzz -- --help` lists 23 verbs. They fall into four questions. Always pass
`--features registry,fuzz`; without them most verbs print "registry feature is off".

## what is the state of the argument

| verb | what it answers |
| --- | --- |
| `toolbox` | every tool, `whole`/`part`/`none`, its prerequisites, and **what finishing one brings in a chain** |
| `flow <goal>` | the slime mold: push one unit of demand at a goal, see which tubes carry it. `flow` with no goal lists the goals |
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
| `function [name]` | one function node or the list: signature, what it takes and returns, `rests on` (derived edges), and each rule with the claim that checks it |
| `nodes [name]` | the **type** graph, read off struct fields — claims and what they are composed of, not function nodes |
| `units` | the unit algebra: implemented products, refused ones, and the pairs the arithmetic cannot separate |

`nodes zeta` answers "no type is named or mentions `zeta`", because ζ is a function node and `nodes` reads claim
types. That is not a bug; `function zeta` is the verb.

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

`carry verify` runs eight: `format`, `core only`, `suite`, `lint`, `pipeline`, `lean`, `codegen`, `report`. It takes
about 1m30s. `pipeline` is `carry all` (write, check, claims, nodes). `report` compares `docs/report.html` against the
registries.

The `lint` step is deliberately narrow: `-D clippy::eq_op -D clippy::identity_op`, the two lints that catch a check
which cannot fail. Every other clippy complaint about this crate is allowed in `lib.rs` with a reason.

## two verbs exist because rustc cannot see the thing

`carry rules` and `carry deps` catch **string edges** — a `rule(..., "ClaimName")` or a `needs = "..."` naming
something that no longer exists. Both have gone stale in this repo while all eight gates stayed green. See the
`drift` skill.

## flags worth knowing

- `deps --order` — topological order, which is also the cycle check
- `deps --mermaid` — the graph as a flowchart
- `flow --json` / `--html` / `--html-file` — one computation, three renderings. `--html` is a fragment for a chat
  surface; `--html-file` writes `docs/flow.html` and prints only the path
