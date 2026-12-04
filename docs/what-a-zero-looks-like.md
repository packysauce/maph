# 🔻 what a zero looks like

Two pictures, and the shape they agree on.

## 🎨 the flat picture

`web/domain-coloring.html` — hue is the argument, the rings are `|zeta|` halving. A zero shows up
as a **pinwheel**: the colours go round once and meet themselves. That is the wreath.

## ⛰️ the tall picture

`web/zeta-landscape.html` — height is `log(1 + |zeta|)`, hue is still the argument, and the bright
ridge is `Re(s) = 1/2`. Along the ridge the surface dives to the floor at each zero: a row of
notches, each one a valley with a wreath down inside it.

## 🔻 the shape they agree on

Near a zero `rho`, `zeta(s) = c (s - rho) + ...` where `c = zeta'(rho)`. So

```text
  |zeta(rho + w)| = |c| * |w| + smaller      height proportional to distance
  arg zeta        = angle of w               one wreath per lap
```

Height proportional to distance is a **cone**: straight sides, point on the floor, pointy side
down. Not a bowl (`r^2`) and not a funnel (`log r`) -- a cone, and the sides look soft in the
landscape only because the plot uses `log(1 + |zeta|)` to keep the pole at `s = 1` on screen.

- **the slope is `|zeta'(rho)|`** -- how steep the cone is has nothing to do with the hypothesis.
- **the wreaths are the order** -- a simple zero has one, a double zero has two and a steeper cone.
- **the twins**: a zero off the line brings a second cone at `1 - conj(rho)`, mirrored across the
  ridge. Two cones and a saddle between them, instead of one. The hypothesis says the second cone
  never appears.

[`circulation::AZeroIsACone<ORDER>`](../crates/proofcarry/src/circulation.rs) holds the arithmetic:
doubling the distance doubles the height, and the wreaths equal the order.

## 🚫 what it is not

No torus. Nothing self-inverting, nothing needing a foreign axis. The local model is one linear
map, and its picture is a cone with a wreath -- which is a better description than most of what
gets published about it.
