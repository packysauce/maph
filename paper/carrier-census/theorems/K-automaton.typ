#import "../lib.typ": *
// Theorem K — the accelerated automaton is full at every arity. The
// time-side coding of the machine (the Morton codes space, the de
// Bruijn codes time), and the formal statement of "nothing to cheat
// with" in the parity sequences.

== Theorem K (the accelerated automaton is full)

*Statement.* Let $B(2,k)$ be the de Bruijn graph on the $2^k$ parity
windows of the Collatz orbit — the states are the $k$-bit windows,
the edges the shift-and-append transitions, $2^(k+1)$ edges total.
Under the *accelerated* step $n -> n\/2$ (even), $(3n+1)\/2$ (odd),
the automaton takes *every edge at every measured arity*: the
census is $4\/4, 8\/8, 16\/16, 32\/32, 64\/64, 128\/128$ for $k = 1
dots 6$. The honest contrast: under the unaccelerated $3n+1$ step the
$k = 2$ automaton takes only $5$ of $8$ — the $(1,1)$ state is a
phantom (an odd $n$ steps to an even image) — the acceleration is
what completes the automaton.

*Form.* The registry claim `TheAcceleratedAutomatonIsFull`, witness
in the kernel-checked harness; the Lean mirror `stepA` decides the
accelerated step's values. Receipt:
`maph-view/examples/arity_ladder.rs`.

*Engine.* The odd multiplication's mixing: $(3n+1)\/2 mod 2^k$ reads
every residue, and the parity-window dynamics inherit the fullness.
The reading is the time-side completion of the addressing toolkit:
the Morton codes *space* (the vertex addresses), the de Bruijn codes
*time* (the transitions) — and the time-coding being full at every
window width means the parity sequences are unconstrained at every
resolution. There is no forbidden transition to read structure off:
the formal statement of why the Collatz problem is hard is that its
own finite coding carries no arithmetic shortcut at any arity.

*The lens.* Patrick's arity framing: the Morton is the $1\/1$ machine
(a bit to a bit-position, scalar, space), the de Bruijn the $k\/k$
machine (a window to a window, complex-in-complex-out, time). The
framing became a graded invariant of the machine, measured to six
rungs and kernel-checked.
