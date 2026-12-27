# The PQ spike: the machine wears the Merkle skeleton

Patrick's session-closing readings, formalized as a design note. The
state machine (the certified class graph) turned out to implement the
skeleton of a stateful post-quantum signature scheme. Not a scheme
yet — a shape, at toy scale, with two kernel-checked claims under it.

## The mapping

| our machine | the PQ scheme it wears |
|---|---|
| the certified states | the one-time keys / the codewords |
| the descent = "smush the chain into a Bell state" | the hash-chain -> the Merkle root (the XMSS construction) |
| the siblings off each route | the authentication path (the "broken in half") |
| the deltas between class pairs | the LWE-style errors: state + delta = neighbor |
| the greedy descent to c15 | the syndrome decoding (the code-based walk) |
| TheNobleGasIsTheGlobalMinimum | the no-cycle guarantee XMSS assumes and we proved |
| TheDeltasAreDistinct | the round function injective on its table |
| TheDeltasAreEdgePatterns | the diffusion pattern (the moved bits, edge-local) |

## The security profile

**Classical-fast to use, unmeasured-hard to invert, structurally
quantum-blind.** The chain requires the previous output: the quantum
toolkit has no purchase (no superposable input space, no Grover search
to accelerate — the descent is a certified directed walk, no Shor
periodicity, and the chain's depth eats the coherence budget). The
classical computer smashes it instantly: serial, deterministic,
certified. The anti-quantum shape is the XMSS argument — the serial
chain defeats the parallelism the quantum attacks feed on.

## The decentralized trust model

Instead of the blessed-curve model (one committee-approved instance,
the Dual_EC-shaped trust surface, FIPS 203 inheriting it), the ruleset
is public and the instance is personal: each user generates their own
polytope from the Bell ruleset (their own rung q and scenario), runs
the census certifier, and publishes the certified checkpoint as their
public key material with its receipts attached. The monster codeword
space is the INSTANCE FAMILY: the rung ladder times the scenario
combinatorics — astronomically many certifiable state spaces, so
instance-enumeration dies before key-enumeration starts.

**The certifier is the KeyGen**: the campaign's own pipeline
(checkpoint census -> the kernel-checked structure claims: the unique
attractor, the edge-local deltas, the collision-freeness, the
class-count bound) is a key-generation algorithm with proof-carrying
output. The kernel-checked claims become the acceptance tests.

## The honest gates

1. **Instance hardness is unmeasured.** The inverse problem
   (reconstructing a state from its route) has no measured cost. If
   the Bell-descent's decoding is poly-broken, the scheme is a toy
   with a beautiful shape. The deltas-as-errors reading says it might
   hold; nothing prices it yet.
2. **The digest space is 34 at (2,4,2,4)** — catastrophically small
   for crypto. The monster is the family, not the instance.
3. **The trapdoor (the census laws as the key-generation) is a
   sentence, not a claim.** It wants a paper section.

## Status

Two claims kernel-checked (TheNobleGasIsTheGlobalMinimum,
TheDeltasAreDistinct), one banked earlier
(TheDeltasAreEdgePatterns). The registry: 320 / 166. The spike is
formalized to the honest edge; the next instrument is the hardness
measurement, and the next milestone is the q12 census reading as a
key-generation batch rather than a counting task.

## The one-sentence form (Patrick's)

"There's no way out of the graph that doesn't pass through that
node." The convergence argument as pure topology: the unique sink
plus the reachability. Our machines carry both halves kernel-checked
(the basins census + the monotone potential). The Collatz conjecture
is the same sentence — no way out except through 1-4-2-1 — with the
topology believed and the reachability open. The difference between
the certified machine and the legend is which half holds the
certificate.
