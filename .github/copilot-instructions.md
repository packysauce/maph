# Read this first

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
| claim → sentence | replaced the `#[math]` attribute and left `pub struct TheX;` standing, because the end of an attribute is not the end of a declaration | the duplicated names |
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
  *type*, so the sites do not exist. `Root<Q>`, `Chi<Q>`, `Modulo<N>` and `#[math]` on a function all deleted their
  call sites instead of rewriting them.
- **Verify with the compiler, not with a diff count.** `cargo build`, then the tests, then the four waves
  (`--lib`, `cargo test --lib --no-run`, `--bins`, `--tests`). A green `--lib` means one target compiled.

## The rest

- `docs/style.md` — what a claim is.
- `docs/the-language.md` — the noun/verb/reason grammar, and what it refuses.
- `.github/skills/compiler-guided-proofs/SKILL.md` — the loop: write the claim, read the errors, build only what they
  name.
