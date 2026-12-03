"""float64 zeta and the palette, shared by the bake and the ground plane.

zeta() reflects below Re(s) = 1/2, so it is the version that can colour the
left half-plane. alternating_zeta() is the independent check: it uses no
reflection at all, and it is what any new colouring gets audited against.
"""

import math
import numpy as np

_LANCZOS = [0.99999999999980993, 676.5203681218851, -1259.1392167224028,
            771.32342877765313, -176.61502916214059, 12.507343278686905,
            -0.13857109526572012, 9.9843695780195716e-6, 1.5056327351493116e-7]


def em(sigma, t, terms=200):
    s = sigma + 1j * t
    acc = np.zeros_like(s)
    for n in range(1, terms):   # sum to N-1, then correct at N
        acc += np.exp(-s * math.log(n))
    N = float(terms)
    ns = np.exp(-s * math.log(N))
    one = acc + ns * N / (s - 1) + ns / 2 + s / 12 * ns / N
    p = s * (s + 1) * (s + 2)
    q = p * (s + 3) * (s + 4)
    return one - p / 720 * ns / N**3 + q / 30240 * ns / N**5


def gamma(z):
    out = np.zeros_like(z)
    hi = np.real(z) >= 0.5
    if hi.any():
        zz = z[hi] - 1
        x = np.full(zz.shape, _LANCZOS[0], dtype=complex)
        for i in range(1, 9):
            x += _LANCZOS[i] / (zz + i)
        tt = zz + 7.5
        out[hi] = np.sqrt(2 * math.pi) * tt**(zz + 0.5) * np.exp(-tt) * x
    lo = ~hi
    if lo.any():
        out[lo] = math.pi / (np.sin(math.pi * z[lo]) * gamma(1 - z[lo]))
    return out


def zeta(sigma, t, terms=200):
    shape = np.broadcast(np.asarray(sigma), np.asarray(t)).shape
    sig, tv = np.broadcast_arrays(np.atleast_1d(np.asarray(sigma, float)),
                                  np.atleast_1d(np.asarray(t, float)))
    out = em(sig, tv, terms)
    low = sig < 0.5
    if low.any():
        s = sig[low] + 1j * tv[low]
        chi = math.pi**(s - 0.5) * gamma((1 - s) / 2) / gamma(s / 2)
        out[low] = chi * em(1 - sig[low], -tv[low], terms)
    return out.reshape(shape)


def alternating_zeta(sigma, t, n=160):
    s = complex(sigma, t)
    a = [k**(-s) for k in range(1, n + 1)]
    total, w = 0j, 0.5
    for _ in range(len(a) - 1):
        total += w * a[0]
        a = [a[i] - a[i + 1] for i in range(len(a) - 1)]
        w *= 0.5
    return total / (1 - 2**(1 - s))


def hsv(h, s, v):
    i = (np.floor(h * 6) % 6).astype(int)
    f = h * 6 - np.floor(h * 6)
    p, q, u = v * (1 - s), v * (1 - f * s), v * (1 - (1 - f) * s)
    r = np.select([i == 0, i == 1, i == 2, i == 3, i == 4], [v, q, p, p, u], v)
    g = np.select([i == 0, i == 1, i == 2, i == 3, i == 4], [u, v, v, q, p], p)
    b = np.select([i == 0, i == 1, i == 2, i == 3, i == 4], [p, p, u, v, v], q)
    return np.stack([r, g, b], axis=-1)


def colours(grid_s, grid_t, hue_shift=0.32, drift=0.02):
    """The same palette the node graph builds, so ground and surface agree."""
    z = zeta(grid_s, grid_t)
    mag = np.abs(z)
    phase = np.angle(z)
    hue = phase / (2 * math.pi) + 0.5 + drift * grid_t + hue_shift
    hue = hue - np.floor(hue)
    ring = 0.82 + 0.18 * np.cos(2 * math.pi * np.log(mag + 1e-12) * 1.5)
    return mag, hsv(hue, 0.86, ring)
