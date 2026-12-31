# Read this first

## The format, in ten lines

One attribute. The **shape of the item** says what you are writing.

```rust
// what the statement says, and which of its checks can actually fail
#[maph]
fn the_odd_squares_are_one_mod_eight() {
    assert!(squared_mod_eight(3) == 1);
}
```

`#[maph]` on a `fn()` writes `const _: () = name();` (the compiler evaluates it, so **a build that succeeds has run
the proof**), a `#[test]` beside it, the registry entry, the citation slot and the Lean mirror. The author writes the
arithmetic and nothing else — no `struct TheX`, no `witness()`, no doctest repeating the call, no hand-written test.
`struct` is an older claim form still in the tree; `fn(args) -> bool` is a claim with damaged siblings; `fn(args) ->
NodeAt` is a function node; `impl` is a product edge. [`crates/maph/examples/the_proof_format.rs`](../crates/maph/examples/the_proof_format.rs)
is the runnable template — copy it, `cargo run -p maph --example the_proof_format`.

**The `const fn`s work.** Several of them look like they should not -- arithmetic in loops, `match` on a
generic, a `while` over indices -- and that is a model training-cutoff artifact, not a bug. Probed on rustc 1.100.1;
`docs/style.md` has the table. Do not "fix" one by moving it to run time.

## Editing: `edit`, never a regex

**Every change to a `.rs`, `.md`, `.py` or `.typ` file in this repository goes through the `edit` tool — one
anchored patch at a time.** `apply_patch` is the same instrument under a different harness; use whichever your
environment provides. What is forbidden is the thing that keeps being reached for instead:

- ❌ `re.sub(...)` / `str.replace(...)` over a whole file, from a script or a heredoc
- ❌ `sed -i`, `perl -pi`, `awk` rewrites
- ❌ a loop over `pathlib.rglob('*.rs')` that writes
- ❌ python heredocs (`python3 - <<'PY' ... PY`) that touch source

Scripts may **read** (census, grep, count) and may **write generated artifacts** — `docs/report.html`,
`toolbox_generated.rs`, `fuzz/`, `sources/` transcriptions. They may never write hand-authored source.

### Why, measured

Four sweeps in one session tried to rewrite source mechanically. Every one of them broke the tree, and each broke it
in a way the script reported as success:

| sweep | what it did | how it was caught |
| --- | --- | --- |
| claim → sentence | replaced the `#[maph]` attribute and left `pub struct TheX;` standing, because the end of an attribute is not the end of a declaration | the duplicated names |
| same | deleted from the struct to the impl, swallowing a free function that lived between them (`limit::as_directed`, three call sites) | the build |
| same | removed **every** `let _ = X::witness();`, including the live one inside a `catch_unwind`, so a refusal test silently stopped testing a refusal | the test failing, not the script |
| `Chi4` → `Chi<4>` | a `\b`-anchored substitution skipped multi-line `use` blocks, then a "dedupe" pass matched function bodies and mangled them | the build |

And twice the script printed `converted: 0` while the files changed, because `re.sub` returns the input unchanged
when its anchor has drifted — a summary is not a receipt.

### What to do instead

- **One `edit` per change.** If a rename touches 50 sites, that is 50 `edit` calls. Slow is fine; a silent mangling
  costs a revert and a re-read of everything.
- **Read before you edit.** `grep -n` for the anchor, `view` the range, then patch. A guessed path or a guessed anchor
  is the failure this rule exists for.
- **If a change would touch 50 sites, ask why.** The crate's answer is always the same: change the *macro* or the
  *type*, so the sites do not exist. `Root<Q>`, `Chi<Q>`, `Modulo<N>` and `#[maph]` on a function all deleted their
  call sites instead of rewriting them.
- **Verify with the compiler, not with a diff count.** `cargo build`, then the tests, then the four waves
  (`--lib`, `cargo test --lib --no-run`, `--bins`, `--tests`). A green `--lib` means one target compiled.

## Writing the thing before placing it

The shape of a change here is two steps, and they use different instruments.

