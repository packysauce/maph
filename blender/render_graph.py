"""The claim graph, photographed.

Run:  blender -b --factory-startup -P blender/render_graph.py -- [--out DIR] [--show-unmarked] [--engine NAME]

Uses the extension's own `claim_graph()`, so what appears here is what the registry says: depth from
`ClaimSpec::needs`, colour from the subject marker. This file adds only a camera, lights and a floor.

What was measured, each after a render that looked wrong:

* **Workbench draws the struts; EEVEE does not.** An EEVEE frame showed all 214 nodes and none of the 26
  dependencies -- a strut is a six-sided tube whose end caps are 0.003 m² at the ends of a 21 m cylinder, thin
  geometry that renderer drops. The dependencies *are* the picture, so Workbench is the default and takes about a
  second a shot. `--engine CYCLES` exists for real light transport instead of speed.
* **Colour has to ride on `object.color`.** Workbench's MATERIAL mode ignores emission strength entirely and
  flattens every node to grey, so the palette comes from `color_type='OBJECT'`, fed from the same
  `SUBJECT_COLOURS` table the materials use. Under Cycles the materials carry it instead.
* **No backing plates, no tier frames.** A filled plate per subject rendered as an opaque fence that swallowed the
  wall behind it. Replacing it with a rectangular outline per depth block was worse: twenty-six boxes drawn in
  perspective read as a spreadsheet, not an argument. Regions come from colour and spacing alone.
* **Text size is a solved quantity, not a guess.** At the framing distance this scene ends up at, one world unit
  projects to about 26 pixels, so a font curve at Blender's default `size = 1.0` arrives 26 px tall and reads as a
  smudge. Three earlier attempts at labels failed for three different reasons -- mirrored (wrong track axis),
  edge-on (never rotated), smeared (too small) -- and only the last one is a styling choice. Labels below are sized
  from the projection itself and then verified by pixel height.
* **Layout: subjects as columns of one shared wall.** A ring put 189 foundations on one circle where they read as
  beads with their edges crossing the middle as noise. A wide lattice spread 194 units across, which a 16:9 frame
  could only hold by pulling back until every node was two pixels. Hexagonal petals scattered the dependencies
  across empty air. Columns keep every subject contiguous, keep cross-subject edges nearly horizontal, and fill
  the frame at a distance where a claim is still a shape. Depth steps up the face of the wall, so tiers read as
  rows, and claims sit on a hex packing so spacing looks even from any angle.
* **Struts sit in front of the wall**, at y = +0.55 while claims sit at y = 0. At y = 0 half of them disappeared
  behind spheres.
"""

import math
import os
import sys

import bpy
from mathutils import Vector


def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "renders")
    show_unmarked = "--show-unmarked" in argv
    # Cycles is the default now: the nodes are emissive, and only a path tracer makes that mean anything.
    # Workbench stays available with `--engine WORKBENCH` for a one-second playblast.
    engine = "CYCLES"
    for i, a in enumerate(argv):
        if a == "--out" and i + 1 < len(argv):
            out = argv[i + 1]
        if a == "--engine" and i + 1 < len(argv):
            engine = argv[i + 1].upper()
    os.makedirs(out, exist_ok=True)
    return out, show_unmarked, engine


def enable_extension():
    """Load the extension from the repo when it is there, else from the user's install."""
    import importlib.util

    here = os.path.dirname(os.path.abspath(__file__))
    candidates = [
        os.path.join(here, "extension", "maph", "__init__.py"),
        os.path.expanduser(
            "~/Library/Application Support/Blender/5.3/extensions/user_default/maph/__init__.py"
        ),
    ]
    init = next((c for c in candidates if os.path.exists(c)), None)
    if init is None:
        raise RuntimeError("the maph extension is not present at any known path: %s" % candidates)
    spec = importlib.util.spec_from_file_location("maph_ext", init)
    mod = importlib.util.module_from_spec(spec)
    sys.modules["maph_ext"] = mod
    spec.loader.exec_module(mod)
    return mod


def aim_at(obj, target, axis="-Z", up="Y"):
    direction = Vector(target) - obj.location
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = direction.to_track_quat(axis, up)


