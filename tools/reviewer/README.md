# proofcarry-reviewer

An agent that audits this crate's claims. The Copilot SDK is used for one thing: letting a model **ask the crate
questions** instead of reading its source.

```sh
npm install
npx tsx index.ts                       # the default audit prompt
npx tsx index.ts "check the unit algebra"   # anything you like
```

## the tools

Each one shells out to a `carry` verb, so the agent sees the **link-time registry** — every claim the compiler
expanded, not every claim a grep can find:

| tool | verb | what it answers |
|---|---|---|
| `find_claims` | `carry claims <phrase>` | which claims mention this, and what they say |
| `claim_graph` | `carry deps [name]` | what rests on what, and which edges name nothing |
| `symbol_rules` | `carry rules` | which symbol rules are checked and which are still prose |
| `unit_holes` | `carry units` | pairs that compose into a named unit and have no impl |

## what it is for

"A claim whose `witness()` cannot fail is decoration" is a judgement, and judgements are what an agent is good at —
but only if it can see the registry. Without the tools it audits the prose; with them it audits the claims.

Verified: `npx tsx index.ts "List the claim names that mention 'turn'…"` called `find_claims` and returned 26 names.
