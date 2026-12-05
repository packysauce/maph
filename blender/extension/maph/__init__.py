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

# The wheel and this package are both called `maph`, which is safe only because Blender loads an extension under
# `bl_ext.<repo>.maph` and puts the wheel's own `maph` on `sys.path`. Run this file with `blender/extension` on the path
# and the import finds *this* package instead -- `by_subject()` then recurses forever.
import maph as _rust


def build(graph_json, name="maph"):
    """Build a graph in this session. Returns a sentence from Rust describing what it made."""
    return _rust.build(graph_json, name)


def claims(phrase=None):
    """The crate's claims, filtered. `claims("unit")` in the console."""
    return _rust.claims(phrase)


def by_subject(phrase=None):
    """The claims grouped by the subject marker they carry: `[("Algebra", ["SharesOnlyOne", …]), …]`.

    The buckets are the ones the crate declares, not a list kept here -- `subject` is a marker type in Rust, so a
    claim cannot land in a name nobody chose.
    """
    return _rust.by_subject(phrase)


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
        self.report({'INFO'}, demo())
        return {'FINISHED'}


class MAPH_OT_organise(bpy.types.Operator):
    bl_idname = "maph.organise"
    bl_label = "maph: organise by subject"
    bl_description = "One node group per subject marker, a frame per claim"

    def execute(self, context):
        made = organise()
        total = sum(count for _, count in made)
        subjects = ", ".join(f"{name} ({count})" for name, count in made)
        self.report({'INFO'}, f"{total} claims in {len(made)} subjects: {subjects}")
        return {'FINISHED'}


def register():
    bpy.utils.register_class(MAPH_OT_demo)
    bpy.utils.register_class(MAPH_OT_organise)


def unregister():
    bpy.utils.unregister_class(MAPH_OT_organise)
    bpy.utils.unregister_class(MAPH_OT_demo)
