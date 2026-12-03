"""Build the Riemann landscape out of geometry nodes.

Run:  blender -b --factory-startup -P blender/build_nodes.py

Every vertex reads its own (sigma, t) out of its position and evaluates
zeta there, in the graph. Nothing is baked, nothing is textured, and no
value is smuggled in from outside: the height of a point is a node output.

Euler-Maclaurin is good for Re(s) > 0, so the window stops at sigma = 0.02
and the chi reflection -- and the gamma function with it -- never appears.
"""

import bpy
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)   # so the bake can import zeta_ref
BLEND = os.path.join(HERE, "riemann_nodes.blend")

TERMS = 64
GRID_X, GRID_Y = 160, 320
SIGMA = (0.02, 1.8)
T_RANGE = (-60.0, 60.0)
T_SCALE = 0.12
HEIGHT = 1.15
HMAX = 2.6


def build():
    ng = bpy.data.node_groups.new("RiemannZeta", "GeometryNodeTree")
    ng.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    ng.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")

    def exposed(name, kind, default, lo=None, hi=None):
        s = ng.interface.new_socket(name, in_out="INPUT", socket_type=kind)
        s.default_value = default
        if lo is not None:
            s.min_value = lo
        if hi is not None:
            s.max_value = hi
        return s

    f_t_scale = exposed("T Scale", "NodeSocketFloat", T_SCALE, 0.01, 1.0)
    f_height = exposed("Height", "NodeSocketFloat", HEIGHT, 0.0, 10.0)
    f_hmax = exposed("Max Height", "NodeSocketFloat", HMAX, 0.1, 20.0)
    f_hue = exposed("Hue Shift", "NodeSocketFloat", 0.32, 0.0, 1.0)

    nodes, links = ng.nodes, ng.links
    gin = nodes.new("NodeGroupInput")
    gout = nodes.new("NodeGroupOutput")
    gin.location = (-1400, 0)

    def feed(sock, value):
        if isinstance(value, (int, float)):
            sock.default_value = value
        else:
            links.new(value, sock)

    def mn(op, a=None, b=None, c=None, loc=None):
        n = nodes.new("ShaderNodeMath")
        n.operation = op
        if loc:
            n.location = loc
        for i, v in enumerate((a, b, c)):
            if v is not None:
                feed(n.inputs[i], v)
        return n.outputs[0]

    def ln_(x, loc=None):
        # Blender's LOGARITHM takes a base and defaults it to 0.5; log(n) would
        # silently be -log2(n), which flips both the sign and the scale.
        return mn("LOGARITHM", x, 2.718281828459045, loc=loc)

    def cmul(a, b, loc):
        re = mn("SUBTRACT", mn("MULTIPLY", a[0], b[0], loc=loc),
                  mn("MULTIPLY", a[1], b[1]), loc=loc)
        im = mn("ADD", mn("MULTIPLY", a[0], b[1], loc=loc),
                  mn("MULTIPLY", a[1], b[0]), loc=loc)
        return (re, im)

    def cdiv(a, b, loc):
        d = mn("ADD", mn("MULTIPLY", b[0], b[0], loc=loc),
                 mn("MULTIPLY", b[1], b[1]), loc=loc)
        re = mn("DIVIDE", mn("ADD", mn("MULTIPLY", a[0], b[0], loc=loc),
                                 mn("MULTIPLY", a[1], b[1], loc=loc)), d, loc=loc)
        im = mn("DIVIDE", mn("SUBTRACT", mn("MULTIPLY", a[1], b[0], loc=loc),
                                  mn("MULTIPLY", a[0], b[1], loc=loc)), d, loc=loc)
        return (re, im)

    def cadd(a, b, loc):
        return (mn("ADD", a[0], b[0], loc=loc), mn("ADD", a[1], b[1], loc=loc))

    # ---- where am I? -------------------------------------------------------
    pos = nodes.new("GeometryNodeInputPosition")
    pos.location = (-1400, 400)
    sep = nodes.new("ShaderNodeSeparateXYZ")
    sep.location = (-1200, 400)
    links.new(pos.outputs[0], sep.inputs[0])

    centre_s = (SIGMA[0] + SIGMA[1]) / 2
    sigma = mn("ADD", sep.outputs[0], centre_s, loc=(-1000, 420))
    t = mn("DIVIDE", sep.outputs[1],
             gin.outputs["T Scale"], loc=(-1000, 300))

    # ---- sum over n: each term is its own rung of the graph -----------------
    sum_re = mn("ADD", 0.0, 0.0, loc=(-1000, 120))
    sum_im = mn("ADD", 0.0, 0.0, loc=(-1000, 20))

    for n in range(1, TERMS):   # sum to N-1, then correct at N
        x, y = -900 + n * 26, 120 - (n % 2) * 90
        ln = ln_(float(n), loc=(x, y + 200))
        mag = mn("EXPONENT", mn("MULTIPLY", sigma, mn("MULTIPLY", ln, -1.0)), loc=(x, y + 120))
        ang = mn("MULTIPLY", t, mn("MULTIPLY", ln, -1.0), loc=(x, y + 60))
        re = mn("MULTIPLY", mag, mn("COSINE", ang, loc=(x, y + 20)), loc=(x, y))
        im = mn("MULTIPLY", mag, mn("SINE", ang, loc=(x, y - 20)), loc=(x, y - 40))
        sum_re = mn("ADD", sum_re, re, loc=(x, y - 80))
        sum_im = mn("ADD", sum_im, im, loc=(x, y - 110))

    # ---- Euler-Maclaurin corrections ---------------------------------------
    loc = (1000, 600)
    N = float(TERMS)
    lnN = ln_(N, loc=loc)
    nms_mag = mn("EXPONENT", mn("MULTIPLY", sigma, mn("MULTIPLY", lnN, -1.0)), loc=loc)
    nms_ang = mn("MULTIPLY", t, mn("MULTIPLY", lnN, -1.0), loc=loc)
    Nms = (mn("MULTIPLY", nms_mag, mn("COSINE", nms_ang), loc=loc),
           mn("MULTIPLY", nms_mag, mn("SINE", nms_ang), loc=loc))
    N1ms = (mn("MULTIPLY", Nms[0], N, loc=loc), mn("MULTIPLY", Nms[1], N, loc=loc))
    nms1 = (mn("DIVIDE", Nms[0], N, loc=loc), mn("DIVIDE", Nms[1], N, loc=loc))

    s = (sigma, t)
    t1 = cdiv(N1ms, (mn("SUBTRACT", sigma, 1.0, loc=loc), t), loc)
    t2 = (mn("MULTIPLY", Nms[0], 0.5, loc=loc), mn("MULTIPLY", Nms[1], 0.5, loc=loc))
    t3 = cmul((mn("DIVIDE", sigma, 12.0, loc=loc), mn("DIVIDE", t, 12.0, loc=loc)), nms1, loc)
    p = cmul(cmul(s, (mn("ADD", sigma, 1.0, loc=loc), t), loc),
             (mn("ADD", sigma, 2.0, loc=loc), t), loc)
    t4 = cmul((mn("DIVIDE", p[0], -720.0, loc=loc), mn("DIVIDE", p[1], -720.0, loc=loc)),
              (mn("DIVIDE", nms1[0], N * N, loc=loc), mn("DIVIDE", nms1[1], N * N, loc=loc)), loc)
    q = cmul(p, cmul((mn("ADD", sigma, 3.0, loc=loc), t),
                     (mn("ADD", sigma, 4.0, loc=loc), t), loc), loc)
    t5 = cmul((mn("DIVIDE", q[0], 30240.0, loc=loc), mn("DIVIDE", q[1], 30240.0, loc=loc)),
              (mn("DIVIDE", nms1[0], N**4, loc=loc), mn("DIVIDE", nms1[1], N**4, loc=loc)), loc)

    z = (sum_re, sum_im)
    for part in (t1, t2, t3, t4, t5):
        z = cadd(z, part, loc)

    # ---- the picture -------------------------------------------------------
    mag = mn("SQRT", mn("ADD", mn("MULTIPLY", z[0], z[0], loc=loc),
                            mn("MULTIPLY", z[1], z[1], loc=loc)), loc=loc)
    h = mn("MINIMUM", ln_(mn("ADD", mag, 1.0, loc=loc), loc=loc),
             gin.outputs["Max Height"], loc=loc)
    height = mn("MULTIPLY", h, gin.outputs["Height"], loc=loc)

    # Hue is the argument of zeta -- except that on this window the argument is
    # nearly constant, so a slow drift along t keeps the picture legible.
    phase = mn("DIVIDE", mn("ARCTAN2", z[1], z[0], loc=loc), 2 * math.pi, loc=loc)
    drift = mn("MULTIPLY", t, 0.02, loc=loc)
    hue = mn("FRACT", mn("ADD", mn("ADD", phase, drift, loc=loc),
                         gin.outputs["Hue Shift"], loc=loc), loc=loc)

    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.location = (1400, -300)
    links.new(hue, ramp.inputs["Fac"])
    stops = [(0.00, (0.90, 0.15, 0.35)), (0.17, (0.95, 0.65, 0.15)), (0.33, (0.85, 0.90, 0.25)),
             (0.50, (0.20, 0.80, 0.55)), (0.67, (0.15, 0.65, 0.92)), (0.83, (0.45, 0.30, 0.90))]
    els = ramp.color_ramp.elements
    els[0].position, els[0].color = stops[0][0], (*stops[0][1], 1)
    els[1].position, els[1].color = stops[-1][0], (*stops[-1][1], 1)
    for p_, c_ in stops[1:-1]:
        e = els.new(p_)
        e.color = (*c_, 1)

    dbg = nodes.new("GeometryNodeStoreNamedAttribute")
    dbg.location = (1200, -600)
    dbg.data_type = "FLOAT"
    dbg.domain = "POINT"
    dbg.inputs["Name"].default_value = "zeta_mag"
    links.new(gin.outputs["Geometry"], dbg.inputs["Geometry"])
    links.new(mag, dbg.inputs["Value"])

    smag = nodes.new("GeometryNodeStoreNamedAttribute")
    smag.location = (1200, -800)
    smag.data_type = "FLOAT"
    smag.domain = "POINT"
    smag.inputs["Name"].default_value = "zeta_sigma"
    links.new(dbg.outputs["Geometry"], smag.inputs["Geometry"])
    links.new(sigma, smag.inputs["Value"])

    sh = nodes.new("GeometryNodeStoreNamedAttribute")
    sh.location = (1200, -1000)
    sh.data_type = "FLOAT"
    sh.domain = "POINT"
    sh.inputs["Name"].default_value = "zeta_height"
    links.new(smag.outputs["Geometry"], sh.inputs["Geometry"])
    links.new(height, sh.inputs["Value"])

    ssum = nodes.new("GeometryNodeStoreNamedAttribute")
    ssum.location = (1200, -1200)
    ssum.data_type = "FLOAT"
    ssum.domain = "POINT"
    ssum.inputs["Name"].default_value = "zeta_sum"
    links.new(sh.outputs["Geometry"], ssum.inputs["Geometry"])
    links.new(mn("SQRT", mn("ADD", mn("MULTIPLY", sum_re, sum_re), mn("MULTIPLY", sum_im, sum_im))), ssum.inputs["Value"])

    setpos = nodes.new("GeometryNodeSetPosition")
    setpos.location = (1600, 200)
    links.new(ssum.outputs["Geometry"], setpos.inputs["Geometry"])
    combine = nodes.new("ShaderNodeCombineXYZ")
    combine.location = (1400, 100)
    links.new(height, combine.inputs["Z"])
    links.new(combine.outputs[0], setpos.inputs["Offset"])

    store = nodes.new("GeometryNodeStoreNamedAttribute")
    store.location = (1800, 200)
    store.data_type = "FLOAT_COLOR"
    store.domain = "POINT"
    store.inputs["Name"].default_value = "zeta_colour"
    links.new(setpos.outputs["Geometry"], store.inputs["Geometry"])
    links.new(ramp.outputs["Color"], store.inputs["Value"])
    links.new(store.outputs["Geometry"], gout.inputs[0])

    gt = gin.outputs["T Scale"]
    print("@@GRAPH@@ nodes=%d links=%d" % (len(nodes), len(links)))
    return ng, gt


