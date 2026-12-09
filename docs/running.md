# Running it

The verbs are the clap tree in `crates/maph/src/cli/mod.rs`, and rendered onto
[`report.html`](report.html) by `maph report`. That is deliberate: this page used to keep its own copy and the
copy had drifted -- eight verbs missing, four it still offered. `maph schema` reads the same tree for the MCP tool
catalog. The three you will type most:

```sh
cargo run -p maph -- verify     # all twelve gates, with a table at the end
cargo run -p maph -- report     # write docs/report.html from the registries
cargo test                            # the harness's own tests

cargo run -p two_plus_two             # look at a proof
cargo run -p and_symm
cargo run -p number_patterns          # one universal claim, one instance check
cargo run -p odd_square_mod_eight     # every odd square leaves one modulo eight
cargo run -p generalized_riemann_hypothesis   # a cited root, wired steps, named blanks
cargo run -p dirichlet_mod_four               # an argument that is mostly checked
cargo run -p shors_algorithm                  # a period, a factor, and the machine that is cited
```

The probes that produced `maph::binary` are folded into
`crates/maph/tests/` as dense sweeps: subtraction, gcd, and divmod each
check value and shape for hundreds of pairs while compiling.

A proof is a crate in `examples/`. Each depends on `maph` and nothing else,
and each route gets its own module inside it — so one proof, several checkers, side
by side. `maph` generates those crates and the workspace members list; add a claim
to `sources/claims.txt` and one appears.

`sources/claims.txt` says which claims get a receipt and by which route. A claim
with no line there is refused, not skipped.

Anything the transcriber cannot carry is refused **by name** and written to
[`docs/not-yet.md`](not-yet.md) — a work list, not a wall.

## The trust boundary is a build boundary

```sh
cargo check -p maph --no-default-features
```

That compiles `claims`, `binary` and `order` — the meat — with `core` only: no
`std`, no allocator, and one build-time dependency (the proc macro that spells
numbers). Everything that renders, transcribes, or touches a file lives behind
the `std` feature, because none of it decides whether a claim holds.

The number types' `ProofView` impls live in `typed.rs` rather than `binary.rs`
for exactly this reason: drawing a number is a party mode, and it needs a
`String`.

## Where Lean lives, and what it is for

**There is no Lean source in this repository.** Nothing here reads Lean, and no Lean
declaration is checked in. The direction is one way:

```sh
cargo run -p maph -- lean   # Rust -> Lean, then lake checks it
```

The claims live in Rust — [`crates/maph/src/pipeline/export.rs`](../crates/maph/src/pipeline/export.rs) —
and `maph lean` prints them with the `ToLean` trait and asks a Lean kernel to accept the
result. That is the whole story: Lean is a second opinion on what Rust emits, not a place
where proofs are written.

The **argument** crosses the same boundary, and that is the interesting part. Every step
of `progression::ARGUMENT` is rendered into Lean's own vocabulary:

- a **checked** step becomes a `theorem` the kernel evaluates;
- a **cited** step becomes an `axiom` with a source named in its doc comment;
- the conclusion is a theorem that uses every one of them, and the module ends with

  ```lean
  #print axioms infinitely_many_primes_in_each_class
  ```

so building the file *prints the citation list*. A Lean kernel reporting the exact set of
assumptions our conclusion rests on is the audit this project wanted: not "trust our
ledger", but "here is the ledger, as the kernel counted it".

A step with no Lean rendering is a **refusal** — `maph lean` fails and names it — so a
step cannot quietly stop being exported.

`lean/` holds three pieces of infrastructure and no proofs: `lean-toolchain` pins the
version, `lakefile.toml` names the one generated library, and `sources/Generated.lean` is
the output, regenerated on every run and not committed.

A claim the renderer cannot write is refused by name. `four_plus_four` is a hole, so it is
refused rather than printed as `sorry` — `sorry` compiles, and that is exactly the problem.

## The old two-way story, for the record

The transcriber still speaks the written form ([`crate::sheet`]), and it is still fed by
Rust: `maph check` builds one crate per claim and breaks each one on purpose. What is gone
is the *fixture* — a Lean-produced `proofsheet.json` that used to feed both the transcriber
and the renderer. It meant the Rust pipeline needed a Lean toolchain to have any input, and
that is the wrong way round.

## The whole suite, in one command

```sh
cargo run -p maph -- verify
```

Five steps, each one a claim about the repository, each able to fail alone:

| step | what it says |
|---|---|
| `format` | the formatting is the project's, not one machine's |
| `core only` | the core builds with `core` only, so nothing behind `std` leaked into the part that decides whether a claim holds |
| `suite` | every test passes |
| `pipeline` | Lean writes the sheet, the examples build, and every broken variant is killed |
| `lean` | the tree renders back to Lean, and lake accepts it |

A failing step does not stop the rest: knowing that formatting *and* the Lean round
trip both broke beats knowing about whichever finished first. When it was first run it
immediately found the working tree unformatted, which is the entire argument for having
it.

## What the reader carries, measured

The written form is small on purpose. How small, measured by running the emitter over
a ladder of ordinary theorems (all in the `Claim` namespace, one per build, olean
deleted between runs):

