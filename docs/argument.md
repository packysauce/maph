# The shape of an argument

The argument half of the project: how a claim you cannot prove becomes a graph the compiler can check, and where the graph
stops being a proof.

Start with the claim you cannot prove. Model the relationships as types that
consume each other, and let the compiler's errors order the work. Every branch
ends in one of three leaves:

- 🧱 **Checked** — the tower can prove it. `bits(q)² ≤ q²` is a real leaf of this
  kind: `AtMost` resolves or the build fails.
- 📚 **Cited** — someone else proved it. The leaf names the source and the branch
  stops: "Alpoge & Claude (2026)", "the functional equation is classical". A
  citation should say what it is *worth* as well as who said it: the Alpoge–Claude
  result arrives as a Lean development of 175,187 modules whose five theorems
  rest on Lean's three standard axioms and were replayed through two kernels.
- 🕳️ **Blank** — neither yet. A type with a status and a note saying exactly what
  has to exist: `psi(x), the sum over primes, and the sum over zeros`.

The compiler checks the **wiring**, not the entailment. `Node<Premise>` records
that a premise was handed over; it does not check that the conclusion follows.
The status is the human claim, the audit is the evidence, and the difference
between them is the faith the project keeps.

## 🧾 the worked tally

`progression::ARGUMENT` is the case where the difference is countable. Eleven of its
thirteen rows are checked here; two are **cited** — log's monotonicity, from its defining
integral, and the divergence of the reciprocals of the primes in each class (Euler for `q = 4`,
Dirichlet in general). The four rows before the divergence are reductions: an arithmetic core
this crate runs, plus one of the two principles in `foundation`.

`TableIsWellFormed<13>` checks what a table can check: the length, one sentence per row, one
supplier per row, and a cited supplier that is a registered source. `TallyIsHonest<11, 2>`
checks the count the prose states. Neither checks that a row follows from the one above it;
that stays the claim a reader is asked to judge, which is the sentence above.

A typed chain cannot share a node — each nesting is a new type — so an argument
with a shared premise is a DAG in a ledger instead: a mutable context with
`node(kind, label)` and `depends_on(node, premise)`, built in a `const fn`, where
ids let one premise feed several steps. The typed trees keep the wiring
guarantee; the ledger adds sharing and rendering (`ledger()` for a terminal,
`mermaid()` for a viewer).

## 🫀 one AST, two languages

Lean's term and this project's types are the same object seen twice. That is not
a coincidence to be exploited — it is Curry–Howard, and it is why a transcriber
can exist at all without understanding any mathematics.

| Lean | here, as a type | here, as a value |
| --- | --- | --- |
| `True` | `True` | its only maker |
| `False` | `False` | none, which is the point |
| `P ∧ Q` | `And<P, Q>` | `{ left, right }` |
| `P ∨ Q` | `Or<P, Q>` | `Left(p)` or `Right(q)` |
| `P → Q` | `Implies<P, Q>` | a function |
| `¬P` | `Refutes<P>` | a witness that `P` has no value |
| `a = b` | `SameNumber<A, B>` | `refl()` |
| `x` (a hypothesis) | a parameter | the value handed in |
| `Nat.zero` / `Nat.succ` | `Zero` / `Twice`+`TwicePlusOne` | the shape itself |
| a lemma call | a trait bound | whatever satisfies it |

The analogy stops exactly where Lean's elaborator is smarter than a typechecker:
`∀` over an arbitrary type, induction, and anything computed by recursion have no
row here. What replaces them is honest rather than clever — a finite sweep
(`bounded N`), a citation, or a blank.

Which means the pipe is one-way and shallow by design: **eat Lean, poop Rust.**
Lean elicits the term, the emitter reads the part of the tree that has a row in
this table, and the Rust compiler re-derives the proof by trying to build the
type. If the row is missing, the claim is refused by name — never approximated.