class Frustum:
    """What one camera can actually see, so framing and type size are solved rather than guessed.

    Projections come from Blender's own `world_to_camera_view`. Deriving half-extents from the sensor instead is a
    trap: `camera.view_frame()` returns **local** coordinates scaled by 1/1.25, not world space, and reading them
    as world gave 0.59 x 0.07 radians for a frame that is really 0.40 x 0.25 -- everything looked outside, and a
    legend got pulled into the middle of the graph.
    """

    def __init__(self, camera_object, scene):
        from bpy_extras.object_utils import world_to_camera_view

        self.cam = camera_object
        self.scene = scene
        self._w2cv = world_to_camera_view
        M = camera_object.matrix_world
        self.origin = Vector(M.translation)
        # `Matrix.col[i]` is a 4-vector; truncating is required or later additions fail on dimension.
        self.right = Vector(M.col[0][:3]).normalized()
        self.up = Vector(M.col[1][:3]).normalized()
        self.forward = -Vector(M.col[2][:3]).normalized()
        self.width_px = scene.render.resolution_x
        self.height_px = scene.render.resolution_y

    def project(self, point):
        uv = self._w2cv(self.scene, self.cam, Vector(point))
        if uv.z <= 0:
            return None
        return uv.x * 2.0 - 1.0, uv.y * 2.0 - 1.0, uv.z

    def inside(self, point, margin=1.0):
        uv = self.project(point)
        return uv is not None and abs(uv[0]) <= margin and abs(uv[1]) <= margin

    def coverage(self, points):
        """Fraction of the given points that land inside the frame.

        One corner test passes while most of the subject hangs off-frame; this asks about all of them.
        """
        if not points:
            return 0.0
        return sum(1 for p in points if self.inside(p, 1.0)) / len(points)

    def pixels_per_unit(self, point):
        """How many screen pixels one world unit occupies at `point`'s depth.

        Measured by projecting the point and one a unit along the camera's right axis, so it accounts for the
        foreshortening of whatever plane the thing actually lies in.
        """
        base = self._w2cv(self.scene, self.cam, Vector(point))
        offset = self._w2cv(self.scene, self.cam, Vector(point) + self.right)
        if base.z <= 0 or offset.z <= 0:
            return 0.0
        return math.hypot((offset.x - base.x) * self.width_px, (offset.y - base.y) * self.height_px)


def add_camera(scene, name, loc, target, lens):
    cam = bpy.data.cameras.new(name)
    cam.lens = lens
    cam.clip_start = 0.1
    cam.clip_end = 4000.0
    obj = bpy.data.objects.new(name, cam)
    scene.collection.objects.link(obj)
    obj.location = loc
    # The wall lives in the XZ plane, so the camera looks along roughly -Y and `aim_at`'s default up of +Y is
    # nearly parallel to its own view direction -- a degenerate track that leaves the frame rolled ~20 degrees.
    # Up must be the axis the tiers climb on.
    aim_at(obj, target, up="Z")
    return obj


def _flat_material(name, rgb, strength=1.0):
    mat = bpy.data.materials.get(name)
    if mat is not None:
        return mat
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    tree = mat.node_tree
    for node in list(tree.nodes):
        tree.nodes.remove(node)
    out = tree.nodes.new("ShaderNodeOutputMaterial")
    emit = tree.nodes.new("ShaderNodeEmission")
    emit.inputs["Color"].default_value = (*rgb, 1.0)
    emit.inputs["Strength"].default_value = strength
    tree.links.new(emit.outputs[0], out.inputs["Surface"])
    return mat


SHOW_UNMARKED = False
ENGINE = "BLENDER_WORKBENCH"
STRUT_Y = 0.55
FUNCTION_TIER_Z = 24.0   # above every claim tier; the web hangs over the argument


def _icosphere(mesh, radius):
    phi = (1.0 + 5.0 ** 0.5) / 2.0
    raw = [
        (-1, phi, 0), (1, phi, 0), (-1, -phi, 0), (1, -phi, 0),
        (0, -1, phi), (0, 1, phi), (0, -1, -phi), (0, 1, -phi),
        (phi, 0, -1), (phi, 0, 1), (-phi, 0, -1), (-phi, 0, 1),
    ]
    norm = (1.0 + phi * phi) ** 0.5
    verts = [(x / norm * radius, y / norm * radius, z / norm * radius) for x, y, z in raw]
    faces = [
        (0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 11), (1, 5, 9),
        (5, 11, 4), (11, 7, 2), (7, 1, 8), (3, 9, 4), (3, 4, 2),
        (3, 2, 6), (3, 6, 8), (3, 8, 1), (3, 1, 9), (4, 9, 5),
        (2, 4, 6), (6, 2, 7), (8, 6, 10), (10, 8, 1), (10, 1, 9),
    ]
    mesh.from_pydata(verts, [], faces)
    mesh.update()


def _strut_mesh(mesh, length, radius, steps=6):
    bottom, top = [], []
    for i in range(steps):
        t = 2.0 * math.pi * i / steps
        bottom.append((math.cos(t) * radius, math.sin(t) * radius, 0.0))
        top.append((math.cos(t) * radius, math.sin(t) * radius, length))
    faces = []
    for i in range(steps):
        j = (i + 1) % steps
        faces.append((i, j, steps + j, steps + i))
    faces.append(tuple(reversed(range(steps))))
    faces.append(tuple(range(steps, 2 * steps)))
    mesh.from_pydata(bottom + top, [], faces)
    mesh.update()


