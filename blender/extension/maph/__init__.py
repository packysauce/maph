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


classes = (MAPH_OT_demo, MAPH_OT_organise, MAPH_OT_draw_graph, MAPH_PT_claims)


def register():
    for cls in classes:
        bpy.utils.register_class(cls)


def unregister():
    for cls in reversed(classes):
        bpy.utils.unregister_class(cls)