def scene(ng):
    S = bpy.context.scene
    mod = bpy.data.objects.new("ZetaSurface", bpy.data.meshes.new("base"))
    S.collection.objects.link(mod)
    gn = mod.modifiers.new("RiemannZeta", "NODES")
    gn.node_group = ng

    # The grid itself: a plane in the (sigma, t) plane, displaced by the graph.
    grid = bpy.data.meshes.new("grid")
    gx, gy = GRID_X, GRID_Y
    w = SIGMA[1] - SIGMA[0]
    h = (T_RANGE[1] - T_RANGE[0]) * T_SCALE
    import numpy as np
    xs = np.linspace(-w / 2, w / 2, gx)
    ys = np.linspace(-h / 2, h / 2, gy)
    co = np.zeros((gx * gy, 3), dtype=np.float32)
    co[:, 0] = np.tile(xs, gy)
    co[:, 1] = np.repeat(ys, gx)
    grid.vertices.add(len(co))
    grid.vertices.foreach_set("co", co.ravel())
    idx = np.arange(gx * gy).reshape(gy, gx)
    quads = np.stack([idx[:-1, :-1].ravel(), idx[:-1, 1:].ravel(),
                      idx[1:, 1:].ravel(), idx[1:, :-1].ravel()], axis=1)
    n = len(quads)
    grid.loops.add(n * 4)
    grid.loops.foreach_set("vertex_index", quads.ravel().astype(np.int32))
    grid.polygons.add(n)
    grid.polygons.foreach_set("loop_start", np.arange(0, n * 4, 4, dtype=np.int32))
    grid.update()
    mod.data = grid

    mat = bpy.data.materials.new("ZetaColour")
    nt = mat.node_tree
    bsdf = next(x for x in nt.nodes if x.type == "BSDF_PRINCIPLED")
    attr = nt.nodes.new("ShaderNodeAttribute")
    attr.attribute_name = "zeta_colour"
    nt.links.new(attr.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.6
    emit = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(attr.outputs["Color"], emit.inputs["Color"])
    emit.inputs["Strength"].default_value = 0.18
    mix = nt.nodes.new("ShaderNodeAddShader")
    out = next(x for x in nt.nodes if x.type == "OUTPUT_MATERIAL")
    nt.links.new(bsdf.outputs["BSDF"], mix.inputs[0])
    nt.links.new(emit.outputs["Emission"], mix.inputs[1])
    nt.links.new(mix.outputs["Shader"], out.inputs["Surface"])
    mod.data.materials.append(mat)

    sun = bpy.data.objects.new("Sun", bpy.data.lights.new("Sun", "SUN"))
    sun.data.energy = 2.0
    sun.data.angle = math.radians(6)
    sun.rotation_euler = (math.radians(52), math.radians(8), math.radians(35))
    S.collection.objects.link(sun)

    world = bpy.data.worlds.new("Night")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.02, 0.03, 0.06, 1)
    S.world = world

    cd = bpy.data.cameras.new("Camera")
    cd.lens = 35
    cam = bpy.data.objects.new("Camera", cd)
    cam.location = (3.6, -8.5, 3.4)
    from mathutils import Vector
    cam.rotation_euler = (Vector((0.8, 3.0, 0.9)) - Vector(cam.location)).to_track_quat("-Z", "Y").to_euler()
    S.collection.objects.link(cam)
    S.camera = cam

    S.render.engine = "BLENDER_EEVEE"
    S.render.resolution_x = 1600
    S.render.resolution_y = 900
    S.eevee.taa_render_samples = 32
    S.view_settings.view_transform = "AgX"
    return mod


