#import "../lib.typ": *
// Theorem C — real-subfield confinement and the Rydberg series.

== Theorem C (real-subfield confinement)

*Before the energies, the modes.* Which modes may carry energy at all is
its own law, machine-checked on the q = 4 tower: within the axial support,
a mode carries facet energy iff its $b$-plane frequency radius is an
integer — the Pythagorean rings $|k| in {0, ..., floor(q\/2)}$ — and the
$bb(a)$-axis modes ride their $b$-partner's ring. The diagonal $b$-modes
$(sqrt(2), sqrt(5), ...)$ stay dark at every rung: the axiality forbids
every off-axis point, so the radius's two-square richness never
materialises. The ring's lit capacity is a step function of position —
$3$ at the origin, $12$ in the interior, $6$ at the $q\/2$ boundary where
the circle's antipodes collapse onto one lattice point — not a function of
the radius's arithmetic. The whole law compiles: `search/mode_law.rs`
evaluates it as const instructions, rustc carrying the receipts (the
irrational is the `false` branch of a const perfect-square test, never a
float). The machine correction it caught: the q = 16 radius-5 ring's lit
capacity is $12$, not the unfiltered $4 dot r_2 (25) = 48$ — the $(3,4)$
Pythagorean points are forbidden modes. *Lens:* the orbital reading —
shells, capacities, selection rules, Patrick White's hydrogen-gallery
frame. *Engine:* character theory on the finite abelian torus, Gauss's
two-square arithmetic, and Theorem A's axiality as the selection rule.

*Statement.* Every exact mode energy $F dot bar(F) = |F|^2$ of a class's
spectrum lies in the real subfield $bb(Q)(zeta_q + zeta_q^(-1))$. At $q = 8$:

+ The rational lines are the squares of integers divisible by $2^4$:
  $E = (16k)^2$ for $k = 1, ..., 6$, and the DC line is $m^2$ exactly.
+ The fine-structure lines come in Galois-conjugate pairs $a plus.minus b sqrt(2)$
  whose algebraic norms $a^2 - 2b^2$ are pure powers of two — elements of the
  Pell unit ladder of $bb(Z)[sqrt(2)]$, scaled by the 2-Sylow.

*Receipt.* Executed on all eleven classes; every energy verified to live in
the real subfield (the $e_2 = 0$, $e_3 = -e_1$ invariants asserted at
classification time), every rational line a square of the stated form.

*Engine.* Gauss's cyclotomic arithmetic; the Pell structure is
$bb(Z)[sqrt 2]$'s classical unit theory. *Mechanism of the pure-2 norms,
receipt-level:* the fine-structure pairs are Pell-ladder elements scaled by
powers of two — (768, 512) is $(3, 2) times 2^8$, and $(3, 2) = (1+sqrt 2)^2$
is a ladder member of norm $+1$; (512, 256) is $sqrt(2)(1+sqrt 2) times 2^8$,
the fundamental unit scaled by $sqrt(2)$, of norm $2$. A unit's norm is
$plus.minus 1$ and the scaling is a 2-power, so the norm is $plus.minus 2^n$
and an odd prime factor is arithmetically impossible. The ladder's own sign
pattern $-1, +1, -1, +1, ...$ alternates with the power's parity: odd
powers carry negative norm (the b-dominant, destructive half), even powers
positive (the a-dominant, constructive half). *Open:* the deeper why — the
spectrum's pairs choosing the ladder at all. The chain is classical
(Gauss, Lagrange); its appearance here is the measured fact.

*The degeneracy table* (the pile): class 0 carries one level, sixteenfold —
the noble gas; every class carries a unique DC, the populated 256/512 shells,
and its own singlet diagnostic lines; the fine-structure lines recur across
classes (1748.077 in four classes, 874.039 in five) — the same element in
different configurations.
