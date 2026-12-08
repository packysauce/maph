"""maph in Blender.

The work happens in Rust: `maph` is an abi3 wheel built by maturin, and this module only gives Blender a way in.
Nothing here decides anything -- if a node kind is wrong, the exception comes back from Rust naming the node.
"""

bl_info = {
    "name": "maph",
    "blender": (4, 2, 0),
    "category": "Development",
}

import bpy


def _rust_module():
    """The compiled module, loaded by path rather than by name.

    The wheel and this extension are both called `maph`, and Blender's own import order makes that fatal. An
    extension is imported as ``bl_ext.<repo>.maph``, so a plain ``import maph`` inside it looks for a *top-level*
    `maph` -- and the only top-level candidate is this package's directory when it sits on the path, which it does
    after `extension install-file`. So `_rust.by_subject()` calls `by_subject` in this file, forever, until the
    recursion limit trips. That is what happened here with the wheel present and the registry readable.

    Even without the shadowing there is nothing to find: Blender unpacks a wheel into
    `extensions/.local/lib/pythonX.Y/site-packages` only when the **running** process installs it. A headless run,
    or an install done by the CLI, leaves that directory empty, so the bare ``import maph`` raised
    `ModuleNotFoundError` and the extension refused to enable at all.

    So the search is explicit: every plausible place the compiled module can be, keyed on the `.so`/`.pyd` itself
    instead of a package name that this file also claims. The result is cached because `bpy` re-runs this file on
    every addon refresh.
    """
    cached = globals().get("_RUST")
    if cached is not None:
        return cached

    import glob
    import importlib.util
    import os
    import sys
    import sysconfig
    import zipfile

    here = os.path.dirname(os.path.abspath(__file__))
    lib_glob = "maph.abi3.so" if os.name != "nt" else "maph*.pyd"

    # Where a shared object can land: the purelib Blender would have unpacked wheels into, its own bundled Python,
    # anything already on the path, and finally the extension's own bundled wheel.
    # The extension's own bundled wheel wins over anything already unpacked: `extensions/.local` is shared
    # across versions keyed by filename, and a stale 0.1.1 `.so` sitting there silently outranks a fresh build.
    roots = [os.path.join(here, "wheels")]
    try:
        roots.append(sysconfig.get_paths()["purelib"])
    except Exception:  # noqa: BLE001 - a stripped sysconfig is not worth failing the load over
        pass
    roots.extend(entry for entry in sys.path if entry)
    candidates = []
    for root in roots:
        if not root:
            continue
        candidates.append(os.path.join(root, "maph", lib_glob))
        candidates.append(os.path.join(root, lib_glob))

    # A bundled wheel is extracted into temp *first* when its version beats every loose candidate:
    # the loose copies under extensions/.local are keyed by filename and can lag the extension itself.
    def _wheel_version(path):
        try:
            return tuple(int(part) for part in os.path.basename(path).split("-")[1].split(".")[:3])
        except Exception:  # noqa: BLE001
            return ()

    bundled = sorted(glob.glob(os.path.join(here, "wheels", "maph-*.whl")), key=_wheel_version, reverse=True)
    if bundled:
        try:
            with zipfile.ZipFile(bundled[0]) as archive:
                inner = [n for n in archive.namelist() if n.endswith(("maph.abi3.so", ".pyd"))]
                if inner:
                    extract_to = os.path.join(os.path.dirname(os.path.abspath(bpy.app.tempdir)), "maph_wheel")
                    os.makedirs(extract_to, exist_ok=True)
                    target = os.path.join(extract_to, os.path.basename(inner[0]))
                    with open(target, "wb") as handle:
                        handle.write(archive.read(inner[0]))
                    candidates.insert(0, target)
        except Exception:  # noqa: BLE001 - fall through to the loose candidates
            pass

    module = None
    error = None
    for pattern in candidates:
        for path in glob.glob(pattern):
            # A directory named `maph` on the path is *this* package, not the wheel. Loading it would bind
            # `_rust` to ourselves and make every call recurse; only a shared object counts as the Rust module.
            if os.path.isdir(path) or not path.lower().endswith((".so", ".pyd")):
                continue
            try:
                # The name has to be `maph`: pyo3 emits `PyInit_maph`, and CPython derives the init symbol from
                # whatever name the spec carries. A private alias fails with "does not define module export
                # function", which reads like a broken build and is not one.
                spec = importlib.util.spec_from_file_location("maph", path)
                if spec is None or spec.loader is None:
                    continue
                loaded = importlib.util.module_from_spec(spec)
                sys.modules["maph"] = loaded
                spec.loader.exec_module(loaded)
                if not hasattr(loaded, "claim_graph"):
                    # an older wheel than this extension expects: keep looking, don't bind to it
                    sys.modules.pop("maph", None)
                    error = ImportError(f"{path} predates claim_graph; reinstall the extension")
                    continue
                module = loaded
                break
            except Exception as exc:  # noqa: BLE001 - keep looking; report the last failure
                del sys.modules["maph"]
                error = exc
        if module is not None:
            break

    # Nothing unpacked: read the `.so` straight out of the bundled wheel. This is what makes a headless render work
    # without going through the GUI installer first.
    if module is None:
        wheel_dir = os.path.join(here, "wheels")
        for wheel in sorted(glob.glob(os.path.join(wheel_dir, "maph-*.whl"))):
            try:
                with zipfile.ZipFile(wheel) as archive:
                    inner = [n for n in archive.namelist() if n.endswith(("maph.abi3.so", ".pyd"))]
                    if not inner:
                        continue
                    extract_to = os.path.join(
                        os.path.dirname(os.path.abspath(bpy.app.tempdir)), "maph_wheel"
                    )
                    os.makedirs(extract_to, exist_ok=True)
                    target = os.path.join(extract_to, os.path.basename(inner[0]))
                    with open(target, "wb") as handle:
                        handle.write(archive.read(inner[0]))
                spec = importlib.util.spec_from_file_location("maph", target)
                loaded = importlib.util.module_from_spec(spec)
                sys.modules["maph"] = loaded
                spec.loader.exec_module(loaded)
                module = loaded
                break
            except Exception as exc:  # noqa: BLE001
                sys.modules.pop("maph", None)
                error = exc

    if module is None:
        detail = f" (last error: {error})" if error else ""
        raise ImportError(
            "the maph Rust module is not available. Build the wheel with `cd crates/maph-py && maturin build "
            "--release --out ../../blender/extension/maph/wheels` and reinstall the extension." + detail
        )

    globals()["_RUST"] = module
    return module