def _em_ref(sigma, t, terms):
    s = complex(sigma, t)
    acc = sum(complex(math.exp(-sigma * math.log(n))) * complex(math.cos(-t * math.log(n)), math.sin(-t * math.log(n)))
              for n in range(1, terms))
    N = float(terms)
    ns = complex(math.exp(-sigma * math.log(N))) * complex(math.cos(-t * math.log(N)), math.sin(-t * math.log(N)))
    p = s * (s + 1) * (s + 2)
    q = p * (s + 3) * (s + 4)
    return acc + ns * N / (s - 1) + ns / 2 + s / 12 * ns / N - p / 720 * ns / N**3 + q / 30240 * ns / N**5


GROUND_SIGMA = (-16.0, 16.0)
GROUND_T = (-90.0, 90.0)
GROUND_PX = 2048
GROUND_PX_X = 512


def ground_texture():
    """The flat domain colouring that the landscape stands on.

    Baked in float64 beside the graph -- the graph computes the surface, this
    computes the plane it rises from, and both use the same palette.
    """
    import numpy as np
    import zeta_ref

    sigma = np.linspace(*GROUND_SIGMA, GROUND_PX_X)
    t = np.linspace(*GROUND_T, GROUND_PX)
    gs, gt = np.meshgrid(sigma, t)
    _, rgb = zeta_ref.colours(gs, gt, hue_shift=0.32, drift=0.02)
    rgb = np.power(np.clip(rgb, 0, 1), 2.2)

    tex = os.path.join(HERE, "textures")
    os.makedirs(tex, exist_ok=True)
    img = bpy.data.images.new("Ground", GROUND_PX_X, GROUND_PX, alpha=False, float_buffer=True)
    img.colorspace_settings.name = "Non-Color"
    flat = np.concatenate([rgb, np.ones((GROUND_PX, GROUND_PX_X, 1))], axis=2).astype(np.float32)
    img.pixels.foreach_set(flat.ravel())
    img.filepath_raw = os.path.join(tex, "ground.exr")
    img.file_format = "OPEN_EXR"
    img.save()
    print("@@GROUND@@", img.filepath_raw, (GROUND_PX_X, GROUND_PX))
    return img


