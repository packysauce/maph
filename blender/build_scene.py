"""Build the flyable Riemann landscape.

Run:  blender -b --factory-startup -P blender/build_scene.py

The arithmetic happens here, in float64 numpy, and is checked against the
alternating series before anything is baked. Blender only ever sees two
textures and a displaced grid, which is what keeps the viewport on the GPU.
"""

import bpy
import math
import os
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
TEX = os.path.join(HERE, "textures")
BLEND = os.path.join(HERE, "riemann.blend")

SIGMA = (-2.5, 1.5)
T_RANGE = (-60.0, 60.0)
NX, NY = 768, 1536
T_SCALE = 0.12          # world y per unit of t
HEIGHT = 1.15           # world z per unit of log(1 + |zeta|)
HMAX = 2.6              # the pole at s = 1 is clipped, not hidden
TERMS = 200             # honest to |t| ~ 250; the window stops at 60


def em(sigma, t, terms=TERMS):
    """Euler-Maclaurin, vectorised over the grid."""
    s = sigma + 1j * t
    acc = np.zeros_like(s)
    for n in range(1, terms):
        acc += np.exp(-s * math.log(n))
    N = float(terms)
    ns = np.exp(-s * math.log(N))
    one = acc + ns * N / (s - 1) + ns / 2 + s / 12 * ns / N
    p = s * (s + 1) * (s + 2)
    q = p * (s + 3) * (s + 4)
    return one - p / 720 * ns / N**3 + q / 30240 * ns / N**5


_LANCZOS = [0.99999999999980993, 676.5203681218851, -1259.1392167224028,
            771.32342877765313, -176.61502916214059, 12.507343278686905,
            -0.13857109526572012, 9.9843695780195716e-6, 1.5056327351493116e-7]


def gamma(z):
    """Lanczos g=7, complex, vectorised."""
    out = np.zeros_like(z)
    hi = np.real(z) >= 0.5
    if hi.any():
        zz = z[hi] - 1
        x = np.full(zz.shape, _LANCZOS[0], dtype=complex)
        for i in range(1, 9):
            x += _LANCZOS[i] / (zz + i)
        t = zz + 7.5
        out[hi] = np.sqrt(2 * math.pi) * t**(zz + 0.5) * np.exp(-t) * x
    lo = ~hi
    if lo.any():
        out[lo] = math.pi / (np.sin(math.pi * z[lo]) * gamma(1 - z[lo]))
    return out


def zeta(sigma, t):
    """The functional equation carries the left half across the axis."""
    shape = np.broadcast(np.asarray(sigma), np.asarray(t)).shape
    sig, tv = np.broadcast_arrays(np.atleast_1d(np.asarray(sigma, float)),
                                  np.atleast_1d(np.asarray(t, float)))
    out = em(sig, tv)
    low = sig < 0.5
    if low.any():
        s = sig[low] + 1j * tv[low]
        chi = math.pi**(s - 0.5) * gamma((1 - s) / 2) / gamma(s / 2)
        out[low] = chi * em(1 - sig[low], -tv[low])
    return out.reshape(shape)


def alternating_zeta(sigma, t, n=160):
    """Independent oracle: eta(s)/(1 - 2^(1-s)) by Euler acceleration."""
    s = complex(sigma, t)
    a = [n**(-s) for n in range(1, n + 1)]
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


def bake():
    sigma = np.linspace(*SIGMA, NX)
    t = np.linspace(*T_RANGE, NY)
    grid_s, grid_t = np.meshgrid(sigma, t)

    z = zeta(grid_s, grid_t)
    mag = np.abs(z)
    phase = np.angle(z)

    print("@@CHECK@@ zeta(2) =", abs(zeta(np.array(2.0), np.array(0.0))),
          " (pi^2/6 =", math.pi**2 / 6, ")")
    print("@@CHECK@@ |zeta(1/2)| =", abs(zeta(np.array(0.5), np.array(0.0))),
          " (1.4603545088)")
    for (sg, tv) in [(0.5, 14.134725), (0.01, 2.0), (0.76, 2.17), (-1.5, 30.0)]:
        mine = abs(zeta(np.array(sg), np.array(tv)))
        oracle = abs(alternating_zeta(sg, tv)) if sg > 0 else float("nan")
        print("@@CHECK@@ sigma=%.3f t=%7.3f  ours=%.6f  alternating=%.6f" % (sg, tv, mine, oracle))

    h = np.minimum(np.log1p(mag), HMAX) / HMAX          # 0..1 for the displace modifier
    hue = phase / (2 * math.pi) + 0.5
    ring = 0.82 + 0.18 * np.cos(2 * math.pi * np.log(mag + 1e-12) * 1.5)
    col = hsv(hue, 0.86, ring)

    ridge = np.clip(1 - np.abs(grid_s - 0.5) / 0.045, 0, 1)[..., None] * 0.55
    col = col * (1 - ridge) + np.array([1.0, 0.96, 0.84]) * ridge

    # A graticule: sigma every 1, t every 20, dark but not black.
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
    path = os.path.join(TEX, name + ".exr")
    img.filepath_raw = path
    img.file_format = "OPEN_EXR"
    img.save()
    return img, path


