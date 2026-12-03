"""Bake the Riemann landscape into a mesh, in float64.

Run:  blender -b --factory-startup -P blender/build_scene.py

This is the reference bake: the same surface the node graph computes, but
transcribed in numpy so it can be checked against the alternating series
before a single vertex is written. The graph version is the live one.
"""

import bpy
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import zeta_ref  # noqa: E402

BLEND = os.path.join(HERE, "riemann.blend")
TEX = os.path.join(HERE, "textures")

SIGMA = (-2.5, 1.5)
T_RANGE = (-60.0, 60.0)
NX, NY = 768, 1536
T_SCALE = 0.12
HEIGHT = 1.15
HMAX = 2.6
TERMS = 200


def bake():
    sigma = np.linspace(*SIGMA, NX)
    t = np.linspace(*T_RANGE, NY)
    grid_s, grid_t = np.meshgrid(sigma, t)

    print("@@CHECK@@ zeta(2) =", abs(zeta_ref.zeta(np.array(2.0), np.array(0.0))),
          " (pi^2/6 =", math.pi**2 / 6, ")")
    print("@@CHECK@@ |zeta(1/2)| =", abs(zeta_ref.zeta(np.array(0.5), np.array(0.0))),
          " (1.4603545088)")
    for (sg, tv) in [(0.5, 14.134725), (0.01, 2.0), (0.76, 2.17)]:
        mine = abs(zeta_ref.zeta(np.array(sg), np.array(tv)))
        oracle = abs(zeta_ref.alternating_zeta(sg, tv))
        print("@@CHECK@@ sigma=%.3f t=%7.3f  ours=%.6f  alternating=%.6f" % (sg, tv, mine, oracle))

    mag, col = zeta_ref.colours(grid_s, grid_t, hue_shift=0.32, drift=0.0)
    h = np.minimum(np.log1p(mag), HMAX) / HMAX

    ridge = np.clip(1 - np.abs(grid_s - 0.5) / 0.045, 0, 1)[..., None] * 0.55
    col = col * (1 - ridge) + np.array([1.0, 0.96, 0.84]) * ridge

    ds = np.abs(((grid_s / 1.0 + 0.5) % 1) - 0.5) * 1.0
    dt = np.abs(((grid_t / 20.0 + 0.5) % 1) - 0.5) * 20.0
    line = np.maximum(np.clip(1 - ds / 0.012, 0, 1), np.clip(1 - dt / 0.16, 0, 1))[..., None]
    col = col * (1 - line * 0.12) + np.array([0.02, 0.03, 0.05]) * line * 0.12
    return h, col


def write_exr(name, rgb):
    img = bpy.data.images.new(name, NX, NY, alpha=False, float_buffer=True)
    img.colorspace_settings.name = "Non-Color"
    flat = np.concatenate([rgb, np.ones((NY, NX, 1))], axis=2).astype(np.float32)
    img.pixels.foreach_set(flat.ravel())
    img.filepath_raw = os.path.join(TEX, name + ".exr")
    img.file_format = "OPEN_EXR"
    img.save()
    return img


def build_mesh(h):
    x = np.linspace(*SIGMA, NX)
    y = np.linspace(*T_RANGE, NY) * T_SCALE
    co = np.zeros((NY * NX, 3), dtype=np.float32)
    co[:, 0] = np.tile(x, NY)
    co[:, 1] = np.repeat(y, NX)
    co[:, 2] = (h * HMAX * HEIGHT).ravel()

    me = bpy.data.meshes.new("ZetaSurface")
    me.vertices.add(len(co))
    me.vertices.foreach_set("co", co.ravel())
    idx = np.arange(NX * NY).reshape(NY, NX)
    quads = np.stack([idx[:-1, :-1].ravel(), idx[:-1, 1:].ravel(),
                      idx[1:, 1:].ravel(), idx[1:, :-1].ravel()], axis=1)
    n = len(quads)
    me.loops.add(n * 4)
    me.loops.foreach_set("vertex_index", quads.ravel().astype(np.int32))
    me.polygons.add(n)
    me.polygons.foreach_set("loop_start", np.arange(0, n * 4, 4, dtype=np.int32))
    me.update()

    uv = me.uv_layers.new(name="UVMap")
    u = np.tile(np.linspace(0, 1, NX), NY)
    v = np.repeat(np.linspace(0, 1, NY), NX)
    uv.data.foreach_set("uv", np.stack([u[quads.ravel()], v[quads.ravel()]], axis=1).ravel().astype(np.float32))

    ob = bpy.data.objects.new("ZetaSurface", me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def main():
    os.makedirs(TEX, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene

    h, col = bake()
    write_exr("zeta_colour", np.power(col, 2.2))
    ob = build_mesh(h)
    print("@@MESH@@ verts=%d polys=%d dims=%s" % (
        len(ob.data.vertices), len(ob.data.polygons),
        tuple(round(d, 1) for d in ob.dimensions)))

    mat = bpy.data.materials.new("ZetaColour")
    nt = mat.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    img_node = nt.nodes.new("ShaderNodeTexImage")
    img_node.image = bpy.data.images["zeta_colour"]
    nt.links.new(img_node.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.62
    ob.data.materials.append(mat)
    for p in ob.data.polygons:
        p.use_smooth = True

    sun = bpy.data.objects.new("Sun", bpy.data.lights.new("Sun", "SUN"))
    sun.data.energy = 2.0
    sun.rotation_euler = (math.radians(52), math.radians(8), math.radians(35))
    scene.collection.objects.link(sun)
    world = bpy.data.worlds.new("Night")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.02, 0.03, 0.06, 1)
    scene.world = world

    cd = bpy.data.cameras.new("Camera")
    cd.lens = 35
    cam = bpy.data.objects.new("Camera", cd)
    cam.location = (10.5, -17.0, 11.5)
    from mathutils import Vector
    cam.rotation_euler = (Vector((-0.4, 2.0, 0.6)) - Vector(cam.location)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(cam)
    scene.camera = cam

    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x, scene.render.resolution_y = 1600, 900
    scene.eevee.taa_render_samples = 32
    scene.view_settings.view_transform = "Standard"

    bpy.ops.wm.save_as_mainfile(filepath=BLEND)
    print("@@SAVED@@", BLEND)
    scene.render.filepath = os.path.join(HERE, "preview_bake.png")
    bpy.ops.render.render(write_still=True)
    print("@@RENDER@@", scene.render.filepath)


main()