def layout(graph, cell=1.05, gap=0.5, block_gap=2.8):
    """One vertical column per subject, all sharing a plane; depth becomes a stacked block inside it.

    Within a block the claims sit on a hex packing -- alternate rows offset by half a pitch -- so the spacing reads
    as even from any angle rather than as a grid seen askew. Each depth tier gets its own near-square block, so a
    tier of 56 foundations reads as a slab and a tier of 3 reads as three nodes: the shape carries the count
    without a label having to say it.
    """
    claims = [c for c in graph["claims"] if SHOW_UNMARKED or c["subject"]]
    buckets = {}
    for claim in claims:
        buckets.setdefault(claim["subject"] or "Unmarked", []).append(claim)
    ordered = sorted(buckets.items(), key=lambda kv: (-len(kv[1]), kv[0]))

    positions, blocks = {}, {}
    x_cursor = 0.0
    for subject, group in ordered:
        depths = sorted({c["depth"] for c in group})
        widest = max(sum(1 for c in group if c["depth"] == d) for d in depths)
        cols = max(1, round(math.sqrt(widest)))
        width = cols * (cell + gap) - gap
        row_height = (cell + gap) * 0.88

        z_cursor = 0.0
        for depth in depths:
            members = sorted([c for c in group if c["depth"] == depth], key=lambda c: c["name"])
            rows = math.ceil(len(members) / cols)
            for slot, claim in enumerate(members):
                col = slot % cols
                row = slot // cols
                stagger = (row % 2) * (cell + gap) / 2.0 if cols > 1 else 0.0
                # Rows fill bottom-up and the last one is partial: 56 claims over 8 columns is seven full rows,
                # but 46 is five full plus four -- centred or top-aligned, that ragged edge tilts the whole
                # column's mean height and a level wall photographs as descending. Anchor every tier to its own
                # floor so all columns share one baseline.
                positions[claim["name"]] = (
                    x_cursor + col * (cell + gap) + stagger,
                    0.0,
                    z_cursor + row * row_height,
                )
            z_cursor += rows * row_height + block_gap
        blocks[subject] = (x_cursor, x_cursor + width, z_cursor - block_gap)
        x_cursor += width + gap * 4.2

    xs = [p[0] for p in positions.values()]
    zs = [p[2] for p in positions.values()]
    cx, cz = (min(xs) + max(xs)) / 2.0, (min(zs) + max(zs)) / 2.0
    # The function web rides its own tier above every claim tier: one row, name order, so a call
    # edge like `lorenz_step -> lorenz_drift` draws as a horizontal strut over the argument.
    # Its height is measured against the CENTRED wall, not the raw stack: parked at a fixed 24 while the
    # claims sit at ±7.6, the web dragged every camera aim point into the gap between them and the hero shot
    # looked rolled when it was only aimed at nothing.
    functions = graph.get("functions", [])
    function_positions = {}
    if functions:
        span = len(functions) * (cell + gap)
        top_of_wall = max(p[2] for p in positions.values())
        tier_z = top_of_wall + 6.0
        for index, fn in enumerate(sorted(functions, key=lambda f: f["name"])):
            function_positions[fn["name"]] = (index * (cell + gap) - span / 2.0, 0.0, tier_z)

    shifted = {k: (v[0] - cx, v[1], v[2] - cz) for k, v in positions.items()}
    moved = {k: (v[0] - cx, v[1] - cx, v[2] - cz) for k, v in blocks.items()}
    return shifted, moved, function_positions


def build_nodes(maph, coll, positions, claims_by_name, base_radius=0.34, function_positions=None):
    """Turn the layout into spheres. No plates, no frames: colour and spacing do the grouping.

    Function nodes ride the top tier in bone white: they are vocabulary, not propositions, and
    the colour says so without a legend having to."""
    for name, location in positions.items():
        claim = claims_by_name[name]
        mesh = bpy.data.meshes.new(name)
        _icosphere(mesh, base_radius)
        obj = bpy.data.objects.new(name, mesh)
        obj.location = location
        obj["maph_subject"] = claim["subject"] or ""
        obj["maph_depth"] = claim["depth"]
        obj["maph_says"] = claim.get("says") or ""
        rgb = maph.SUBJECT_COLOURS.get(claim["subject"], maph.UNMARKED_COLOUR)
        obj.data.materials.append(_material_for(maph, claim["subject"]))
        obj.color = (rgb[0], rgb[1], rgb[2], 1.0)
        coll.objects.link(obj)

    for name, location in (function_positions or {}).items():
        mesh = bpy.data.meshes.new(name)
        _icosphere(mesh, base_radius * 1.25)
        obj = bpy.data.objects.new(name, mesh)
        obj.location = location
        obj["maph_function"] = True
        strength = 6.0 if ENGINE == "CYCLES" else 1.0
        mat = _flat_material("wb_function", (0.92, 0.93, 0.96), strength)
        obj.data.materials.append(mat)
        obj.color = (0.92, 0.93, 0.96, 1.0)
        coll.objects.link(obj)


