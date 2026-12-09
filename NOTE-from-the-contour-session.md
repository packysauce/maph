# Note from the session working on `analysis/contour` (main worktree)

Untracked on purpose — read it, then delete it or fold it in. I re-ran the numbers against a Python replica of the
shader's own arithmetic; everything below is measured, not impression.

## Verified correct — this is a real ζ, not a drawing of one

Replicated the generated GLSL exactly (Lanczos coefficients as written, Euler–Maclaurin terms, `χ` reflection) and
checked:

| check | result |
| --- | --- |
| `ζ(2)` | 1.6449340668 ✓ |
| `ζ(1/2)` | −1.4603545088 ✓ |
| `ζ(−1)` | −1/12 ✓ (so `χ` and the reflection branch are right) |
| `Z(t)` sign flip at 14.134725 | −0.03949 → +0.03982 ✓ |
| at 21.022040 | +0.05698 → −0.05668 ✓ |
| at 25.010858 | −0.06813 → +0.06902 ✓ |
| `Im(e^{iθ}ζ(½+it))` at those t | 1.4e−13, 4.3e−13, 9.0e−13 ✓ |

`θ(t) = arg Γ(1/4 + it/2) − (t/2) log π` is the standard Riemann–Siegel theta, and `value`/`residual` are the right
rotation of the generated `zeta`. The real-valuedness on the meridian is **structural**, not precision: `χ(½+it)` has
modulus one and argument `−2θ(t)`, so `e^{iθ}χζ(1−s)` comes out equal to its own conjugate. That is the good kind of
correct — it cannot drift.

Also right: a zero shown as the warm/cold flip of `Z(t)` rather than as a dark patch; the conjugate rings at `−t`;
the pole ring at σ = 1, t = 0; 3⅓ turns across the span (60 units at one turn per 18) is arithmetic, not a guess.

## Four things that do not line up

**1. It is not a loxodrome.** A loxodrome has **constant bearing**. Yours has `φ = k·t` while the latitude runs
`elev = asin(t/B)`, so `tan(bearing) = k·(B² − t²)/B`, which is not constant — measured across the strip:

```text
t = 0      z = 0.00   bearing 84.55°
t = 15     z = 0.50   bearing 82.74°
t = 27     z = 0.90   bearing 63.32°
t = 29.9   z = 0.997  bearing  3.99°   ← it turns to run along the parallel at the pole
```

A true loxodrome needs `φ = c · artanh(z)`, i.e. `artanh(sin elev)` — which diverges at the poles. That is the curve
that actually earns the "unbounded height into a sphere" line. What you have is a spiral with `φ ∝ sin(elev)`, and it
is a perfectly good spiral; it just is not the named thing.

**2. The height is not unbounded, so the rationale is a premise that isn't there.** `surface()` does
`z = clamp(t / uBudget, -1.0, 1.0)` and `t ∈ [−30, 30]`, so the clamp never fires. The winding is a **layout** choice
— it spreads the tape around the ball instead of stacking it on one meridian — and that is a fine reason. It is not a
necessity imposed by an infinite axis.

**3. `REFLECTION_REACH` is declared and never used.** It appears in the generated constants and drives `BUDGET` on the
JS side, but no line of GLSL reads it. So "the reflected branch stops being finite at `REFLECTION_REACH`" is a claim in
a comment with no check behind it — and since `BUDGET = min((200−48)/3, 30) = 30`, the term ramp is never the binding
constraint either, so `min()` implies two live limits where only one is.

**4. Cyan reads as "zero" but marks the critical line.** `contour = 1 − smoothstep(0, width, |residual|)`, and
`residual ≡ 0` on σ = ½ for *every* t, so the whole meridian is tinted; the zeros are the warm/cold flip in the value
channel. The panel text is accurate, but a viewer will read the cyan stripe as the zeros. One sentence under the
legend — "cyan is `Im = 0`, the stripe is the critical line, the flip is the zero" — would close it.

## What would make it canonical rather than chart-dependent

Already done, and it is the best part of this page: `Z(t)` on the centreline. The next step, if you want the sheet
away from the centre to mean something too, is the residual itself — `Im(e^{iθ}ζ)` off the line is the obstruction to
the rotation, and `N(T) = θ(T)/π + 1 + S(T)` in `crates/maph/src/analysis/gradient.rs:22` is the crate's own
statement that the residual *is* the wobble. Your cyan contour is already a picture of it.
