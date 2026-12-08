"""The plane of values: zeta's domain colouring as a sheet to the horizon.

Run:  blender -b --factory-startup -P blender/build_sheet.py

There is no surface mesh. The sheet is a quad, the colouring is a bake, and
the relief lives in the shader: a height channel drives a bump, so the plane
stays flat and its shading carries the landscape. The math is float64 in
zeta_ref.py, checked against the alternating series before anything is baked.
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

# The window: which part of the plane the volume is allowed to be.
#
# It used to be `(0.0, 1.0)` -- one world unit wide -- and with the mapping below dividing by the sigma span, that
# showed **sigma from 0 to 1** across the whole box. A one-unit slice of the strip, stretched the full 180 units of
# t: a curtain wall, not a contour plot. Widening it to the strip and a couple of units either side is what lets
# the surface read as a surface, with hills in both directions.
WINDOW = (0.0, 8.0)

# Where the wide window sits in sigma. u = LOCATION + x / span, so the box's x=0 lands on sigma = -4 and its x=8 on
# +4: the strip, plus three units of the right half-plane on each side.
WINDOW_AT = -4.0

SIGMA = (-16.0, 16.0)
T_RANGE = (-90.0, 90.0)
PX_X, PX_Y = 512, 2048
T_SCALE = 0.12
HMAX = 2.6
Z_SCALE = 9.0
HUE_SHIFT = 0.32
DRIFT = 0.02


def bake():
    sigma = np.linspace(*SIGMA, PX_X)
    t = np.linspace(*T_RANGE, PX_Y)
    gs, gt = np.meshgrid(sigma, t)

    print("@@CHECK@@ zeta(2)   =", abs(zeta_ref.zeta(np.array(2.0), np.array(0.0))), "(1.6449340668)")
    print("@@CHECK@@ |zeta(1/2)| =", abs(zeta_ref.zeta(np.array(0.5), np.array(0.0))), "(1.4603545088)")
    for (sg, tv) in [(0.01, 2.0), (0.76, 2.17)]:
        print("@@CHECK@@ sigma=%.3f t=%6.3f  ours=%.8f  alternating=%.8f" % (
            sg, tv, abs(zeta_ref.zeta(np.array(sg), np.array(tv))), abs(zeta_ref.alternating_zeta(sg, tv))))

    mag, rainbow = zeta_ref.colours(gs, gt, hue_shift=HUE_SHIFT, drift=DRIFT)
    height = np.minimum(np.log1p(mag), HMAX) / HMAX

    # A duotone by height carries the relief; the phase rainbow rides on top at
    # a third strength so the domain colouring is still in the picture.
    deep = np.array([0.10, 0.02, 0.22])
    hot = np.array([0.05, 0.95, 0.85])
    t_ = height[..., None]
    duo = deep * (1 - t_) + hot * t_
    rgb = np.power(np.clip(0.65 * duo + 0.35 * rainbow, 0, 1), 2.2)
    return rgb, height


def write_exr(rgb, height):
    os.makedirs(TEX, exist_ok=True)
    img = bpy.data.images.new("Sheet", PX_X, PX_Y, alpha=True, float_buffer=True)
    img.colorspace_settings.name = "Non-Color"
    flat = np.concatenate([rgb, height[..., None]], axis=2).astype(np.float32)
    img.pixels.foreach_set(flat.ravel())
    img.filepath_raw = os.path.join(TEX, "sheet.exr")
    img.file_format = "OPEN_EXR"
    img.save()
    print("@@TEX@@ %s  alpha %.3f..%.3f" % (img.filepath_raw, height.min(), height.max()))
    return img


def math_node(nt, op, a, b=None):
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


def build(img):
    scene = bpy.context.scene

    # sky
    world = bpy.data.worlds.new("Sky")
    world.use_nodes = True
    wn = world.node_tree
    bg = wn.nodes["Background"]
    wtc = wn.nodes.new("ShaderNodeTexCoord")
    grad = wn.nodes.new("ShaderNodeTexGradient")
    ramp = wn.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (0.05, 0.01, 0.12, 1)
    ramp.color_ramp.elements[1].color = (0.22, 0.03, 0.30, 1)
    wn.links.new(wtc.outputs["Generated"], grad.inputs["Vector"])
    wn.links.new(grad.outputs["Color"], ramp.inputs["Fac"])
    wn.links.new(ramp.outputs["Color"], bg.inputs[0])
    wout = next(n for n in wn.nodes if n.type == "OUTPUT_WORLD")
    vol = wn.nodes.new("ShaderNodeVolumePrincipled")
    vol.inputs["Color"].default_value = (0.10, 0.05, 0.22, 1)
    wn.links.new(vol.outputs[0], wout.inputs["Volume"])
    # The field box carries the haze (a floor inside it, shell on top). The world
    # volume must be *off*, or the box reads as a paler rectangle of double haze.
    # the distance haze, so the box can end without a visible wall
    vol.inputs["Density"].default_value = 0.0015
    scene.world = world

    # sun
    sun_me = bpy.data.meshes.new("SunDisc")
    r = 11.0
    sun_me.from_pydata([(-r, -r, 0), (r, -r, 0), (r, r, 0), (-r, r, 0)], [], [(0, 1, 2, 3)])
    disc = bpy.data.objects.new("SunDisc", sun_me)
    scene.collection.objects.link(disc)
    disc.location = (2.0, 240.0, 16.0)
    disc.rotation_euler = (math.radians(90), 0, 0)
    disc.scale = (1.4, 1.4, 1.4)
    sm = bpy.data.materials.new("SunMat")
    snt = sm.node_tree
    for n in list(snt.nodes):
        snt.nodes.remove(n)
    sout = snt.nodes.new("ShaderNodeOutputMaterial")
    sem = snt.nodes.new("ShaderNodeEmission")
    stc = snt.nodes.new("ShaderNodeTexCoord")
    ssep = snt.nodes.new("ShaderNodeSeparateXYZ")
    snt.links.new(stc.outputs["Generated"], ssep.inputs[0])
    dx = math_node(snt, "SUBTRACT", ssep.outputs["X"], 0.5)
    dy = math_node(snt, "SUBTRACT", ssep.outputs["Y"], 0.5)
    rad = math_node(snt, "SQRT", math_node(snt, "ADD", math_node(snt, "MULTIPLY", dx, dx),
                                            math_node(snt, "MULTIPLY", dy, dy)))
    mask = math_node(snt, "LESS_THAN", rad, 0.5)
    bands = math_node(snt, "GREATER_THAN", math_node(snt, "FRACT",
                    math_node(snt, "MULTIPLY", ssep.outputs["Y"], 14.0)), 0.55)
    low = math_node(snt, "LESS_THAN", ssep.outputs["Y"], 0.45)
    keep = math_node(snt, "SUBTRACT", 1.0, math_node(snt, "MULTIPLY", bands, low))
    mask = math_node(snt, "MULTIPLY", mask, keep)
    ramp2 = snt.nodes.new("ShaderNodeValToRGB")
    snt.links.new(ssep.outputs["Y"], ramp2.inputs["Fac"])
    ramp2.color_ramp.elements[0].color = (1.0, 0.08, 0.52, 1)
    ramp2.color_ramp.elements[1].color = (1.0, 0.68, 0.18, 1)
    snt.links.new(ramp2.outputs["Color"], sem.inputs["Color"])
    snt.links.new(math_node(snt, "MULTIPLY", mask, 0.85), sem.inputs["Strength"])
    # The plane is square and the sun is a disc, so the corners must be see-through
    # or they render as a black quad across the haze.
    clear = snt.nodes.new("ShaderNodeBsdfTransparent")
    blend = snt.nodes.new("ShaderNodeMixShader")
    snt.links.new(mask, blend.inputs["Fac"])
    snt.links.new(clear.outputs[0], blend.inputs[1])
    snt.links.new(sem.outputs[0], blend.inputs[2])
    snt.links.new(blend.outputs[0], sout.inputs["Surface"])
    disc.data.materials.append(sm)

    # lights

    # bloom
    ng = bpy.data.node_groups.new("Bloom", "CompositorNodeTree")
    ng.interface.new_socket("Image", in_out="OUTPUT", socket_type="NodeSocketColor")
    rl = ng.nodes.new("CompositorNodeRLayers")
    gl = ng.nodes.new("CompositorNodeGlare")
    ld = ng.nodes.new("CompositorNodeLensdist")
    go = ng.nodes.new("NodeGroupOutput")
    for sock, val in (("Type", "Bloom"), ("Quality", "High"), ("Threshold", 0.35), ("Size", 0.9)):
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

    # a sun behind the wall, so the ribbon occludes the glow it sits in
    ld = bpy.data.lights.new("SunLamp", "SUN")
    ld.energy, ld.color = 3.5, (1.0, 0.55, 0.75)
    lamp = bpy.data.objects.new("SunLamp", ld)
    scene.collection.objects.link(lamp)
    from mathutils import Vector as V
    lamp.rotation_euler = (V((0, 0, 0)) - V((0.4, 1.0, 0.25))).to_track_quat("-Z", "Y").to_euler()
    try:
        scene.eevee.use_volumetric_shadows = True
    except Exception:
        pass

    # camera, low over the sheet
    cd = bpy.data.cameras.new("Camera")
    cd.lens = 35
    cam = bpy.data.objects.new("Camera", cd)
    cam.location = (WINDOW[1] + 3.8, -11.0, 0.33 * Z_SCALE)
    from mathutils import Vector
    cam.rotation_euler = (Vector(((WINDOW[0] + WINDOW[1]) / 2, 10.0, 0.29 * Z_SCALE)) - Vector(cam.location)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(cam)
    scene.camera = cam

    # EEVEE by default: Cycles deadlocked in sync_materials on this material
    # graph (see docs/not-yet.md). Pass --cycles to try it anyway.
    # The shot is a volume, and a volume wants Cycles. Set the device explicitly:
    # a saved file otherwise remembers whatever the last session chose, and a
    # CPU render of this scene is minutes rather than seconds.
    scene.render.engine = "CYCLES"
    scene.cycles.device = "GPU"
    scene.cycles.samples = 48
    scene.cycles.use_denoising = True
    scene.cycles.volume_step_rate = 0.25
    scene.cycles.max_bounces = 6
    scene.cycles.volume_bounces = 0
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "METAL"
    prefs.get_devices()
    for device in prefs.devices:
        device.use = True
    print("@@CYCLES@@ scene.device=%s compute=%s devices=%s" % (
        scene.cycles.device, prefs.compute_device_type,
        [(d.name, d.type, d.use) for d in prefs.devices]))
    scene.render.resolution_x, scene.render.resolution_y = 1280, 720
    scene.eevee.taa_render_samples = 64   # only if someone switches back to EEVEE
    scene.eevee.volumetric_samples = 128
    scene.eevee.volumetric_start = 0.1
    scene.eevee.volumetric_tile_size = "2"
    scene.eevee.volumetric_end = 90.0
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.exposure = -1.2
    try:
        scene.view_settings.look = "AgX - Punchy"
    except TypeError:
        pass


def falloff_group(scene):
    """The pluggable shape: an Empty drives a sphere, the camera drives a
    distance term, and one Mix slider crossfades between them."""
    ng = bpy.data.node_groups.new("Falloff", "ShaderNodeTree")

    def sock(name, default, lo, hi):
        s = ng.interface.new_socket(name, in_out="INPUT", socket_type="NodeSocketFloat")
        s.default_value = default
        s.min_value = lo
        s.max_value = hi
    sock("Radius", 45.0, 1.0, 400.0)
    sock("Camera Rate", 0.012, 0.0, 0.5)
    sock("Mix", 0.4, 0.0, 1.0)
    ng.interface.new_socket("Factor", in_out="OUTPUT", socket_type="NodeSocketFloat")

    gin = ng.nodes.new("NodeGroupInput")
    gout = ng.nodes.new("NodeGroupOutput")
    empty = bpy.data.objects.new("Falloff", None)
    empty.empty_display_type = "SPHERE"
    empty.empty_display_size = 6.0
    scene.collection.objects.link(empty)
    empty.location = (0.0, 0.0, 1.8)

    tc = ng.nodes.new("ShaderNodeTexCoord")
    tc.object = empty
    vlen = ng.nodes.new("ShaderNodeVectorMath")
    vlen.operation = "LENGTH"
    ng.links.new(tc.outputs["Object"], vlen.inputs[0])
    sphere = math_node(ng, "EXPONENT",
                       math_node(ng, "DIVIDE", vlen.outputs["Value"],
                                 math_node(ng, "MULTIPLY", gin.outputs["Radius"], -1.0)))
    camd = ng.nodes.new("ShaderNodeCameraData")
    cam = math_node(ng, "EXPONENT",
                    math_node(ng, "MULTIPLY", camd.outputs["View Distance"],
                              math_node(ng, "MULTIPLY", gin.outputs["Camera Rate"], -1.0)))
    mix = ng.nodes.new("ShaderNodeMix")
    mix.data_type = "FLOAT"
    ng.links.new(gin.outputs["Mix"], mix.inputs["Factor"])
    ng.links.new(sphere, mix.inputs[2])
    ng.links.new(cam, mix.inputs[3])
    ng.links.new(mix.outputs[0], gout.inputs[0])
    return ng


def add_volume(scene, img, fgroup):
    """A slab of glowing fog shaped by the field.

    Density falls off with the distance from the height surface, so the
    picture is the level set |z - h(x,y)| ~ 0 rendered as light. The field
    is the same bake; only the way it is drawn changes.
    """
    me = bpy.data.meshes.new("Field")
    x0, x1 = WINDOW
    # y reaches past the sun so its far wall never cuts the haze
    # The window is exactly the baked window: past it the texture clamps and
    # the far field becomes one flat colour.
    y0, y1 = T_RANGE[0] * T_SCALE, T_RANGE[1] * T_SCALE
    # z holds the tallest the surface can be, with margin
    z0, z1 = -0.02 * Z_SCALE, 1.6 * Z_SCALE
    verts = [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0),
             (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]
    faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    me.from_pydata(verts, [], faces)
    ob = bpy.data.objects.new("Field", me)
    scene.collection.objects.link(ob)

    mat = bpy.data.materials.new("FieldMat")
    nt = mat.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    vol = nt.nodes.new("ShaderNodeVolumePrincipled")

    # World position, not object coordinates. In a shader the world-space point
    # comes from Geometry -> Position; Texture Coordinate has no World output.
    tc = nt.nodes.new("ShaderNodeNewGeometry")
    mapping = nt.nodes.new("ShaderNodeMapping")
    mapping.inputs["Scale"].default_value = (1.0 / (SIGMA[1] - SIGMA[0]),
                                             1.0 / ((T_RANGE[1] - T_RANGE[0]) * T_SCALE), 1.0)
    # u = LOCATION + x / span, so x=0 has to land on the sigma the window starts at rather than on the middle of
    # the texture. With LOCATION fixed at 0.5 the box showed sigma 0..1 whatever WINDOW said.
    mapping.inputs["Location"].default_value = ((WINDOW_AT - SIGMA[0]) / (SIGMA[1] - SIGMA[0]), 0.5, 0.0)
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = img
    tex.extension = "EXTEND"
    tex.interpolation = "Linear"
    # World, not Object: the field is fixed in space, so resizing the box
    # reveals more of it instead of stretching the same amount of it.
    nt.links.new(tc.outputs["Position"], mapping.inputs["Vector"])
    nt.links.new(mapping.outputs["Vector"], tex.inputs["Vector"])

    sep = nt.nodes.new("ShaderNodeSeparateXYZ")
    nt.links.new(tc.outputs["Position"], sep.inputs[0])

    # |z - h(x,y)|, the distance to the surface, is what makes this a shell
    # Vertical exaggeration, the two shells, and the line of interest.
    zscale = math_node(nt, "MULTIPLY", tex.outputs["Alpha"], Z_SCALE)
    dz = math_node(nt, "SUBTRACT", sep.outputs["Z"], zscale)
    adz = math_node(nt, "ABSOLUTE", dz)
    # A Gaussian in the distance to the surface, not an exponential.
    #
    # It used to be `exp(-|dz| * 42)`: a knife edge, so every zero -- where the height field dives -- rendered as a
    # spike, and the whole thing read as a curtain wall. `exp(-(dz / w)^2)` is a rounded bump, which is what the
    # picture wants: a contour plot of the field, in three dimensions. `w` is in world units of the height axis.
    SHELL_WIDTH = 0.22
    core = math_node(nt, "EXPONENT",
                     math_node(nt, "MULTIPLY", math_node(nt, "POWER",
                                                         math_node(nt, "DIVIDE", adz, SHELL_WIDTH), 2.0), -1.0))
    halo = math_node(nt, "EXPONENT", math_node(nt, "MULTIPLY", adz, -3.5))
    shell = math_node(nt, "ADD", core, math_node(nt, "MULTIPLY", halo, 0.004))

    # A fat shell needs less of itself: these two gains were 1.2 and 16 with the knife edge.
    nt.links.new(math_node(nt, "MULTIPLY", shell, 0.7), vol.inputs["Density"])
    # A grazing ray crosses a lot of shell, and every crossing contributes its
    # hue: without this the far field goes to rainbow bands rather than to haze.
    vdist = nt.nodes.new("ShaderNodeCameraData")
    dusk = math_node(nt, "SUBTRACT", 1.0,
             math_node(nt, "EXPONENT", math_node(nt, "MULTIPLY", vdist.outputs["View Distance"], -0.05)))
    # NOT a Mix node: Cycles 5.3 segfaults in ShaderGraph::optimize_volume_output
    # when a volume's output path contains one (MixNode::is_linear_operation).
    # Plain vector arithmetic does the same blend and survives.
    coeff = math_node(nt, "SUBTRACT", 1.0, dusk)
    near = nt.nodes.new("ShaderNodeVectorMath")
    near.operation = "SCALE"
    nt.links.new(tex.outputs["Color"], near.inputs[0])
    nt.links.new(coeff, near.inputs["Scale"])
    far = nt.nodes.new("ShaderNodeVectorMath")
    far.operation = "SCALE"
    far.inputs[0].default_value = (0.10, 0.13, 0.22)
    nt.links.new(dusk, far.inputs["Scale"])
    blend = nt.nodes.new("ShaderNodeVectorMath")
    blend.operation = "ADD"
    nt.links.new(near.outputs[0], blend.inputs[0])
    nt.links.new(far.outputs[0], blend.inputs[1])
    nt.links.new(blend.outputs[0], vol.inputs["Emission Color"])
    nt.links.new(math_node(nt, "MULTIPLY", shell, 5.0), vol.inputs["Emission Strength"])
    vol.inputs["Anisotropy"].default_value = 0.35
    nt.links.new(vol.outputs[0], out.inputs["Volume"])
    ob.data.materials.append(mat)
    print("@@VOLUME@@ box %.0fx%.0fx%.1f, shell falloff 1.8" % (x1 - x0, y1 - y0, z1 - z0))


def annotate(scene):
    """Pin the mirror: the plane sigma = 1/2, one real zero, and the pair that
    would exist if a zero ever went off the line.

    Real Blender objects, not shader tricks, so they can be moved by hand.
    """
    from mathutils import Vector

    def height(sigma, t):
        mag = float(abs(zeta_ref.zeta(np.array(sigma), np.array(t))))
        return min(math.log1p(mag), HMAX) / HMAX * Z_SCALE

    def emissive(name, colour, strength):
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        for n in list(nt.nodes):
            nt.nodes.remove(n)
        out = nt.nodes.new("ShaderNodeOutputMaterial")
        em = nt.nodes.new("ShaderNodeEmission")
        em.inputs["Color"].default_value = (*colour, 1)
        em.inputs["Strength"].default_value = strength
        nt.links.new(em.outputs[0], out.inputs["Surface"])
        return m

    def pin(name, sigma, t, colour, strength, radius=0.32):
        # Markers sit at one height on purpose. The surface height at sigma and
        # at 1 - sigma is *not* equal -- only the zeros are mirrored, not |zeta| --
        # so pinning them to the surface would draw a tilted bar and imply a
        # symmetry that does not hold. The surface height is printed instead.
        surface = height(sigma, t)
        z = 0.15 * Z_SCALE
        print("@@PIN@@ %-10s sigma=%.3f surface z=%.3f marker z=%.3f" % (name, sigma, surface, z))
        bpy.ops.mesh.primitive_uv_sphere_add(radius=radius, location=(sigma, t * T_SCALE, z))
        ob = bpy.context.active_object
        ob.name = name
        ob.data.materials.append(emissive("Pin_" + name, colour, strength))
        return ob

    # Where the first zero actually is, found rather than quoted: scan the line
    # and take the smallest |zeta| in the window.
    scan = np.linspace(10.0, 20.0, 4000)
    T0 = float(scan[np.argmin(np.abs(zeta_ref.zeta(0.5, scan)))])
    print("@@ZERO@@ first zero on the line at t = %.6f" % T0)
    pin("Zero", 0.5, T0, (1.0, 0.25, 0.75), 3.2)
    pin("TwinLeft", 0.34, T0, (0.25, 0.85, 1.0), 2.2, 0.22)
    pin("TwinRight", 0.66, T0, (0.25, 0.85, 1.0), 2.2, 0.22)

    me = bpy.data.meshes.new("Mirror")
    me.from_pydata([(0.5, -6, 0), (0.5, 12, 0), (0.5, 12, 9.5), (0.5, -6, 9.5)], [], [(0, 1, 2, 3)])
    plane = bpy.data.objects.new("MirrorPlane", me)
    scene.collection.objects.link(plane)
    m = bpy.data.materials.new("MirrorMat")
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs["Color"].default_value = (0.35, 0.9, 1.0, 1)
    em.inputs["Strength"].default_value = 0.12
    clear = nt.nodes.new("ShaderNodeBsdfTransparent")
    blend = nt.nodes.new("ShaderNodeMixShader")
    blend.inputs["Fac"].default_value = 0.18
    nt.links.new(clear.outputs[0], blend.inputs[1])
    nt.links.new(em.outputs[0], blend.inputs[2])
    nt.links.new(blend.outputs[0], out.inputs["Surface"])
    plane.data.materials.append(m)

    a = bpy.data.objects["TwinLeft"].location
    b = bpy.data.objects["TwinRight"].location
    bpy.ops.mesh.primitive_cylinder_add(radius=0.03, depth=(b - a).length, location=(a + b) / 2)
    bar = bpy.context.active_object
    bar.name = "TwinBar"
    bar.rotation_mode = "QUATERNION"
    bar.rotation_quaternion = (b - a).to_track_quat("Z", "Y")
    bar.data.materials.append(emissive("Pin_Bar", (0.4, 0.9, 1.0), 1.4))

    pins_cam = bpy.data.cameras.new("PinsCamera")
    pins_cam.lens = 50
    cam = bpy.data.objects.new("PinsCamera", pins_cam)
    middle = (WINDOW[0] + WINDOW[1]) / 2
    # stand off the strip's thin side, not down its middle, so the mirrored pair
    # is spread across the frame instead of hidden behind the zero
    cam.location = (middle + 2.6, T0 * T_SCALE - 6.2, 0.29 * Z_SCALE)
    cam.rotation_euler = (Vector((middle, T0 * T_SCALE, 0.15 * Z_SCALE))
                          - Vector(cam.location)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(cam)
    print("@@PINS@@ mirror plane, zero, and a hypothetical pair")


def layout(tree, dx=280.0, dy=170.0):
    """Place a node tree left-to-right by dependency depth.

    Generated graphs pile every node at the origin unless something places them,
    and Blender has no layout operator (Node Wrangler offers Align and Center,
    not layout). Depth is the longest path from a source, so columns read as
    "how many steps in" and a reader can follow the flow.
    """
    nodes = list(tree.nodes)
    if not nodes:
        return
    depth = {n.name: 0 for n in nodes}
    for _ in range(len(nodes) + 2):
        moved = False
        for link in tree.links:
            a, b = link.from_node.name, link.to_node.name
            if depth[b] < depth[a] + 1:
                depth[b] = depth[a] + 1
                moved = True
        if not moved:
            break
    columns = {}
    for n in nodes:
        columns.setdefault(depth[n.name], []).append(n)
    for d, group in columns.items():
        group.sort(key=lambda n: (n.bl_idname, n.name))
        for i, n in enumerate(group):
            n.location = (d * dx, -i * dy)


def layout_everything():
    """One pass over every tree the build produced."""
    count = 0
    for material in bpy.data.materials:
        if material.use_nodes and material.node_tree:
            layout(material.node_tree)
            count += 1
    for group in bpy.data.node_groups:
        layout(group)
        count += 1
    if bpy.context.scene.world and bpy.context.scene.world.node_tree:
        layout(bpy.context.scene.world.node_tree)
        count += 1
    print("@@LAYOUT@@ %d trees placed" % count)


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    rgb, height = bake()
    img = write_exr(rgb, height)
    build(img)
    add_volume(bpy.context.scene, img, falloff_group(bpy.context.scene))
    annotate(bpy.context.scene)
    layout_everything()
    bpy.ops.wm.save_as_mainfile(filepath=BLEND)
    print("@@SAVED@@", BLEND)
    scene = bpy.context.scene
    scene.render.filepath = os.path.join(HERE, "preview.png")
    bpy.ops.render.render(write_still=True)
    print("@@RENDER@@", scene.render.filepath)

    # the same pins, from the camera that was framed on them
    keep = scene.camera
    scene.camera = bpy.data.objects["PinsCamera"]
    scene.render.resolution_x, scene.render.resolution_y = 1000, 600
    scene.render.filepath = os.path.join(HERE, "preview_pins.png")
    bpy.ops.render.render(write_still=True)
    print("@@RENDER@@", scene.render.filepath)
    scene.camera = keep


main()
