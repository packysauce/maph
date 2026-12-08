"""Zeta in polar coordinates, as a volume -- through the plugin.

Run:  blender -b --factory-startup -P blender/build_polar.py -- [--radius 30] [--samples 448] [--out FILE]

The maths lives in the **maph extension**, not here: this enables the addon and calls `bake_polar` from it, the same
function the `maph.portal` operator calls when its Polar box is ticked. Duplicating the bake in a script is how a
picture and its button drift apart.

What the polar chart buys, and it is the reason to have both this and the Cartesian sheet: the **coordinates become
visible**. The origin is `s = 1/2`, so the critical line is the vertical diameter through the middle, the real axis
is the horizontal one (zeta is real there, so the phase jumps between 0 and pi -- that seam is a fact about the
function, not an artefact), and the pole at `s = 1` is a ring at radius exactly `1/2`.

`--radius` must beat the first zero's height of 14.13, or the disc contains no zeros and the picture is only the
oscillation near the pole. The default 30 holds about a dozen.

One thing to know before running this in a GUI: a VDB volume on the Metal device took Blender 5.3 down twice with
`BUG IN CLIENT OF LIBMALLOC: memory corruption of free block` -- heap corruption inside Cycles, so nothing in Python
catches it. Headless, the same file renders. Bake and render with `blender -b`; open the result afterwards.
"""

import os
import sys

import bpy


def parse():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    radius, samples = 30.0, 448
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "textures", "zeta_polar.vdb")
    if "--radius" in argv:
        radius = float(argv[argv.index("--radius") + 1])
    if "--samples" in argv:
        samples = int(argv[argv.index("--samples") + 1])
    if "--out" in argv:
        out = argv[argv.index("--out") + 1]
    return radius, samples, out


def main():
    radius, samples, out = parse()
    os.environ.setdefault("MAPH_ROOT", os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    bpy.ops.preferences.addon_enable(module="bl_ext.user_default.maph")
    import bl_ext.user_default.maph as plugin

    print("@@BAKE@@", plugin.bake_polar(out, radius=radius, samples=samples))
    print("@@WROTE@@", out)


main()
