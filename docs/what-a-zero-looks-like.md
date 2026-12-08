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

[`circulation::AZeroIsACone<ORDER>`](../crates/maph/src/analysis/circulation.rs) holds the arithmetic:
doubling the distance doubles the height, and the wreaths equal the order.

## 🚫 what it is not

No torus. Nothing self-inverting, nothing needing a foreign axis. The local model is one linear
map, and its picture is a cone with a wreath -- which is a better description than most of what
gets published about it.

## 🕳️ zero and null are different objects

Three outcomes at a point, and only the middle one is a zero:

```text
  At::Some(n)   a value, and it is not zero
  At::Zero      a value, and it is zero            the cone, apex on the floor
  At::NoValue   no value here at all               the pole at s = 1
```

The distinction earns its keep because the **reciprocal swaps the two interesting cases**:

```text
  reciprocal( Zero )     =  NoValue         1/zeta has poles exactly at the zeros
  reciprocal( NoValue )  =  Zero            zeta has a zero at 1's image, 1/zeta has one at 1's pole
  reciprocal( Some(n) )  =  Some(1/n)
```

So "there are no zeros in this region" says nothing whatever about poles --
[`region::ZeroFree`](../crates/maph/src/analysis/region.rs) excludes one outcome of three, and the
classical zero-free region **contains** `s = 1`. Nobody thinks that is a counterexample. A reader
who conflates zero with no-value thinks the region has a hole in it; it has a pole in it, which is a
different thing.

And Rust made the same distinction, which is probably why it is easy to see: `0` is a value, `None`
is the absence of one. The type-level version of absence in this crate is
[`claims::False`](../crates/maph/src/logic/claims.rs) -- an **uninhabited** type, with no value to
write down, which is exactly what a false claim is. Whereas zero is inhabited and ordinary:
`SameNumber<0, 0>` has a witness like any other equality.

[`zero::At`](../crates/maph/src/number/zero.rs) holds it: three outcomes, a reciprocal that swaps two
of them, and `NoZerosAllowsPoles` for the region statement.

## 🪟 sliding a plane at the line

The question: bring a vertical slice towards `Re s = 1/2` from the right. What is the limit?

**The value.** `zeta` is analytic on the open strip (its only singularity is the pole at `s = 1`), so
for every fixed `t`,

```text
  lim over sigma down to 1/2 of  zeta(sigma + it)  =  zeta(1/2 + it)
```

and the same is true of every derivative. The critical line is not a wall, not a natural boundary,
and not a place where the function changes character -- it is simply where the zeros are conjectured
to sit. The functional equation makes the two sides *determine* each other rather than block each
other: `zeta(s) = chi(s) zeta(1 - s)`.

**So the approach buys nothing, and that is provable in one line of arithmetic.** A limit can be zero
while every sample is not:

```text
  samples   1/1, 1/2, 1/3, ...      never zero
  limit     0                        zero
```

Being nonzero at every sample says nothing about the boundary value, and being zero at the boundary
says nothing about the samples. Approaching from either side therefore cannot detect a zero that sits
*on* the line -- [`zero::LimitIsNotASample`](../crates/maph/src/number/zero.rs) is that observation as
a claim, checked by comparing numerators and denominators.

Two honest riders:

- **uniformly in `t` there is no limit at all.** `zeta(1/2 + it)` is unbounded as `t` grows, so the
  pointwise statement is the only one available, and it says nothing uniform.
- **the Dirichlet series is the side that fails.** At `sigma <= 1` the series diverges; the *function*
  has a limit at the line and the *series* has none. Anything that needs the series has already
  stopped before the plane arrives.

Which leaves the content where it was: not in the value at the line, and not in an approach to it, but
in the line itself and in the slopes along it.

