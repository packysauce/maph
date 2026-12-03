# Spikes

Throwaway probes that answered questions no amount of reading could. Each is its
own workspace, so the root workspace neither builds nor tests them. The findings
that survived live in `crates/proofcarry/src/binary.rs` and
`examples/number_patterns`.

| spike | question | verdict |
| --- | --- | --- |
| `001-binary-peano` | can whole numbers be a base-2 tower of types, with parity by shape? | validated |
| `002-binary-multiplication` | can the tower multiply, carry and all — and how far does the solver go? | validated, 65535² |
| `003-complete-parity` | can a claim hold for every number with finitely many impls? | validated, three impls |
| `004-binary-subtraction` | can subtraction stay canonical and refuse underflow? | validated, 528 pairs |
| `005-binary-gcd` | can the greatest shared divisor be a type-level function? | validated, 1024 pairs |
| `006-binary-divmod` | can the tower divide one bit at a time? | validated, 997 pairs |

Each directory has its own README with the claim table, the diagnostics it
expects, and what the probe did not show.