_rust = _rust_module()


def build(graph_json, name="maph"):
    """Build a graph in this session. Returns a sentence from Rust describing what it made."""
    return _rust.build(graph_json, name)


def claims(phrase=None):
    """The crate's claims, filtered. `claims("unit")` in the console."""
    return _rust.claims(phrase)


def claim_graph():
    """The whole argument as data: claims with subject, module, sentence, depth and in-degree, plus the edges.

    Only Rust can produce this. The edges live in `ClaimSpec::needs`, a linker table, so a Python-side walk would
    have to re-parse source to learn what rests on what -- and a name matching no claim would be a silently dead
    link rather than a reported finding. Depth is computed there too, so a scene can put foundations on the floor
    without inventing its own traversal.
    """
    import json

    return json.loads(_rust.claim_graph())


def by_subject(phrase=None):
    """The claims grouped by the subject marker they carry: `[("Algebra", ["SharesOnlyOne", …]), …]`.

    The buckets are the ones the crate declares, not a list kept here -- `subject` is a marker type in Rust, so a
    claim cannot land in a name nobody chose.
    """
    return _rust.by_subject(phrase)


# ------------------------------------------------------------------ the scene side

# One colour per subject, keyed by the names `subject.rs` prints. A subject with no entry gets the fallback rather
# than being dropped, so adding a marker in Rust cannot make a claim invisible.
SUBJECT_COLOURS = {
    "Numbers": (0.98, 0.75, 0.24),
    "Number theory": (0.96, 0.35, 0.42),
    "Algebra": (0.31, 0.76, 0.96),
    "Analysis": (0.45, 0.92, 0.55),
    "Geometry": (0.72, 0.48, 0.98),
    "Units & physics": (0.99, 0.55, 0.20),
    "Picture & tooling": (0.35, 0.85, 0.80),
    "Proof machinery": (0.92, 0.92, 0.95),
}
UNMARKED_COLOUR = (0.40, 0.43, 0.50)

# Layout, in metres. Depth rises along Z, so the graph reads as a structure holding things up; around each level
# the claims are ordered by subject, which is what makes the picture legible from above.
LEVEL_HEIGHT = 1.7
NODE_RADIUS = 0.17
RING_BASE_RADIUS = 3.2
RING_SPACING = 1.25


def _icosphere(mesh, radius):
    """A geodesic-ish sphere written straight to the mesh.

    `bpy.ops.mesh.primitive_*_add` needs an active object and an edit/pose-free context, which a headless `-b` run
    does not reliably have; `from_pydata` works identically there and in the UI.
    """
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
    """A cylinder along +Z between two claims: the dependency as something that carries a load."""
    import math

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


def _material(subject, strength=None, surface="emission"):
    """A material per subject, so a node is coloured by its own meaning rather than by the room.

    `surface` is the real knob here. Emission is what makes a marked claim glow, but it also makes a strut a
    filament: with every edge self-lit, the first render was one white mass with no argument visible in it. A
    `"matte"` material catches the lights instead of producing them, which is how edges stay readable under bloom.

    `strength` overrides the default for the same reason -- and note it is applied *after* the cache lookup, not
    before: returning a cached material on sight meant a request for a dimmer strut silently got the bright one
    created earlier for a node of the same subject.
    """
    name = "maph_" + (subject or "Unmarked").replace(" ", "_").replace("&", "and") + "_" + surface
    rgb = SUBJECT_COLOURS.get(subject, UNMARKED_COLOUR)
    default = 2.6 if subject in SUBJECT_COLOURS else 0.30
    want = strength if strength is not None else default

    mat = bpy.data.materials.get(name)
    if mat is not None:
        emit = mat.node_tree.nodes.get("Emission") if mat.use_nodes else None
        if emit is not None:
            emit.inputs["Strength"].default_value = want
            emit.inputs["Color"].default_value = (*rgb, 1.0)
        return mat

    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    tree = mat.node_tree
    for node in list(tree.nodes):
        tree.nodes.remove(node)
    out = tree.nodes.new("ShaderNodeOutputMaterial")
    if surface == "matte":
        bsdf = tree.nodes.new("ShaderNodeBsdfPrincipled")
        bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
        bsdf.inputs["Roughness"].default_value = 0.55
        try:
            bsdf.inputs["Emission Color"].default_value = (*rgb, 1.0)
            bsdf.inputs["Emission Strength"].default_value = want * 0.12
        except KeyError:
            pass
        tree.links.new(bsdf.outputs[0], out.inputs["Surface"])
        return mat
    emit = tree.nodes.new("ShaderNodeEmission")
    emit.name = "Emission"
    emit.inputs["Color"].default_value = (*rgb, 1.0)
    # Marked claims glow; unmarked sentences stay dim so the population without a subject reads as ground.
    emit.inputs["Strength"].default_value = want
    tree.links.new(emit.outputs[0], out.inputs["Surface"])
    return mat