def connect_functions(graph, coll, function_positions, radius=0.06):
    """Strut the call edges (solid) and bound edges (thinner) of the function web."""
    drawn = 0
    by_index = {index: fn["name"] for index, fn in enumerate(graph.get("functions", []))}
    for index, fn in enumerate(graph.get("functions", [])):
        for target in fn.get("calls", []):
            a, b = fn["name"], by_index.get(target, "")
            if a in function_positions and b in function_positions:
                _strut(coll, a, b, function_positions[a], function_positions[b], radius, (0.95, 0.95, 0.85))
                drawn += 1
        for target in fn.get("bounds", []):
            a, b = fn["name"], by_index.get(target, "")
            if a in function_positions and b in function_positions:
                _strut(coll, a, b, function_positions[a], function_positions[b], radius * 0.5, (0.55, 0.6, 0.75))
                drawn += 1
    return drawn


def _strut(coll, a, b, pa, pb, radius, rgb):
    import math as _m
    from mathutils import Vector as V
    va, vb = V(pa), V(pb)
    direction = vb - va
    length = direction.length
    if length < 1e-6:
        return
    mesh = bpy.data.meshes.new(f"{a}->{b}")
    _strut_mesh(mesh, length, radius)
    obj = bpy.data.objects.new(f"{a}->{b}", mesh)
    obj.location = va
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = direction.to_track_quat("Z", "Y")
    obj.data.materials.append(_flat_material(f"fstrut_{a}_{b}", rgb, 0.9))
    obj.color = (*rgb, 1.0)
    coll.objects.link(obj)


def _material_for(maph, subject):
    """Emission under Cycles, plain diffuse elsewhere -- Workbench ignores strength and would show grey.

    Both paths read the same `SUBJECT_COLOURS`, so switching engine cannot silently recolour a subject.
    """
    key = subject or "Unmarked"
    if ENGINE == "CYCLES":
        return maph._material(subject, strength=1.6)
    rgb = maph.SUBJECT_COLOURS.get(subject, maph.UNMARKED_COLOUR)
    return _flat_material("wb_" + key.replace(" ", "_").replace("&", "and"), rgb, 1.0)


def connect(maph, graph, coll, positions, claims_by_name, radius=0.07):
    """Strut every dependency between the laid-out positions, offset in front of the wall.

    Edges whose endpoint was filtered out are counted and skipped rather than guessed at: an unmarked claim is
    absent from the picture, and inventing a place for it would draw a relationship the registry never declared.
    """
    drawn = skipped = 0
    for source_index, target_index in graph["edges"]:
        if source_index >= len(graph["claims"]) or target_index >= len(graph["claims"]):
            skipped += 1
            continue
        a = graph["claims"][source_index]["name"]
        b = graph["claims"][target_index]["name"]
        if a not in positions or b not in positions:
            skipped += 1
            continue
        pa = Vector((positions[a][0], STRUT_Y, positions[a][2]))
        pb = Vector((positions[b][0], STRUT_Y, positions[b][2]))
        direction = pb - pa
        length = direction.length
        if length < 1e-6:
            skipped += 1
            continue
        mesh = bpy.data.meshes.new(f"{a}->{b}")
        _strut_mesh(mesh, length, radius)
        obj = bpy.data.objects.new(f"{a}->{b}", mesh)
        obj.location = pa
        obj.rotation_mode = "QUATERNION"
        obj.rotation_quaternion = direction.to_track_quat("Z", "Y")
        obj["maph_from"] = a
        obj["maph_to"] = b
        subject = claims_by_name[a]["subject"]
        rgb = maph.SUBJECT_COLOURS.get(subject, maph.UNMARKED_COLOUR)
        bright = tuple(min(1.0, channel * 1.35 + 0.20) for channel in rgb)
        obj.data.materials.append(_flat_material(
            "strut_" + (subject or "Unmarked").replace(" ", "_").replace("&", "and"), bright, 1.0))
        obj.color = (*bright, 1.0)
        coll.objects.link(obj)
        drawn += 1
    return drawn, skipped


