#import "../template.typ": facts, todo

// §9 — Related work
//
// Job: place the work without claiming a lineage it does not have.
// Rule: every claim about prior work names a source.

= Related work

== Proof-carrying code

The name is Necula's @necalu1997proof, and the debt should be stated first. In
proof-carrying code a producer ships a program with a certificate, and a consumer
checks the certificate before running it. Here the certificate is a Rust value
and the consumer is the compiler. The difference is that the *statement* is also
a Rust type, so the producer cannot choose a convenient logic in which to be
correct.

== Proof engineering

The survey of proof engineering @ringer2019qed is about scale: organisation,
maintenance, automation, and the human cost of developments that grow past a
single reader. This report is the other end of that axis. It asks what a
development looks like when the constraint is not "make it larger" but "keep it
readable in one sitting", and it reports one answer: give up the strong logic and
keep the refusals.

== Readable machine proofs

Mizar and Isar were built around the idea that a machine proof should read like a
mathematical one @wenzel2003mizar, and the readable-proof tradition continues in
work that generates both a verified and a human-readable argument
@stojanovic2015readable. This report is less ambitious about the language: the
proof language is Rust, and readability is bought by making the claim a sentence
and the receipt a small value. Whether that is enough is exactly what the paper
does not measure.

== Type-level programming

Encoding invariants in a non-dependent type system is an old trick. Haskell has
type families carrying session disciplines @lindley2016session, type invariants
@schrijvers2009type, and a well-known catalogue of what the type level cannot
promote @eisenberg2014promoting. The contribution here is not the encoding. It
is the discipline around it: refusals as data, damaged variants as a requirement,
and a status on every step that the compiler cannot check.

== Mutation and vacuity

Mutating a specification to evaluate a proof process is not new
@bousquet2010proof, and formal mutation testing has a developed literature
@alberto2016formal. What is different here is the unit and the verdict: the unit
is a single claim, and a claim whose mutants all survive is reported as a failure
rather than a low score. The mechanism is cheap enough to make that verdict part
of the build.

== Assurance cases

An argument whose leaves are labelled by epistemic status is close to a goal
structuring notation, and recent work translates GSN into proof obligations
@yadav2026mcsafe. Defeaters and eliminative argumentation pursue the same
question from the other side: what would make this argument wrong
@bloomfield2024defeaters. The difference here is that the *checked* leaf is a
program the compiler accepts, and the *blank* leaf is a type that cannot be
built. The ledger is about auditability, not soundness.

== The same mathematics, the other strategy

Loeffler and Stoll formalise zeta and Dirichlet $L$-functions inside Mathlib, and
state the Riemann hypothesis there @loeffler2025zeta. That development is the
natural comparison and the stronger one: it can state things this crate cannot
state at all. The comparison worth making is not which is better, but what each
can claim about its own audit — a question the next section takes up.

#todo[
  Add the three sources a referee will expect: a dependent-type proof assistant
  comparison, the const-generics RFC, and one survey of proof readability. Then
  cut this section by a third; it is currently longer than the contribution it
  supports.
]