def _collection(name):
    """The scene's collection for this drawing, emptied first so redrawing does not stack copies."""
    existing = bpy.data.collections.get(name)
    if existing is not None:
        for obj in list(existing.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        bpy.data.collections.remove(existing)
    coll = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(coll)
    return coll


def _group_by_subject(members):
    """Claims grouped by subject, largest group first, names sorted inside each.

    Sorted rather than hashed so two runs of the same registry put the same claim at the same angle -- a picture
    that moves between renders is a picture nobody can read.
    """
    buckets = {}
    for claim in members:
        buckets.setdefault(claim["subject"] or "Unmarked", []).append(claim)
    for group in buckets.values():
        group.sort(key=lambda c: c["name"])
    return sorted(buckets.items(), key=lambda kv: (-len(kv[1]), kv[0]))


def draw_claim_graph(
    name="maphGraph",
    show_unmarked=False,
    strut_radius=0.035,
    node_surface="emission",
    strut_surface="matte",
):
    """Place every claim at its depth in the argument and join each dependency with a strut.

    Returns `(claims_placed, edges_drawn, edges_skipped)`. Nothing here decides where a claim sits: `depth` and
    `subject` come from Rust off the registry's own `needs`, so the scene is a rendering of the argument rather
    than an interpretation of it.

    The one thing this file does decide is *spacing*, and it is not uniform. A level of 169 claims on one ring is
    a necklace of blobs whose struts cross the middle as noise; so each subject gets its own arc, sized by how
    many claims it holds, and the arcs are laid around the level. Structure comes from giving each bucket room to
    be a bucket.
    """
    import math

    graph = claim_graph()
    coll = _collection(name)

    levels = {}
    for claim in graph["claims"]:
        if not show_unmarked and not claim["subject"]:
            continue
        levels.setdefault(claim["depth"], []).append(claim)

    placed = {}
    for depth, members in sorted(levels.items()):
        z = depth * LEVEL_HEIGHT
        # One arc per subject, sized by how many claims it holds.
        buckets = _group_by_subject(members)
        total = sum(len(group) for _, group in buckets) or 1

        # The level's radius is chosen so a single ring can hold every claim with real spacing. Growing the ring
        # beats stacking rows: concentric rows at this pitch overlap each other, and an argument drawn as a
        # overlapping necklace says nothing about its own structure.
        pitch = NODE_RADIUS * 3.4
        radius = max(RING_BASE_RADIUS + depth * RING_SPACING, total * pitch / (2.0 * math.pi))
        share = 2.0 * math.pi / total

        angle = 0.0
        for subject, group in buckets:
            for index, claim in enumerate(group):
                theta = angle + share * (index + 0.5)
                mesh = bpy.data.meshes.new(claim["name"])
                _icosphere(mesh, NODE_RADIUS)
                obj = bpy.data.objects.new(claim["name"], mesh)
                obj.location = (radius * math.cos(theta), radius * math.sin(theta), z)
                obj["maph_subject"] = claim["subject"] or ""
                obj["maph_depth"] = depth
                obj["maph_says"] = claim.get("says") or ""
                obj.data.materials.append(_material(claim["subject"], surface=node_surface))
                coll.objects.link(obj)
                placed[claim["name"]] = tuple(obj.location)
            angle += share * len(group)

    from mathutils import Vector

    drawn = skipped = 0
    for source_index, target_index in graph["edges"]:
        # `Export::edges` are indices into `claims`, resolved in Rust where the names were matched to positions.
        if source_index >= len(graph["claims"]) or target_index >= len(graph["claims"]):
            skipped += 1
            continue
        a = graph["claims"][source_index]["name"]
        b = graph["claims"][target_index]["name"]
        if a not in placed or b not in placed:
            skipped += 1
            continue
        pa, pb = Vector(placed[a]), Vector(placed[b])
        direction = pb - pa
        length = direction.length
        if length < 1e-6:
            skipped += 1
            continue
        mesh = bpy.data.meshes.new(f"{a}->{b}")
        _strut_mesh(mesh, length, strut_radius)
        obj = bpy.data.objects.new(f"{a}->{b}", mesh)
        obj.location = pa
        obj.rotation_mode = "QUATERNION"
        obj.rotation_quaternion = direction.to_track_quat("Z", "Y")
        obj["maph_from"] = a
        obj["maph_to"] = b
        obj.data.materials.append(
            _material(graph["claims"][source_index]["subject"], strength=0.55, surface=strut_surface)
        )
        coll.objects.link(obj)
        drawn += 1

    return len(placed), drawn, skipped


def graph_subjects(graph):
    """Subjects by size, largest first, so a listing shows the argument's weight rather than its alphabet."""
    counts = {}
    for claim in graph["claims"]:
        key = claim["subject"] or "Unmarked"
        counts[key] = counts.get(key, 0) + 1
    return sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))