def label_columns(maph, coll, blocks, claims_by_name, frustum, max_px=46.0):
    """Name each subject column, sized from the projection so it is actually readable.

    `max_px` is a cap, not the size: the width available is the column's own span in world units, and the label
    must fit inside it or eight names collide into one line of mush -- which is what a fixed 46 px cap-height
    produced. Size is therefore `min(cap-by-width, wanted)`, measured through the camera at the label's depth.
    """
    zs = [p[2] for p in blocks.values()]
    floor_z = min(zs) - 2.6
    made = []
    for subject, (x0, x1, top_z) in sorted(blocks.items()):
        count = sum(1 for claim in claims_by_name.values()
                    if (claim["subject"] or "Unmarked") == subject)
        centre_x = (x0 + x1) / 2.0
        position = Vector((centre_x, 0.0, floor_z))
        eye = frustum.origin - position
        ppu = frustum.pixels_per_unit(position)
        if ppu <= 0:
            continue
        # A font `size` of S renders capitals about 0.7*S tall and the whole string roughly 0.55*S per character,
        # so fitting "Number theory   56" (16 glyphs) inside a column of width w needs size ~ w / (0.55 * len).
        room = (x1 - x0) * 0.92
        by_width = room / (0.55 * max(len(subject) + 4, 8))
        by_cap = max_px / (ppu * 0.7)
        size = min(by_width, by_cap)
        curve = bpy.data.curves.new("col_" + subject, 'FONT')
        curve.body = f"{subject}   {count}"
        curve.size = size
        curve.align_x = 'CENTER'
        if ENGINE == "CYCLES":
            # a hair of depth keeps thin glyphs from aliasing away in the path tracer
            curve.extrude = 0.02
        obj = bpy.data.objects.new("maphColumn_" + subject.replace(" ", "_").replace("&", "and"), curve)
        rgb = maph.SUBJECT_COLOURS.get(subject if subject in maph.SUBJECT_COLOURS else None,
                                       maph.UNMARKED_COLOUR)
        bright = tuple(min(1.0, channel * 0.9 + 0.42) for channel in rgb)
        # 40 under Cycles: a text curve is a hair-thin emitter seen from ~85 units, and anything weaker lands
        # below AgX's toe, which is how seven of eight labels simply were not in the image.
        strength = 40.0 if ENGINE == "CYCLES" else 1.6
        obj.data.materials.append(_flat_material("labelMat_" + subject, bright, strength))
        obj.color = (*bright, 1.0)
        obj.location = position
        obj.rotation_mode = "QUATERNION"
        # The text draws in the local XY plane, so its reading-up must be mapped to world +Z. `to_track_quat`
        # takes (track-to-view, up-hint): asking the local Y to point at the lens aimed the glyphs at the camera
        # but left them upside-down and mirrored -- which is what rendered as dashes across the bottom of every
        # Cycles frame. Track Z toward the eye, keep Y up.
        obj.rotation_quaternion = eye.normalized().to_track_quat("Z", "Y")
        coll.objects.link(obj)
        made.append((subject, round(size * ppu)))
    print("@@LABELS@@ %s" % ", ".join("%s=%dpx" % kv for kv in made))
    return made



def wire_constraints(coll, graph):
    """Turn the declared conservation laws into rigid-body constraints between claim nodes.

    The mapping is read from the registry rather than invented here: a law whose quantity is `winding` fixes a
    turn count -- that is a hinge; `demand` conserved over a walk slides along the edge; `zeros minus poles`
    balanced against a compactification is fixed, because the books must not move. An edge whose endpoint claims
    name no law gets a spring whose breaking threshold is the one thing a violated balance can show at frame 1.

    The API shape was probed, not remembered (5.3 headless): `world_add()` leaves `constraints` None until a
    collection is assigned, and a constraint lives on an EMPTY object's `rigid_body_constraint`, not via
    `constraints.objects.new`.
    """
    if bpy.context.scene.rigidbody_world is None:
        bpy.ops.rigidbody.world_add()
    world = bpy.context.scene.rigidbody_world
    if world is None:
        return (0, 0)
    # probed on 5.3 headless: `rigid_body` stays None until BOTH collections exist and the body is linked into
    # the colliders one -- assigning the property afterwards works, before it does not.
    if world.constraints is None:
        holder = bpy.data.collections.new("maphConstraints")
        world.constraints = holder
    else:
        holder = world.constraints
    if getattr(world, "collection", None) is None:
        bodies_coll = bpy.data.collections.new("maphColliders")
        # the colliders collection must be linked into the scene or its objects evaluate at identity matrices
        bpy.context.scene.collection.children.link(bodies_coll)
        world.collection = bodies_coll
    else:
        bodies_coll = world.collection
    kinds = {"winding": "HINGE", "demand": "SLIDER", "zeros minus poles": "FIXED"}
    laws = {law["claim"]: law for law in graph.get("laws", [])}

    # every claim node becomes a passive body: the wall holds still while the web settles against it
    bodies = 0
    for obj in [o for o in coll.objects if o.type == "MESH" and "->" not in o.name]:
        # relink into the collider collection, then the property exists
        for other in list(obj.users_collection):
            other.objects.unlink(obj)
        bodies_coll.objects.link(obj)
        try:
            obj.rigid_body.type = "PASSIVE"
            obj.rigid_body.collision_shape = "SPHERE"
            obj.rigid_body.mass = 0.05
            bodies += 1
        except Exception:
            pass

    # index struts by their endpoints' positions: a strut spans exactly two claim spheres.
    # Read from the COLLIDERS collection, because the body pass relinked every claim out of `coll`.
    claims = [o for o in bodies_coll.objects if o.type == "MESH" and "->" not in o.name]
    bpy.context.view_layer.update()
    made = 0
    failed = []
    for strut in [o for o in coll.objects if "->" in o.name]:
        ends = _spanned_by(strut, claims)
        if len(ends) != 2:
            failed.append((strut.name, len(ends)))
            continue
        kind = "GENERIC_SPRING"
        law_name = ""
        for claim, law in laws.items():
            if claim in strut.name or any(claim == e.name for e in ends):
                kind = kinds.get(law["quantity"], "GENERIC_SPRING")
                law_name = claim
                break
        con_ob = bpy.data.objects.new(f"joint_{strut.name}", None)
        holder.objects.link(con_ob)
        rbc = con_ob.rigid_body_constraint
        rbc.type = kind
        rbc.object1, rbc.object2 = ends[0], ends[1]
        if kind == "GENERIC_SPRING":
            rbc.use_spring_x = rbc.use_spring_y = rbc.use_spring_z = True
            rbc.spring_stiffness_x = 8.0
            rbc.use_breaking = True
            rbc.breaking_threshold = 4.0 if law_name else 1.5
        made += 1
    print("@@PHYSICS@@ %d bodies, %d constraints (%d laws registered)" % (
        bodies, made, len(laws)))
    return (made, bodies)


