"""Zeta in polar coordinates, as a volume.

Run:  blender -b --factory-startup -P blender/build_polar.py -- [--radius 30] [--samples 448] [--out FILE]

The sheet in `build_sheet.py` is Cartesian: sigma across, t up. This is the same field with the origin moved to
**s = 1/2**, sampled on the disc `s = 1/2 + r e^(i theta)`, and written as an OpenVDB the plugin imports.

What that buys, and it is the reason to have both: the coordinates become visible. The critical line is the
vertical diameter through the centre, the real axis is the horizontal one (where zeta is real, so the phase jumps
between 0 and pi, and the seam is a fact about the function rather than a rendering artefact), and the pole at
s = 1 is a small ring at radius exactly 1/2.

Fidelity, measured rather than assumed, because a bake is a sampling and it is fair to ask what it costs:

* the zeros are spaced by `dt = 2 pi / log(t / 2 pi)`, about 3.2 units at t = 45;
* at `--samples 448` over radius 30 the step is `60 / 448 = 0.134`, so **24 samples between neighbouring zeros**
  and about 12 across the 2 pi phase wind around one zero;
* the value stored is `float32` per voxel and `arg zeta` is what is stored, not a colour, so the 7-stop ramp and
  every view-dependent term still run per sample at render time. What a bake costs is resolution; what it must not
  cost is the colour, and it does not.

The height axis is `log(1 + |zeta|)` clamped at `HMAX`, and the density is a **Gaussian** in the distance to that
surface -- `exp(-((z - h) / w)^2)` -- not the exponential the sheet started with. An exponential is a knife edge
and renders each zero as a spike; the Gaussian is the rounded bump the picture is supposed to be.
"""

import argparse
import os
import sys
import time

import bpy
import numpy as np
import openvdb

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import zeta_ref  # noqa: E402

HMAX = 2.6      # the height clamp the sheet uses, so the two agree on where the surface tops out
SHELL_WIDTH = 0.22
HEIGHT_SAMPLES = 96


def parse():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    radius, samples, out = 30.0, 448, os.path.join(HERE, "textures", "zeta_polar.vdb")
    for flag, cast in (("--radius", float), ("--samples", int), ("--out", str)):
        if flag in argv:
            value = argv[argv.index(flag) + 1]
            if flag == "--radius":
                radius = cast(value)
            elif flag == "--samples":
                samples = cast(value)
            else:
                out = value
    return radius, samples, out


def main():
    radius, samples, out = parse()
    started = time.time()

    axis = np.linspace(-radius, radius, samples)
    gx, gy = np.meshgrid(axis, axis, indexing="ij")
    inside = (gx * gx + gy * gy) <= radius * radius

    # the whole point: the origin of this chart is s = 1/2
    values = zeta_ref.zeta(0.5 + gx, gy)
    magnitude = np.abs(np.where(inside, values, 1.0))
    height = np.minimum(np.log1p(magnitude), HMAX) / HMAX
    hue = (np.angle(values) / (2 * np.pi) + 0.5) % 1.0

    k = np.arange(HEIGHT_SAMPLES)[None, None, :] / (HEIGHT_SAMPLES - 1)
    density = np.exp(-(((k - height[..., None]) / SHELL_WIDTH) ** 2)) * inside[..., None]
    print(
        "@@BAKE@@ %d samples in %.1fs; |zeta| %.3f..%.3g"
        % (int(inside.sum()), time.time() - started, magnitude[inside].min(), magnitude.max())
    )

    grids = []
    for name, array, tolerance in (
        ("density", density.astype(np.float32), 0.004),
        ("phase", np.broadcast_to(hue[:, :, None], (samples, samples, HEIGHT_SAMPLES)).astype(np.float32), 0.0005),
    ):
        grid = openvdb.FloatGrid()
        grid.name = name
        grid.background = 0.0
        grid.copyFromArray(np.ascontiguousarray(array), tolerance=tolerance)
        grids.append(grid)

    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    openvdb.write(out, grids, {"creator": "maph polar"})
    print(
        "@@WROTE@@ %s (%.1f MiB), %d active voxels, step %.3f, %.0f samples between zeros"
        % (out, os.path.getsize(out) / 1e6, grids[0].activeVoxelCount(), 2 * radius / samples,
           (2 * np.pi / np.log(45 / (2 * np.pi))) / (2 * radius / samples))
    )


main()