def organise(phrase=None, prefix="maph: "):
    """One node group per subject, so the Add menu reads as a table of contents.

    Blender lists node **groups** in `Shift+A`, so a group per subject puts each subject in that menu under its own
    name, and inside each group one frame per claim. The prefix keeps the subjects together in that alphabetical list
    and says where they came from. Nothing here picks the buckets: `by_subject()` returns what the Rust markers say.
    """
    made = []
    for subject, claims in by_subject(phrase):
        name = prefix + subject
        group = bpy.data.node_groups.get(name) or bpy.data.node_groups.new(name, "ShaderNodeTree")
        group.description = f"maph claims about {subject}"
        for node in [node for node in group.nodes if node.bl_idname == "NodeFrame"]:
            group.nodes.remove(node)
        for index, claim in enumerate(claims):
            frame = group.nodes.new("NodeFrame")
            frame.name = claim
            frame.label = claim
            frame.label_size = 18
            frame.location = (0.0, -160.0 * index)
        made.append((subject, len(claims)))
    return made


def demo(name="maphDemo"):
    """A tiny graph built by Rust and drawn here, for checking the wiring end to end."""
    return _rust.build(_rust.demo_graph(), name)


class MAPH_OT_demo(bpy.types.Operator):
    bl_idname = "maph.demo"
    bl_label = "maph: build the demo graph"
    bl_description = "Two nodes and a link, built by the Rust module"

    def execute(self, context):
        try:
            message = demo()
        except Exception as error:  # noqa: BLE001 - Rust's own words are the point of the call
            self.report({'ERROR'}, str(error))
            return {'CANCELLED'}
        self.report({'INFO'}, message)
        return {'FINISHED'}


class MAPH_OT_organise(bpy.types.Operator):
    bl_idname = "maph.organise"
    bl_label = "maph: organise by subject"
    bl_description = "One node group per subject marker, a frame per claim"

    def execute(self, context):
        try:
            made = organise()
        except Exception as error:  # noqa: BLE001
            self.report({'ERROR'}, str(error))
            return {'CANCELLED'}
        total = sum(count for _, count in made)
        subjects = ", ".join(f"{name} ({count})" for name, count in made)
        self.report({'INFO'}, f"{total} claims in {len(made)} subjects: {subjects}")
        return {'FINISHED'}


class MAPH_OT_draw_graph(bpy.types.Operator):
    bl_idname = "maph.draw_claim_graph"
    bl_label = "maph: draw the claim graph"
    bl_description = "Place every claim at its depth in the argument and strut each dependency"

    show_unmarked: bpy.props.BoolProperty(  # type: ignore[valid-type]
        name="Include unmarked",
        description="Also place the sentences that carry no subject marker",
        default=False,
    )

    def execute(self, context):
        try:
            placed, drawn, skipped = draw_claim_graph(show_unmarked=self.show_unmarked)
        except Exception as error:  # noqa: BLE001
            self.report({'ERROR'}, str(error))
            return {'CANCELLED'}
        self.report(
            {'INFO'},
            f"{placed} claims placed, {drawn} dependencies drawn"
            + (f", {skipped} edges skipped" if skipped else ""),
        )
        return {'FINISHED'}


class MAPH_PT_claims(bpy.types.Panel):
    bl_idname = "MAPH_PT_claims"
    bl_label = "maph"
    bl_space_type = 'VIEW_3D'
    bl_region_type = 'UI'
    bl_category = "maph"

    def draw(self, context):
        layout = self.layout
        try:
            graph = claim_graph()
        except Exception as error:  # noqa: BLE001
            layout.label(text="Rust module unavailable", icon='ERROR')
            layout.label(text=str(error)[:70])
            return
        marked = sum(1 for claim in graph["claims"] if claim["subject"])
        layout.label(text=f"{len(graph['claims'])} claims · {len(graph['edges'])} edges")
        layout.label(text=f"{marked} marked · {len(graph['dangling'])} dangling")
        layout.operator(MAPH_OT_draw_graph.bl_idname)
        layout.separator()
        for subject, count in graph_subjects(graph):
            row = layout.row(align=True)
            row.label(icon='DOT', text=subject)
            row.label(text=str(count))
        layout.separator()
        layout.operator(MAPH_OT_organise.bl_idname)
        layout.operator(MAPH_OT_demo.bl_idname)
        layout.separator()
        # the scene side: the claims graph is one reading of this crate, and zeta is the other
        layout.label(text="zeta", icon='VOLUME_DATA')
        row = layout.row(align=True)
        row.operator(MAPH_OT_portal.bl_idname, text="Cartesian").polar = False
        row.operator(MAPH_OT_portal.bl_idname, text="Polar").polar = True


# ------------------------------------------------------------------ the portal

# The zetaverse portal. `portal()` writes an OpenVDB and builds the doorway that holds it: a real volume object,
# not a shader trick, so the fog has parallax and you can fly the camera through it.
#
# The bake is the repository's float64 zeta (`blender/zeta_ref.py`), found by walking up from this file or from
# `MAPH_ROOT`. That is deliberate: the crate has one numeric zeta per language and adding a third here would be the
# second transcription the whole project exists to avoid. When the repository is not on the machine the operator
# says so by name instead of falling back to something that looks like a picture of zeta and is not one.