def _spanned_by(strut, claims, tolerance=0.7):
    """The two claim spheres a strut joins, by its own local +Z axis in world space."""
    origin = strut.matrix_world.translation
    top = strut.matrix_world @ Vector((0.0, 0.0, strut.dimensions.z if strut.dimensions.z > 0.01 else 1.0))
    near = []
    for c in claims:
        centre = c.matrix_world.translation
        for end in (origin, top):
            if (centre - end).length < tolerance:
                near.append(c)
                break
    # dedupe preserving order
    seen, out = set(), []
    for c in near:
        if c.name not in seen:
            seen.add(c.name)
            out.append(c)
    return out[:2]


def configure_cycles(scene):
    """Cycles on the Metal device, at the preset the rendering skill prescribes for a final still.

    Adaptive sampling first and samples second: raising `samples` alone is the least efficient lever, while
    threshold 0.01 plus denoising with albedo+normal passes is what makes an emissive-field image clean.
    Fireflies come from small bright emitters against a dark world -- exactly this scene -- so indirect light
    gets clamped rather than chased with more samples.
    """
    prefs = bpy.context.preferences.addons.get("cycles")
    if prefs is not None:
        cp = prefs.preferences
        for backend in ("METAL", "OPTIX", "CUDA", "HIP", "ONEAPI"):
            try:
                cp.compute_device_type = backend
                break
            except Exception:
                continue
        cp.get_devices_for_type(cp.compute_device_type)
        for dev in cp.devices:
            dev.use = True
        gpu = any(dev.type != "CPU" and dev.use for dev in cp.devices)
        scene.cycles.device = "GPU" if gpu else "CPU"
        print("@@DEVICE@@ %s on %s" % (scene.cycles.device, cp.compute_device_type))
    else:
        scene.cycles.device = "CPU"
        print("@@DEVICE@@ CPU (no cycles addon prefs)")
    cy = scene.cycles
    cy.samples = 512
    cy.use_adaptive_sampling = True
    cy.adaptive_threshold = 0.01
    cy.use_denoising = True
    try:
        cy.denoiser = "OPENIMAGEDENOISE"
        cy.denoising_input_passes = "RGB_ALBEDO_NORMAL"
    except TypeError:
        pass
    cy.max_bounces = 8
    cy.diffuse_bounces = 4
    cy.glossy_bounces = 4
    cy.transmission_bounces = 8
    cy.volume_bounces = 2
    # 5.3 renamed the firefly clamp: `clamp_indirect` is gone, and the pair defaults to unlimited.
    cy.sample_clamp_direct = 10.0
    cy.sample_clamp_indirect = 8.0
    try:
        cy.use_light_tree = True
    except AttributeError:
        pass
    # persistent data pays off across the four cameras, which share every mesh
    scene.render.use_persistent_data = True
    # AgX over Standard: the nodes are emission at strength 1.6-2.6 against a near-black world, and Standard
    # clips those highlights into featureless white while AgX keeps the subject hues separable.
    vt_props = scene.view_settings.bl_rna.properties
    for prop, wanted in (
        ("view_transform", ("AgX", "Filmic", "Standard")),
        ("look", ("AgX - Punchy", "Medium High Contrast", "None")),
    ):
        valid = [i.identifier for i in vt_props[prop].enum_items]
        for pick in wanted:
            if pick in valid:
                setattr(scene.view_settings, prop, pick)
                break


