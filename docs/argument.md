# The shape of an argument

The argument half of the project: how a claim you cannot prove becomes a graph the compiler can check, and where the graph
stops being a proof.

Start with the claim you cannot prove. Model the relationships as types that
consume each other, and let the compiler's errors order the work. Every branch
ends in one of three leaves:

- 🧱 **Checked** — the tower can prove it. `bits(q)² ≤ q²` is a real leaf of this
  kind: `AtMost` resolves or the build fails.
- 📚 **Cited** — someone else proved it. The leaf names the source and the branch
  stops: "Alpoge & Claude (2026)", "the functional equation is classical".
- 🕳️ **Blank** — neither yet. A type with a status and a note saying exactly what
  has to exist: `psi(x), the sum over primes, and the sum over zeros`.

The compiler checks the **wiring**, not the entailment. `Node<Premise>` records
that a premise was handed over; it does not check that the conclusion follows.
The status is the human claim, the audit is the evidence, and the difference
between them is the faith the project keeps.

A typed chain cannot share a node — each nesting is a new type — so an argument
with a shared premise is a DAG in a ledger instead: a mutable context with
`node(kind, label)` and `depends_on(node, premise)`, built in a `const fn`, where
ids let one premise feed several steps. The typed trees keep the wiring
guarantee; the ledger adds sharing and rendering (`ledger()` for a terminal,
`mermaid()` for a viewer).