PORTAL_GRIDS = ("density", "phase")


def _repo_blender_dir():
    """The directory holding `zeta_ref.py`, or None."""
    import os

    candidates = []
    if os.environ.get("MAPH_ROOT"):
        candidates.append(os.path.join(os.environ["MAPH_ROOT"], "blender"))
    here = os.path.dirname(os.path.abspath(__file__))
    # walk up looking for `blender/zeta_ref.py`, which is the repository's copy
    walk = here
    for _ in range(8):
        candidates.append(walk)
        candidates.append(os.path.join(walk, "blender"))
        walk = os.path.dirname(walk)
        if walk in ("/", ""):
            break
    for path in candidates:
        if os.path.isfile(os.path.join(path, "zeta_ref.py")):
            return path
    return None


def bake_portal(path, sigma=(0.0, 1.0), t_range=(-45.0, 45.0), across=192, up=384, depth=80,
                terms=200, thickness=26.0, seam=0.55):
    """Write the zetaverse to `path` as two float grids: `density` (the landscape's shell) and `phase` (its hue).

    `depth` is the amplitude axis, so the relief stands at different distances from the doorway's plane -- which is
    what makes the volume read as somewhere you could walk into rather than a photograph on a wall.

    Returns the sentence it prints, with the numbers it actually reached.
    """
    import os
    import sys

    import numpy as np
    import openvdb

    here = _repo_blender_dir()
    if here is None:
        raise RuntimeError(
            "maph: no zeta_ref.py found; set MAPH_ROOT to the repository (the float64 zeta lives there, "
            "and this operator will not substitute a second implementation)"
        )
    if here not in sys.path:
        sys.path.insert(0, here)
    import zeta_ref

    sigma_axis = np.linspace(*sigma, across)
    t_axis = np.linspace(*t_range, up)
    gs, gt = np.meshgrid(sigma_axis, t_axis, indexing="ij")

    values = zeta_ref.zeta(gs, gt, terms=terms)
    magnitude = np.abs(values)
    phase = np.angle(values)

    # the height field the sheet uses, so the portal and the plane agree on where the surface is
    h = np.minimum(np.log1p(magnitude), 2.6) / 2.6
    hue = ((phase / (2 * np.pi)) + 0.5) % 1.0

    k = np.arange(depth)[None, None, :] / (depth - 1)
    shell = np.exp(-np.abs(k - h[..., None]) * thickness)
    # a bright seam exactly on the critical line, so the doorway has an edge inside it too
    line = np.exp(-((gs - (sigma[0] + sigma[1]) * 0.5) / 0.012) ** 2)[..., None] * seam
    density = np.clip(shell + line, 0.0, 1.0).astype(np.float32)

    # Fade the box faces, over a fifth of each axis and with a smoothstep rather than a ramp. A few voxels of
    # linear ramp leaves a visible rectangle, and a rectangle is the one thing a doorway into somewhere should not
    # look like: this dissolves into the room instead of ending at a wall.
    def envelope(count, soften=0.22):
        edge = np.minimum(np.arange(count), count - 1 - np.arange(count)) / max(1.0, count * soften)
        edge = np.clip(edge, 0.0, 1.0)
        return edge * edge * (3.0 - 2.0 * edge)

    density *= (envelope(across)[:, None, None] * envelope(up)[None, :, None]).astype(np.float32)
    phase_grid = np.broadcast_to(hue[:, :, None], (across, up, depth)).astype(np.float32)

    grids = []
    for name, array, tolerance in (
        ("density", density, 0.004),
        ("phase", phase_grid, 0.0005),
    ):
        grid = openvdb.FloatGrid()
        grid.name = name
        grid.background = 0.0
        grid.copyFromArray(np.ascontiguousarray(array), tolerance=tolerance)
        grids.append(grid)

    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    openvdb.write(path, grids, {"creator": "maph portal"})
    return (
        "%dx%dx%d voxels, %d active, %.1f MiB; |zeta| %.3f..%.3f, %d terms"
        % (
            across,
            up,
            depth,
            grids[0].activeVoxelCount(),
            os.path.getsize(path) / (1024 * 1024),
            float(magnitude.min()),
            float(magnitude.max()),
            terms,
        )
    )