def configure_workbench(scene):
    """The flat-review look: object colours, cavity shading, no lighting accuracy."""
    shading = scene.display.shading
    shading.light = 'STUDIO'
    shading.color_type = 'OBJECT'
    shading.show_shadows = False
    shading.show_cavity = True
    shading.background_type = 'WORLD'
    shading.show_object_outline = False
    try:
        shading.cavity_type = 'POSITIVE'
        shading.cavity_ridge_factor = 0.5
    except Exception:
        pass
    scene.display.render_aa = '8'


def configure_engine_shading(scene, engine, maph):
    """Colour has to ride on whatever the engine actually reads, and brightness is engine-specific.

    Workbench's MATERIAL mode ignores emission strength entirely and flattens every node to grey, so there the
    palette lives on `object.color`. Cycles is the opposite: it renders materials and never looks at
    `object.color`, so the same scene would arrive as one uniform clay -- which is exactly what the first Cycles
    frame did, because a strength-1.0 emitter seen from 85 units away is a *dim* white dot, not a glowing claim.

    So under Cycles the nodes get real emission (subject colour, bright), the struts become diffuse structure
    rather than more light sources, and two area lights give the wall depth instead of twenty-nine flat dots on
    black. The palette comes from `maph.SUBJECT_COLOURS` -- the same table the extension colours with -- because
    a second copy of eight hues is exactly the kind of hand-kept list this crate exists to delete.
    """
    if engine == "BLENDER_WORKBENCH":
        configure_workbench(scene)
        return
    palette = dict(maph.SUBJECT_COLOURS)
    unmarked = maph.UNMARKED_COLOUR
    for obj in bpy.data.collections["maphGraph"].objects:
        if obj.type != "MESH":
            continue
        subject = obj.get("maph_subject") or ""
        rgb = palette.get(subject, unmarked)
        strut = "->" in obj.name
        for slot in obj.material_slots:
            tree = getattr(slot.material, "node_tree", None) if slot.material else None
            if tree is None:
                continue
            emit = next((n for n in tree.nodes if n.type == "EMISSION"), None)
            if emit is None:
                continue
            if strut:
                # an edge is structure: diffuse, lit by the room, so it separates from its own endpoints
                bsdf = tree.nodes.new("ShaderNodeBsdfPrincipled")
                bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
                bsdf.inputs["Roughness"].default_value = 0.6
                tree.links.new(bsdf.outputs[0], next(
                    n for n in tree.nodes if n.type == "OUTPUT_MATERIAL").inputs["Surface"])
                tree.nodes.remove(emit)
            else:
                emit.inputs["Color"].default_value = (*rgb, 1.0)
                # marked claims glow; unmarked sentences stay dim so they read as ground
                # 6.0 not 24: at 85 units a 0.34 m sphere is ~18 px wide, and AgX rolls bright emission
                # into white — the subject hues only survive while the emitters stay under the shoulder.
                emit.inputs["Strength"].default_value = 6.0 if subject in palette else 1.2

    # Two area lights rake across the wall: the tiers need shading gradients to read as depth.
    key = bpy.data.lights.new("Key", 'AREA')
    key.energy, key.size, key.color = 90_000.0, 90.0, (0.72, 0.82, 1.0)
    key_obj = bpy.data.objects.new("Key", key)
    scene.collection.objects.link(key_obj)
    key_obj.location = (-30.0, -70.0, 55.0)
    aim_at(key_obj, (0.0, 0.0, 12.0))
    fill = bpy.data.lights.new("Fill", 'AREA')
    fill.energy, fill.size, fill.color = 40_000.0, 120.0, (1.0, 0.55, 0.85)
    fill_obj = bpy.data.objects.new("Fill", fill)
    scene.collection.objects.link(fill_obj)
    fill_obj.location = (55.0, -60.0, 8.0)
    aim_at(fill_obj, (0.0, 0.0, 8.0))


# Kept so an import of this file does not break on a name other code may already reference.
SUBJECT_COLOURS_BY_ENGINE = {}
UNMARKED_BY_ENGINE = (0.40, 0.43, 0.50)