1. **Iterate in a scratch module, inside the crate.** `crates/maph/src/scratch.rs` plus one line in `lib.rs`, or a
   `#[cfg(test)] mod` — anywhere `cargo build` type-checks it. It has to be *in the crate*: `rust-analyzer ssr` and
   `search` resolve paths against the project, and a `/tmp` file is invisible to both. This is where the body, the
   bounds and the refusal get worked out, and `cargo build` is the oracle. Delete it before committing.
2. **Place it with `edit`, and place the *call sites* with `ssr`.** The definition moves by hand — a pattern
   substitution cannot decide where a function belongs. The call sites are the part that is hundreds of
   occurrences and where `grep` over-matches, and that is what SSR is for.

What `rust-analyzer` actually offers, measured on 1.100.1:

```
rust-analyzer ssr <rule>...          # `$a.foo($b) ==>> bar($a, $b)`; edits in place, no dry run
rust-analyzer search <pattern>...    # `$a.foo($b)`; prints matches, no file, no line
  --debug <snippet>                  # debug info for nodes whose source equals the snippet
```

- **`search` first, always.** `ssr` has no `--dry-run`, so the only preview is the same pattern through `search`.
  `search '$T::witness()'` returned 349 matches where `git grep` said 389 — the 40 it dropped were in comments and
  dead doctests, which is exactly the over-match that makes a text sweep unsafe.
- **A path that does not resolve is refused, before anything is matched.** That is the safety property, and it is
  also the limit: `ssr` sees written code, so nothing `#[maph]` emits is reachable by it.
- **`ssr` cannot place a definition**, only replace an occurrence of one. Writing the function by hand and rewriting
  its call sites is the division of labour.

## Landing a change: a pull request, then a squash merge

**Never push to `main`.** Branch, open a PR, wait for `gates` and `lean`, squash-merge, delete the branch. Main
requires a pull request and both checks, and `enforce_admins` is on, so this is not advice.

The reason is not ceremony. `docs/report.html` and `pipeline/toolbox_generated.rs` are generated **and compared by a
gate**, so two branches both regenerate them and the second merge conflicts — and only a rebase can resolve that,
because the right answer is "regenerate", not "pick a side". Three direct pushes in twenty minutes each rewrote
`report.html`; every open PR conflicted on every one, and the work was replayed by hand.

The local half is `.githooks/pre-push`, enabled with `git config core.hooksPath .githooks`: it refuses a push whose
remote ref is `refs/heads/main`, and it refuses an unformatted tree. CI fails fast, so a `format` failure **skips**
the other nine gates — the hook is what stops that being discovered twelve minutes later.

When a PR conflicts, rebase onto `origin/main` and regenerate with `maph report` and `maph codegen`. Never resolve
`docs/report.html` by hand: the conflict is a stale file, not a disagreement.

## The rest

- `docs/style.md` — what a claim is.
- `docs/the-language.md` — the noun/verb/reason grammar, and what it refuses.
- `.github/skills/compiler-guided-proofs/SKILL.md` — the loop: write the claim, read the errors, build only what they
  name. **This file is `README.md`**, by symlink.

Four guides, each one earned rather than written up front. Invoke by name.

When an MCP client is attached, `crates/maph-mcp` serves the registry in process: `maph context <name>` is one tool
call where four verbs used to be, and `maph://claims`, `maph://graph`, `maph://fences`, `maph://index` are resources.
Reads are sub-millisecond; a mutation still goes through `maph`.

- `entrypoints` — which document is for which reader, which are generated and gated, and the rule that all four open
  with the format. Read this before changing a doc.
- `maph-verbs` — the interrogation surface: `toolbox` for the state of the argument, `deps` and `rules` for the
  string edges, `function` and `nodes` for one thing's shape. Read this before concluding anything about the repo.
- `const-limits` — what a `const fn` actually does on this toolchain, probed on 1.100.1 rather than remembered, plus
  the ceiling pattern that replaces a computed array length. Read this before saying "cannot be const".
- `drift` — the facts rustc cannot see: string edges, `//` fences that look like doctests, hand-kept tables. Read
  this before adding a string that names an item.