def bake_polar(path, radius=30.0, samples=448, depth=96, terms=200, width=0.22):
    """Write zeta on the disc `s = 1/2 + r e^(i theta)`: the same field, with the origin moved.

    The Cartesian bake is a window on the strip; this one is centred on `1/2`, so the coordinates become visible.
    The critical line is the vertical diameter through the middle, the real axis the horizontal one (phase jumps
    between 0 and pi there, and that seam is a fact about the function), and the pole at `s = 1` is a ring at
    radius exactly `1/2`.

    `radius` must exceed the first zero's height -- 14.13 -- or the disc contains no zeros at all and the picture is
    just the oscillation near the pole. The default 30 puts a dozen of them inside it.

    Resolution, measured rather than assumed: the zeros are spaced by `2 pi / log(t / 2 pi)`, about 3.2 units at
    `t = 45`, and the step here is `2 radius / samples`. At 448 over 30 that is 0.134, so 24 samples between
    neighbours. `arg zeta` is stored as float32 rather than as a colour, so the ramp and every view-dependent term
    still run per sample at render time: a bake of the field costs resolution, and it must not cost colour.
    """
    import os
    import sys

    import numpy as np
    import openvdb

    here = _repo_blender_dir()
    if here is None:
        raise RuntimeError(
            "maph: no zeta_ref.py found; set MAPH_ROOT to the repository (the float64 zeta lives there, "
            "and this operator will not substitute a second implementation)"
        )
    if here not in sys.path:
        sys.path.insert(0, here)
    import zeta_ref

    axis = np.linspace(-radius, radius, samples)
    gx, gy = np.meshgrid(axis, axis, indexing="ij")
    inside = (gx * gx + gy * gy) <= radius * radius

    values = zeta_ref.zeta(0.5 + gx, gy, terms=terms)
    magnitude = np.abs(np.where(inside, values, 1.0))
    height = np.minimum(np.log1p(magnitude), 2.6) / 2.6
    hue = (np.angle(values) / (2 * np.pi) + 0.5) % 1.0

    k = np.arange(depth)[None, None, :] / (depth - 1)
    density = np.exp(-(((k - height[..., None]) / width) ** 2)) * inside[..., None]
    phase = np.broadcast_to(hue[:, :, None], (samples, samples, depth))

    grids = []
    for name, array, tolerance in (
        ("density", density.astype(np.float32), 0.004),
        ("phase", phase.astype(np.float32), 0.0005),
    ):
        grid = openvdb.FloatGrid()
        grid.name = name
        grid.background = 0.0
        grid.copyFromArray(np.ascontiguousarray(array), tolerance=tolerance)
        grids.append(grid)

    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    openvdb.write(path, grids, {"creator": "maph polar"})
    step = 2 * radius / samples
    return (
        "%dx%dx%d disc, %d active, %.1f MiB; step %.3f (%.0f samples between zeros), |zeta| %.3f..%.3g"
        % (
            samples,
            samples,
            depth,
            grids[0].activeVoxelCount(),
            os.path.getsize(path) / (1024 * 1024),
            step,
            (2 * np.pi / np.log(45 / (2 * np.pi))) / step,
            float(magnitude[inside].min()),
            float(magnitude.max()),
        )
    )


def portal_volume(path, name="Zetaverse", width=2.2, height=3.2, thickness=0.7, location=(0.5, 5.0, 1.6)):
    """Import the bake and stand it up as a doorway, `location` being its **centre**.

    Two things here are measured rather than guessed. A volume's dimensions are voxels x scale, so the scale is set
    per axis from the voxel counts -- dividing by the largest dimension instead made a 160x320 grid come out half as
    wide as asked. And a VDB's origin is its **corner**, not its middle, so the object is offset by half its world
    size or the doorway sits entirely to one side of where it was aimed.
    """
    import bpy

    before = set(bpy.data.objects)
    bpy.ops.object.volume_import(filepath=path)
    made = [o for o in bpy.data.objects if o not in before]
    if not made:
        raise RuntimeError("maph: the volume import made no object")
    volume = made[0]
    volume.name = name

    voxels = tuple(volume.dimensions)          # index space: i across, j up the doorway, k into it
    volume.scale = tuple(target / count for target, count in zip((width, height, thickness), voxels))
    # stand it up: local +Y becomes world +Z
    volume.rotation_euler = (1.5707963, 0.0, 0.0)
    # centre it: the origin is a corner, so move back by half the footprint
    volume.location = (location[0] - width * 0.5, location[1] - thickness * 0.5, location[2] - height * 0.5)
    # Keep the numbers on the object. `bound_box` is degenerate for a VDB the depsgraph has not evaluated yet --
    # it came back as a single point, which built a portal frame the shape of a line -- so anything that needs the
    # doorway's extent reads this instead of asking Blender before it has looked.
    volume["maph_portal"] = {
        "width": width,
        "height": height,
        "thickness": thickness,
        "centre": list(location),
    }
    return volume


def portal_extent(volume):
    """`(centre, width, height, thickness)` in world space, from the object's own record."""
    import bpy as _bpy
    from mathutils import Vector

    record = dict(volume.get("maph_portal", {}))
    if record:
        return (Vector(record["centre"]), record["width"], record["height"], record["thickness"])
    # a volume this operator did not make: fall back to the evaluated box, which is all there is
    _bpy.context.view_layer.update()
    corners = [volume.matrix_world @ Vector(corner) for corner in volume.bound_box]
    lo = Vector((min(c.x for c in corners), min(c.y for c in corners), min(c.z for c in corners)))
    hi = Vector((max(c.x for c in corners), max(c.y for c in corners), max(c.z for c in corners)))
    centre = (lo + hi) * 0.5
    size = hi - lo
    return (centre, size.x, size.z, size.y)