def build_mesh(h):
    """Geometry from the baked height field: no texture in the geometry path."""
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
    count = len(quads)
    me.loops.add(count * 4)
    me.loops.foreach_set("vertex_index", quads.ravel().astype(np.int32))
    me.polygons.add(count)
    me.polygons.foreach_set("loop_start", np.arange(0, count * 4, 4, dtype=np.int32))
    me.update()
    me.validate(verbose=False)

    uv = me.uv_layers.new(name="UVMap")
    u = np.tile(np.linspace(0, 1, NX), NY)
    v = np.repeat(np.linspace(0, 1, NY), NX)
    loop_uv = np.stack([u[quads.ravel()], v[quads.ravel()]], axis=1).astype(np.float32)
    uv.data.foreach_set("uv", loop_uv.ravel())

    ob = bpy.data.objects.new("ZetaSurface", me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def labels():
    """World-anchored ticks, so a flying camera can still say where it is."""
    def put(body, x, y, z=0.12):
        curve = bpy.data.curves.new("tick", type="FONT")
        curve.body = body
        curve.size = 0.55
        curve.align_x = "CENTER"
        ob = bpy.data.objects.new("tick_" + body, curve)
        ob.location = (x, y, z)
        mat = bpy.data.materials.get("Tick")
        if mat is None:
            mat = bpy.data.materials.new("Tick")
            mat.use_nodes = True
            em = mat.node_tree.nodes.new("ShaderNodeEmission")
            em.inputs[0].default_value = (0.85, 0.9, 1.0, 1)
            em.inputs[1].default_value = 1.6
            out = next(n for n in mat.node_tree.nodes if n.type == "OUTPUT_MATERIAL")
            mat.node_tree.links.new(em.outputs[0], out.inputs["Surface"])
        ob.data.materials.append(mat)
        bpy.context.scene.collection.objects.link(ob)

    edge_y = T_RANGE[0] * T_SCALE - 0.9
    for sig in (-2, -1, 0, 1):
        put(str(sig), sig, edge_y)
    put("1/2", 0.5, edge_y)
    edge_x = SIGMA[0] - 1.1
    for tv in (-60, -40, -20, 0, 20, 40, 60):
        put(str(tv), edge_x, tv * T_SCALE)
    put("sigma", 0.5, edge_y - 1.4)
    put("t", edge_x, T_RANGE[1] * T_SCALE + 1.4)


def main():
    os.makedirs(TEX, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene

    h, col = bake()
    img_c, _ = write_exr("zeta_colour", np.power(col, 2.2))   # linear, for Base Color

    ob = build_mesh(h)
    co = np.empty(len(ob.data.vertices) * 3, dtype=np.float32)
    ob.data.vertices.foreach_get("co", co)
    zs = co.reshape(-1, 3)[:, 2]
    print("@@MESH@@ verts=%d polys=%d dims=%s z=%.3f..%.3f" % (
        len(ob.data.vertices), len(ob.data.polygons),
        tuple(round(d, 1) for d in ob.dimensions), zs.min(), zs.max()))

    mat = bpy.data.materials.new("ZetaColour")
    nt = mat.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    img_node = nt.nodes.new("ShaderNodeTexImage")
    img_node.image = img_c
    img_node.interpolation = "Cubic"
    nt.links.new(img_node.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.62
    bsdf.inputs["Specular IOR Level"].default_value = 0.25
    emit = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(img_node.outputs["Color"], emit.inputs["Color"])
    emit.inputs["Strength"].default_value = 0.45
    mix = nt.nodes.new("ShaderNodeAddShader")
    out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
    nt.links.new(bsdf.outputs["BSDF"], mix.inputs[0])
    nt.links.new(emit.outputs["Emission"], mix.inputs[1])
    nt.links.new(mix.outputs["Shader"], out.inputs["Surface"])
    ob.data.materials.append(mat)
    for p in ob.data.polygons:
        p.use_smooth = True

    sun = bpy.data.objects.new("Sun", bpy.data.lights.new("Sun", "SUN"))
    sun.data.energy = 3.0
    sun.data.angle = math.radians(6)
    sun.rotation_euler = (math.radians(52), math.radians(8), math.radians(35))
    scene.collection.objects.link(sun)

    world = bpy.data.worlds.new("Night")
    world.use_nodes = True
    bg = world.node_tree.nodes["Background"]
    bg.inputs[0].default_value = (0.02, 0.03, 0.06, 1)
    bg.inputs[1].default_value = 1.0
    scene.world = world

    cam_data = bpy.data.cameras.new("Camera")
    cam_data.lens = 35
    cam = bpy.data.objects.new("Camera", cam_data)
    cam.location = (10.5, -17.0, 11.5)
    from mathutils import Vector
    direction = Vector((-0.4, 2.0, 0.6)) - Vector(cam.location)
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(cam)
    scene.camera = cam

    labels()

    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = 1600
    scene.render.resolution_y = 900
    scene.eevee.taa_render_samples = 32
    scene.view_settings.view_transform = "Standard"

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=BLEND)
    print("@@SAVED@@", BLEND, os.path.getsize(BLEND))

    scene.render.filepath = os.path.join(HERE, "preview.png")
    bpy.ops.render.render(write_still=True)
    print("@@RENDER@@", scene.render.filepath)


main()