def main():
    global SHOW_UNMARKED, ENGINE
    out, SHOW_UNMARKED, ENGINE = parse_args()
    maph = enable_extension()
    graph = maph.claim_graph()
    claims_by_name = {claim["name"]: claim for claim in graph["claims"]}

    scene = bpy.context.scene
    default = bpy.data.objects.get("Cube")
    if default is not None:
        bpy.data.objects.remove(default, do_unlink=True)

    coll = bpy.data.collections.new("maphGraph")
    scene.collection.children.link(coll)
    positions, blocks, function_positions = layout(graph)
    build_nodes(maph, coll, positions, claims_by_name,
                function_positions=function_positions)
    fdrawn = connect_functions(graph, coll, function_positions)
    drawn, skipped = connect(maph, graph, coll, positions, claims_by_name)
    # constraints come LAST: they span claim struts, which must exist before anything tries to match them
    wire_constraints(coll, graph)
    print("@@FUNCTIONS@@ %d nodes, %d edges" % (len(function_positions), fdrawn))
    print("@@GRAPH@@ %d claims placed, %d dependencies drawn, %d edges skipped" % (
        len(positions), drawn, skipped))

    xs = [p[0] for p in positions.values()] + [p[0] for p in function_positions.values()]
    ys = [p[1] for p in positions.values()]
    zs = [p[2] for p in positions.values()] + [p[2] for p in function_positions.values()]
    centre = Vector(((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2, (min(zs) + max(zs)) / 2))
    span_x, span_z = max(xs) - min(xs), max(zs) - min(zs)
    print("@@BOUNDS@@ x %.1f z %.1f" % (span_x, span_z))

    world = bpy.data.worlds.new("GraphWorld")
    world.use_nodes = True
    bg = world.node_tree.nodes["Background"]
    bg.inputs[0].default_value = (0.013, 0.011, 0.026, 1)
    scene.world = world

    scene.render.engine = ENGINE
    if ENGINE == "CYCLES":
        configure_cycles(scene)
    elif ENGINE == "BLENDER_WORKBENCH":
        configure_workbench(scene)
    scene.render.resolution_x, scene.render.resolution_y = 1920, 1200

    corners = [Vector((x, 0.0, z)) for x in (-span_x / 2, span_x / 2) for z in (-span_z / 2, span_z / 2)]
    # A longer lens from farther back: at 40 mm and ~1.2 wall-widths the near third of the wall is half again as
    # far from the camera as the centre, and that perspective wedge is what made a level wall read as descending.
    # 70 mm from two widths out flattens it while the coverage loop below still guarantees the whole thing fits.
    # The x component must be ZERO for a wall in the XZ plane to photograph level: any sideways offset gives the
    # camera's right axis a z component (+0.06 measured), and then a horizontal row of nodes slopes ~65 px across
    # the frame -- perspective keystone, not a rolled camera, and invisible in CamFront which is dead-on.
    # A three-quarter view without the slope comes from the ANGLE at the ends, so keep hero straight and let
    # CamAngle carry the drama.
    hero_dir = Vector((0.0, -0.95, 0.31)).normalized()
    hero = add_camera(scene, "CamHero", tuple(centre + hero_dir * span_x * 1.55), tuple(centre), lens=70)
    scene.camera = hero
    bpy.context.view_layer.update()
    frustum = Frustum(hero, scene)
    cover = frustum.coverage(corners)
    for _ in range(24):
        if cover >= 0.99:
            break
        hero.location = hero.location + hero_dir * span_x * 0.05
        bpy.context.view_layer.update()
        frustum = Frustum(hero, scene)
        cover = frustum.coverage(corners)
    distance = (hero.location - centre).length
    print("@@FRAMING@@ hero coverage %.2f at distance %.1f (%.2f x widths)" % (
        cover, distance, distance / span_x))

    # Labels are sized against the settled camera, so they cannot be wrong for the shot they annotate.
    label_columns(maph, coll, blocks, claims_by_name, frustum)

    add_camera(scene, "CamFront", tuple(centre + Vector((0, -1, 0.04)).normalized() * distance),
               tuple(centre), lens=40)
    add_camera(scene, "CamAngle", tuple(centre + Vector((-0.42, -0.87, 0.26)).normalized() * distance),
               tuple(centre), lens=40)
    add_camera(scene, "CamTop", tuple(centre + Vector((0.001, -0.28, 1)).normalized() * distance * 0.85),
               tuple(centre), lens=40)

    configure_engine_shading(scene, ENGINE, maph)

    shots = [("CamHero", "graph_hero.png"), ("CamFront", "graph_front.png"),
             ("CamAngle", "graph_angle.png"), ("CamTop", "graph_top.png")]
    for cam_name, filename in shots:
        scene.camera = bpy.data.objects[cam_name]
        scene.render.filepath = os.path.join(out, filename)
        bpy.ops.render.render(write_still=True)
        print(f"@@SHOT@@ {os.path.join(out, filename)}")

    blend = os.path.join(out, "graph.blend")
    bpy.ops.wm.save_as_mainfile(filepath=blend)
    print(f"@@BLEND@@ {blend}")


if __name__ == "__main__":
    main()