def portal_material(volume, emission=0.04):
    """Phase along the ramp, masked by the bake's density, emitted straight out of the volume.

    Not a Principled Volume, and the difference is the whole picture. A Principled Volume **scatters** -- with a sun
    in the scene it turns the doorway into a white slab lit from outside, and the phase colours disappear into it.
    An Emission shader adds light and nothing else, so what you see is the landscape's own colour, which is what the
    bake is for.
    """
    import bpy

    material = bpy.data.materials.new("Zetaverse")
    material.use_nodes = True
    nodes = material.node_tree.nodes
    links = material.node_tree.links
    nodes.clear()

    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (620, 0)

    light = nodes.new("ShaderNodeEmission")
    light.location = (380, 0)
    light.inputs["Strength"].default_value = emission

    density = nodes.new("ShaderNodeAttribute")
    density.attribute_name = "density"
    density.location = (-660, 200)

    phase = nodes.new("ShaderNodeAttribute")
    phase.attribute_name = "phase"
    phase.location = (-660, -220)

    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.location = (-420, -220)
    stops = [
        (0.00, (0.62, 0.05, 0.98)),
        (0.18, (0.10, 0.35, 1.00)),
        (0.36, (0.05, 0.95, 0.90)),
        (0.54, (0.35, 1.00, 0.25)),
        (0.72, (1.00, 0.85, 0.15)),
        (0.88, (1.00, 0.25, 0.35)),
        (1.00, (0.62, 0.05, 0.98)),
    ]
    elements = ramp.color_ramp.elements
    while len(elements) > 1:
        elements.remove(elements[-1])
    elements[0].position, elements[0].color = stops[0][0], (*stops[0][1], 1.0)
    for position, colour in stops[1:]:
        element = elements.new(position)
        element.color = (*colour, 1.0)
    links.new(phase.outputs["Fac"], ramp.inputs["Fac"])

    # density as a multiplier, so the shell is lit and the empty voxels are nothing at all
    mask = nodes.new("ShaderNodeCombineColor")
    mask.location = (-420, 200)
    for channel in (0, 1, 2):
        links.new(density.outputs["Fac"], mask.inputs[channel])

    tint = nodes.new("ShaderNodeMix")
    tint.data_type = "RGBA"
    tint.blend_type = "MULTIPLY"
    tint.location = (-120, 0)
    tint.inputs["Factor"].default_value = 1.0
    links.new(ramp.outputs["Color"], tint.inputs[6])
    links.new(mask.outputs[0], tint.inputs[7])
    links.new(tint.outputs[2], light.inputs["Color"])

    links.new(light.outputs[0], out.inputs["Volume"])
    volume.data.materials.clear()
    volume.data.materials.append(material)
    return material


def portal_camera(volume, scene, name="PortalCamera", lens=40.0, back=8.2, height=1.7):
    """A camera looking into the doorway, centred on it: the vantage the operator leaves the scene framed from."""
    from mathutils import Vector

    centre, width, tall, _ = portal_extent(volume)

    data = bpy.data.cameras.new(name)
    data.lens = lens
    camera = bpy.data.objects.new(name, data)
    scene.collection.objects.link(camera)
    # back far enough that the whole doorway fits, with margin: half-width over tan(half the horizontal fov)
    half_fov = 0.5 * 2.0 * __import__("math").atan(18.0 / lens)
    distance = max(back, (width * 0.62) / __import__("math").tan(half_fov))
    camera.location = (centre.x, centre.y - distance, height)
    camera.rotation_euler = (Vector((centre.x, centre.y, centre.z)) - Vector(camera.location)).to_track_quat("-Z", "Y").to_euler()
    scene.camera = camera
    scene.render.resolution_x = 960
    scene.render.resolution_y = 540
    return camera


def portal_frame(volume, colour=(1.0, 0.72, 0.15), bar=0.055, glow=9.0, name="PortalFrame"):
    """The doorway: four bars around the volume's world box, emissive, so the edge reads as an opening."""
    import bpy
    import bmesh
    from mathutils import Matrix, Vector

    centre, width, tall, thick = portal_extent(volume)
    x0, x1 = centre.x - width * 0.5, centre.x + width * 0.5
    z0, z1 = centre.z - tall * 0.5, centre.z + tall * 0.5
    y = centre.y

    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    pieces = [
        ((x0 - bar, y - bar, z0 - bar), (x1 + bar, y + bar, z0 + bar)),   # sill
        ((x0 - bar, y - bar, z1 - bar), (x1 + bar, y + bar, z1 + bar)),   # lintel
        ((x0 - bar, y - bar, z0), (x0 + bar, y + bar, z1)),               # jambs
        ((x1 - bar, y - bar, z0), (x1 + bar, y + bar, z1)),
    ]
    for low, high in pieces:
        centre = Vector(((low[0] + high[0]) * 0.5, (low[1] + high[1]) * 0.5, (low[2] + high[2]) * 0.5))
        size = Vector((high[0] - low[0], high[1] - low[1], high[2] - low[2]))
        placement = Matrix.Translation(centre) @ Matrix.Diagonal(size.to_4d())
        bmesh.ops.create_cube(bm, size=1.0, matrix=placement)
    bm.to_mesh(mesh)
    bm.free()

    frame = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(frame)

    material = bpy.data.materials.new("PortalEdge")
    material.use_nodes = True
    nodes = material.node_tree.nodes
    nodes.clear()
    emit = nodes.new("ShaderNodeEmission")
    emit.inputs["Color"].default_value = (*colour, 1.0)
    emit.inputs["Strength"].default_value = glow
    out = nodes.new("ShaderNodeOutputMaterial")
    material.node_tree.links.new(emit.outputs[0], out.inputs["Surface"])
    mesh.materials.append(material)
    return frame