def _math(nt, op, a, b=None):
    n = nt.nodes.new("ShaderNodeMath")
    n.operation = op
    for i, v in enumerate((a, b)):
        if v is None:
            continue
        if isinstance(v, (int, float)):
            n.inputs[i].default_value = v
        else:
            nt.links.new(v, n.inputs[i])
    return n.outputs[0]


def dress(scene):
    """Retro vaporwave: neon grid, banded sun, bloom. All of it is a look, not a claim."""
    from mathutils import Vector

    scene.render.engine = "BLENDER_EEVEE"
    scene.eevee.taa_render_samples = 64
    scene.render.resolution_x, scene.render.resolution_y = 1600, 900
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.exposure = -0.55
    try:
        scene.view_settings.look = "AgX - Punchy"
    except TypeError:
        pass

    # sky: indigo at the horizon, violet overhead
    w = scene.world
    w.use_nodes = True
    wn = w.node_tree
    bg = wn.nodes["Background"]
    tc = wn.nodes.new("ShaderNodeTexCoord")
    grad = wn.nodes.new("ShaderNodeTexGradient")
    grad.gradient_type = "LINEAR"
    ramp = wn.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (0.05, 0.01, 0.12, 1)
    ramp.color_ramp.elements[1].color = (0.22, 0.03, 0.30, 1)
    wn.links.new(tc.outputs["Generated"], grad.inputs["Vector"])
    wn.links.new(grad.outputs["Color"], ramp.inputs["Fac"])
    wn.links.new(ramp.outputs["Color"], bg.inputs[0])
    wout = next(n for n in wn.nodes if n.type == "OUTPUT_WORLD")
    vol = wn.nodes.new("ShaderNodeVolumePrincipled")
    vol.inputs["Color"].default_value = (0.10, 0.05, 0.22, 1)
    vol.inputs["Density"].default_value = 0.004
    vol.inputs["Anisotropy"].default_value = 0.3
    wn.links.new(vol.outputs[0], wout.inputs["Volume"])
    scene.eevee.volumetric_samples = 64
    scene.eevee.volumetric_end = 220.0

    # ground: the domain colouring itself, stretched to the horizon
    old = bpy.data.objects.get("GridFloor") or bpy.data.objects.get("Ground")
    if old:
        bpy.data.objects.remove(old, do_unlink=True)
    gme = bpy.data.meshes.new("Ground")
    g = 200.0
    gme.from_pydata([(-g, -g, 0), (g, -g, 0), (g, g, 0), (-g, g, 0)], [], [(0, 1, 2, 3)])
    ground = bpy.data.objects.new("Ground", gme)
    scene.collection.objects.link(ground)
    ground.location.z = -0.015
    gm = bpy.data.materials.new("GroundMat")
    gnt = gm.node_tree
    for n in list(gnt.nodes):
        gnt.nodes.remove(n)
    gout = gnt.nodes.new("ShaderNodeOutputMaterial")
    gem = gnt.nodes.new("ShaderNodeEmission")
    guv = gnt.nodes.new("ShaderNodeTexCoord")
    gmap = gnt.nodes.new("ShaderNodeMapping")
    gtex = gnt.nodes.new("ShaderNodeTexImage")
    gtex.image = ground_texture()
    gtex.extension = "EXTEND"
    gtex.interpolation = "Cubic"
    span_x = GROUND_SIGMA[1] - GROUND_SIGMA[0]
    span_y = (GROUND_T[1] - GROUND_T[0]) * T_SCALE
    gmap.inputs["Scale"].default_value = (1.0 / span_x, 1.0 / span_y, 1.0)
    gmap.inputs["Location"].default_value = (0.5, 0.5, 0.0)
    gnt.links.new(guv.outputs["Object"], gmap.inputs["Vector"])
    gnt.links.new(gmap.outputs["Vector"], gtex.inputs["Vector"])
    gsat = gnt.nodes.new("ShaderNodeHueSaturation")
    gsat.inputs["Saturation"].default_value = 1.55
    gsat.inputs["Value"].default_value = 0.55
    gnt.links.new(gtex.outputs["Color"], gsat.inputs["Color"])
    # distance fade: the far field dissolves into the sky instead of smearing
    cam = gnt.nodes.new("ShaderNodeCameraData")
    fogf = _math(gnt, "EXPONENT", _math(gnt, "MULTIPLY",
                 cam.outputs["View Distance"], -0.035))
    fade = _math(gnt, "SUBTRACT", 1.0, fogf)
    mixn = gnt.nodes.new("ShaderNodeMixRGB")
    mixn.blend_type = "MIX"
    mixn.inputs["Color2"].default_value = (0.06, 0.02, 0.14, 1)
    gnt.links.new(fade, mixn.inputs["Fac"])
    gnt.links.new(gsat.outputs["Color"], mixn.inputs["Color1"])
    gnt.links.new(mixn.outputs["Color"], gem.inputs["Color"])
    gem.inputs["Strength"].default_value = 0.55
    gnt.links.new(gem.outputs[0], gout.inputs["Surface"])
    ground.data.materials.append(gm)

    # sun: a disc cut by horizontal bands
    sun_me = bpy.data.meshes.new("SunDisc")
    r = 11.0
    sun_me.from_pydata([(-r, -r, 0), (r, -r, 0), (r, r, 0), (-r, r, 0)], [], [(0, 1, 2, 3)])
    sun = bpy.data.objects.new("SunDisc", sun_me)
    scene.collection.objects.link(sun)
    sun.location = (1.2, 46.0, 7.2)
    sun.rotation_euler = (math.radians(90), 0, 0)
    sun.scale = (1.25, 1.25, 1.25)
    sm = bpy.data.materials.new("SunMat")
    snt = sm.node_tree
    for n in list(snt.nodes):
        snt.nodes.remove(n)
    sout = snt.nodes.new("ShaderNodeOutputMaterial")
    sem = snt.nodes.new("ShaderNodeEmission")
    stc = snt.nodes.new("ShaderNodeTexCoord")
    ssep = snt.nodes.new("ShaderNodeSeparateXYZ")
    snt.links.new(stc.outputs["Generated"], ssep.inputs[0])
    dx = _math(snt, "SUBTRACT", ssep.outputs["X"], 0.5)
    dy = _math(snt, "SUBTRACT", ssep.outputs["Y"], 0.5)
    rad = _math(snt, "SQRT", _math(snt, "ADD", _math(snt, "MULTIPLY", dx, dx),
                                            _math(snt, "MULTIPLY", dy, dy)))
    disc = _math(snt, "LESS_THAN", rad, 0.5)
    bands = _math(snt, "GREATER_THAN", _math(snt, "FRACT",
                  _math(snt, "MULTIPLY", ssep.outputs["Y"], 14.0)), 0.55)
    low = _math(snt, "LESS_THAN", ssep.outputs["Y"], 0.45)
    keep = _math(snt, "SUBTRACT", 1.0, _math(snt, "MULTIPLY", bands, low))
    mask = _math(snt, "MULTIPLY", disc, keep)
    sramp = snt.nodes.new("ShaderNodeValToRGB")
    snt.links.new(ssep.outputs["Y"], sramp.inputs["Fac"])
    sramp.color_ramp.elements[0].color = (1.0, 0.08, 0.52, 1)
    sramp.color_ramp.elements[1].color = (1.0, 0.68, 0.18, 1)
    snt.links.new(sramp.outputs["Color"], sem.inputs["Color"])
    snt.links.new(_math(snt, "MULTIPLY", mask, 0.85), sem.inputs["Strength"])
    snt.links.new(sem.outputs[0], sout.inputs["Surface"])
    sun.data.materials.append(sm)

    # the terrain: saturate and let it glow
    mat = bpy.data.objects["ZetaSurface"].data.materials[0]
    nt = mat.node_tree
    attr = next(n for n in nt.nodes if n.type == "ATTRIBUTE")
    hs = nt.nodes.new("ShaderNodeHueSaturation")
    hs.inputs["Saturation"].default_value = 1.55
    hs.inputs["Value"].default_value = 0.95
    for l in list(nt.links):
        if l.from_node == attr and l.to_socket.name == "Color":
            target = l.to_socket
            nt.links.remove(l)
            nt.links.new(attr.outputs["Color"], hs.inputs["Color"])
            nt.links.new(hs.outputs["Color"], target)
    for n in nt.nodes:
        if n.type == "EMISSION":
            n.inputs["Strength"].default_value = 0.95

    for name, loc, colour, energy in (("MagentaKey", (-7.0, -6.0, 6.0), (1.0, 0.12, 0.72), 420.0),
                                      ("CyanRim", (7.5, 3.0, 5.0), (0.12, 0.85, 1.0), 300.0)):
        ld = bpy.data.lights.new(name, "AREA")
        ld.size, ld.energy, ld.color = 9.0, energy, colour
        ob = bpy.data.objects.new(name, ld)
        scene.collection.objects.link(ob)
        ob.location = loc
        ob.rotation_euler = (Vector((0.5, 2.0, 0.6)) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
    bpy.data.objects["Sun"].data.energy = 0.6

    # bloom, plus a whisper of dispersion
    ng = bpy.data.node_groups.new("Bloom", "CompositorNodeTree")
    ng.interface.new_socket("Image", in_out="OUTPUT", socket_type="NodeSocketColor")
    rl = ng.nodes.new("CompositorNodeRLayers")
    gl = ng.nodes.new("CompositorNodeGlare")
    ld = ng.nodes.new("CompositorNodeLensdist")
    go = ng.nodes.new("NodeGroupOutput")
    for sock, val in (("Type", "Bloom"), ("Quality", "High")):
        try:
            gl.inputs[sock].default_value = val
        except Exception:
            pass
    for sock, val in (("Threshold", 0.35), ("Size", 0.9)):
        try:
            gl.inputs[sock].default_value = val
        except Exception:
            pass
    try:
        ld.inputs["Dispersion"].default_value = 0.015
    except Exception:
        pass
    ng.links.new(rl.outputs["Image"], gl.inputs["Image"])
    ng.links.new(gl.outputs["Image"], ld.inputs["Image"])
    ng.links.new(ld.outputs["Image"], go.inputs["Image"])
    scene.compositing_node_group = ng

    cam = bpy.data.objects["Camera"]
    cam.location = (4.9, -9.8, 3.6)
    cam.data.lens = 32
    cam.rotation_euler = (Vector((0.0, 6.0, 1.2)) - Vector(cam.location)).to_track_quat("-Z", "Y").to_euler()


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ng, _ = build()
    ob = scene(ng)
    dress(bpy.context.scene)
    bpy.ops.wm.save_as_mainfile(filepath=BLEND)
    print("@@SAVED@@", BLEND)

    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    ev = ob.evaluated_get(dg)
    me = ev.to_mesh()
    import numpy as np
    co = np.empty(len(me.vertices) * 3, dtype=np.float32)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    print("@@MESH@@ verts=%d z=%.3f..%.3f" % (len(co), co[:, 2].min(), co[:, 2].max()))
    import math as _m
    mag_attr = me.attributes.get("zeta_mag")
    sig_attr = me.attributes.get("zeta_sigma")
    if mag_attr:
        ma = np.empty(len(me.vertices), dtype=np.float32)
        mag_attr.data.foreach_get("value", ma)
        sa = np.empty(len(me.vertices), dtype=np.float32)
        sig_attr.data.foreach_get("value", sa)
        gx = GRID_X
        for (i, j) in [(0, 0), (gx // 2, GRID_Y // 2), (gx - 1, GRID_Y - 1), (gx // 2, GRID_Y // 4)]:
            k = j * gx + i
            sig = sa[k]; tv = co[k, 1] / T_SCALE
            ref = abs(_em_ref(sig, tv, TERMS))
            ha = np.empty(len(me.vertices), dtype=np.float32)
            me.attributes["zeta_height"].data.foreach_get("value", ha)
            sa2 = np.empty(len(me.vertices), dtype=np.float32)
            me.attributes["zeta_sum"].data.foreach_get("value", sa2)
            print("@@SAMPLE@@ sigma=%.3f t=%7.2f  |zeta|=%.4f (py %.4f)  |sum|=%.4f  height=%.3f  z=%.3f" % (
                sig, tv, ma[k], ref, sa2[k], ha[k], co[k, 2]))
    print("@@MAG@@ min=%.4f max=%.4f" % (ma.min(), ma.max()))
    ev.to_mesh_clear()
    bpy.context.scene.render.filepath = os.path.join(HERE, "preview_nodes.png")
    bpy.ops.render.render(write_still=True)
    print("@@RENDER@@", bpy.context.scene.render.filepath)


main()