| theorem | verdict |
|---|---|
| `2 + 2 = 4 := rfl` | read, proof `refl` |
| `n + 0 = n := Nat.add_zero n` | read, proof `lemma Nat.add_zero` |
| `2 < 3`, `n ≤ n` | **refused**: no shape for an ordered relation |
| `P ∧ Q ↔ Q ∧ P` | **refused**: no shape for a biconditional |
| `∃ n, n = 2` | **refused**: no shape for an existential |
| `P → Q → P := fun h _ => h` | read, the arrows become parameters |
| `(P ∧ Q) ∧ R → P ∧ (Q ∧ R)` | read, proof `maker And.intro` |
| `P ∨ Q → Q ∨ P` | read, proof `lemma Or.elim` |

**5 of 9 read.** The four refusals are ordered relations, `↔`, and `∃` — the shapes
that are not in the six the reader knows.

Three things this measurement makes clear:

- **It never mis-reads.** Every refusal is `no shape for the goal of <name>` and the
  build stops. There is no case where a claim came out with the wrong statement.
- **Proofs degrade rather than refuse.** Anything outside the seven structural forms
  is recorded as the head constant: `Or.elim` keeps none of its case functions. That is
  honest as a receipt and lossy as a proof — and a bare head like `Or.elim` would not
  render back at the right arity.
- **One unreadable claim kills the whole sheet.** `#emit_sheet` throws on the first
  goal it cannot shape, so coverage is all-or-nothing per run, not per claim.

The fixture in `sources/Starter.lean` is fully inside the readable set: 5 theorems, 4
carried and 1 refused for its hole, and the 4 render back to Lean that lake accepts.

## The MCP server

`crates/maph-mcp` serves the registry to an agent. It is one stdio process, and the reads happen **in it** — measured
at 0.4–1.8 ms per call, against 9 ms for spawning `maph` and 134 ms through `cargo run`.

```sh
cargo build -p maph-mcp
./target/debug/maph-mcp        # MCP over stdin/stdout; .mcp.json already points at it
```

It serves two things:

- **resources** for the addressable data: `maph://claims`, `maph://graph`, `maph://fences`, `maph://rules`,
  `maph://index`, `maph://toolbox`, and the templates `maph://claim/{name}` and `maph://index/{term}`.
- **tools** derived from this command tree: `maph schema` reads clap, so a new verb appears as a tool with no second
  list. Each tool carries the current MCP metadata — `title`, `outputSchema` for the verbs that write the JSON
  envelope, and the four behaviour hints (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`) — from
  one marker type per verb in [`maph/tool.rs`](../crates/maph/src/cli/tool.rs), so a verb with no policy panics in
  the catalog instead of losing its hints. `maph context <name>` is the one to reach for first — it answers "what is this node" in one call instead of
  `claims`, `deps`, `function` and `rules`.

A mutation (`write`, `check`, `verify`, `new`, …) still goes through the `maph` binary, because it is seconds long
anyway and a freshly built binary is the right tool. Reads never spawn anything.

Five rust-analyzer tools ride beside the catalog. `rust_diagnostics` runs `rust-analyzer diagnostics` and returns
`{path, line, column, severity, message}` for each finding — the one RA CLI that carries a location, and the only way
to see code behind a switched-off `#[cfg]`, which `cargo check` never compiles. The other four speak LSP to a child
`rust-analyzer`, started on first use and kept warm:

| tool | answer |
| --- | --- |
| `rust_symbols` | symbols matching a query, with `path`, `line`, `column` and kind |
| `rust_references` | every reference to a symbol, **with the source line** |
| `rust_definition` | where the symbol is declared |
| `rust_hover` | its signature and docs |

Measured on this tree: `rust_symbols` 2.7 s on the first call (the crate graph loading), `rust_references` 0.5 s for
17 locations, `rust_hover` under a millisecond. A name that resolves to several declarations comes back as
`candidates`, never as a guess. `rust_ssr_preview` — the dry run `ssr` does not have — is still to do; applying a
rewrite stays a `bash` call so no tool rewrites source.

## Adding a shape is one walk

The written form's six shapes used to be spelled out three times — as Rust types, as
Lean source, and as the canonical string that fingerprints a claim. A table replaced
those three `match`es, and the table was still the wrong tool: it put a shape's meaning
away from the shape, and its Rust column had to be coaxed into deriving type names.

Now it is `serde`'s split, which is what it should have been.

- `Shape::render` owns the **traversal**. One walk, in one place, so a shape cannot be
  known to one dialect and unknown to another by accident.
- `spelling::ShapeRenderer` owns the **spelling**. A dialect is a struct implementing
  one trait: `Canonical` for the fingerprint, `LeanWriter` for source, `RustWriter` for
  the example crates.

Two number rules, not one, because they are different questions: `x = y` has numbers
where numbers belong, while `Shape::Nat(4)` is a value standing where a proposition
should be. A fingerprint can spell both; a type and a theorem cannot.

Rust type names are read out of the compiler: `claims::bare_name_of::<T>()` takes
`core::any::type_name`, drops the generic arguments and the path, and returns `And`.
Nothing is typed by hand, so there is nothing to drift — a rename changes the answer
rather than leaving a stale string behind. The cost is that `type_name` does not promise
a stable *format*, which is why the reading is pinned by tests for every type the writer
names, nested arguments included. The canonical column stays literal on
purpose — a fingerprint that drifts silently is worse than one written by hand — and
Lean cannot be derived from Rust without a Lean printer.

`tests/spelling.rs` pins the traversal with a tracing writer: it records the calls, so
nesting order and rule choice are both testable, and a shape added to the traversal
without a dialect rule fails to compile.