def portal_from_scene(source="Field", name="Zetaverse", width=1.1, height=3.4, depth=4.0,
                       location=(0.5, 2.6, 1.7)):
    """A doorway made of the scene's **own** volume: clone `Field` and stand the copy up where you want it.

    This is the honest way round. `build_sheet.py` already builds a volume that looks ethereal -- a Principled Volume
    with the baked height field, the `Falloff` group and the scene's bloom -- and a VDB of the same mathematics,
    shaded from scratch here, came out looking like a lit rectangle. The object that already works is the one to
    reuse: same material, same light, same fog, moved.

    Returns the new object, or None when the scene has no such volume.
    """
    import bpy

    template = bpy.data.objects.get(source)
    if template is None or template.type != "MESH":
        return None
    doorway = template.copy()
    doorway.data = template.data.copy()
    doorway.name = name
    doorway.animation_data_clear()
    for collection in template.users_collection:
        collection.objects.link(doorway)

    # Scale from the MESH's local bounds, not `template.dimensions`. Dimensions are mesh-size times object scale
    # and they are not reliable before the depsgraph has evaluated the object -- asking for them produced a clone at
    # scale (31, -3.35, 1.32), a 31x72x19 m slab mirrored in y. The vertices are the ground truth, and setting the
    # scale absolutely means no inherited factor can compound.
    coords = [vertex.co for vertex in template.data.vertices]
    span = tuple(max(getattr(c, axis) for c in coords) - min(getattr(c, axis) for c in coords) for axis in "xyz")
    doorway.scale = tuple(target / max(size, 1e-6) for target, size in zip((width, depth, height), span))
    doorway.location = (location[0], location[1], location[2] - height * 0.5)
    doorway.hide_render = False
    doorway["maph_portal"] = {
        "width": width,
        "height": height,
        "thickness": depth,
        "centre": list(location),
    }
    return doorway


class MAPH_OT_portal(bpy.types.Operator):
    bl_idname = "maph.portal"
    bl_label = "maph: open the zetaverse portal"
    bl_description = "Bake zeta into an OpenVDB and stand it up in world space as a doorway you can see into"

    across: bpy.props.IntProperty(  # type: ignore[valid-type]
        name="Voxels across", description="Resolution on the sigma axis", default=192, min=32, max=512
    )
    up: bpy.props.IntProperty(  # type: ignore[valid-type]
        name="Voxels up", description="Resolution on the t axis", default=384, min=32, max=768
    )
    rebake: bpy.props.BoolProperty(  # type: ignore[valid-type]
        name="Rebake", description="Write the VDB again instead of reusing the one on disk", default=True
    )
    polar: bpy.props.BoolProperty(  # type: ignore[valid-type]
        name="Polar",
        description="Centre on s = 1/2 and bake the disc r <= radius instead of the Cartesian window",
        default=False,
    )
    radius: bpy.props.FloatProperty(  # type: ignore[valid-type]
        name="Radius",
        description="Polar reach in s-space; must beat the first zero at 14.13 to contain any zeros",
        default=30.0,
        min=1.0,
        max=120.0,
    )

    def execute(self, context):
        import os

        import bpy as _bpy

        base = _bpy.path.abspath("//") or _bpy.app.tempdir
        path = os.path.join(base, "textures", "zeta_polar.vdb" if self.polar else "zeta.vdb")
        existing = os.path.exists(path)
        # Re-running the operator rebuilds the doorway rather than stacking a second one on top of it. Two
        # coincident volumes double the emission, which reads as a blown-out material and not as a second object.
        for name in ("Zetaverse", "PortalFrame", "PortalCamera"):
            stale = _bpy.data.objects.get(name)
            if stale is not None:
                _bpy.data.objects.remove(stale, do_unlink=True)
        try:
            if self.polar:
                # The polar disc cannot be a clone of `Field` -- it is a different shape and a different chart --
                # so it is always the VDB path, built by the plugin's own bake.
                note = bake_polar(path, radius=self.radius, samples=self.up) if self.rebake else "reused"
                volume = portal_volume(
                    path,
                    name="Zetaverse",
                    width=6.0,
                    height=6.0,
                    thickness=1.6,
                    location=(0.5, 5.0, 3.1),
                )
                portal_material(volume)
            else:
                # the scene's own volume first: it already looks right, and reproducing its material from scratch
                # is what produced a lit rectangle the first time. The VDB is the fallback, and the export.
                volume = portal_from_scene()
                if volume is not None:
                    note = "the scene's own Field volume, moved"
                else:
                    note = (
                        bake_portal(path, across=self.across, up=self.up)
                        if (self.rebake or not existing)
                        else "reused"
                    )
                    volume = portal_volume(path)
                    portal_material(volume)
            portal_camera(volume, context.scene)
        except Exception as error:  # noqa: BLE001 - the reason is the useful part
            self.report({'ERROR'}, str(error))
            return {'CANCELLED'}
        self.report({'INFO'}, f"zetaverse open: {note}")
        return {'FINISHED'}


classes = (MAPH_OT_demo, MAPH_OT_organise, MAPH_OT_draw_graph, MAPH_OT_portal, MAPH_PT_claims)


def register():
    for cls in classes:
        bpy.utils.register_class(cls)


def unregister():
    for cls in reversed(classes):
        bpy.utils.unregister_class(cls)
