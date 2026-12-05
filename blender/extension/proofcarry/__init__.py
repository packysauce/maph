"""ProofCarry in Blender.

The work happens in Rust: `proofcarry` is an abi3 wheel built by maturin, and this module only gives Blender a way in.
Nothing here decides anything -- if a node kind is wrong, the exception comes back from Rust naming the node.
"""

bl_info = {
    "name": "ProofCarry",
    "blender": (4, 2, 0),
    "category": "Development",
}

import bpy

import proofcarry as _rust


def build(graph_json, name="ProofCarry"):
    """Build a graph in this session. Returns a sentence from Rust describing what it made."""
    return _rust.build(graph_json, name)


def claims(phrase=None):
    """The crate's claims, filtered. `claims("unit")` in the console."""
    return _rust.claims(phrase)


def demo(name="ProofCarryDemo"):
    """A tiny graph built by Rust and drawn here, for checking the wiring end to end."""
    return _rust.build(_rust.demo_graph(), name)


class PROOFCARRY_OT_demo(bpy.types.Operator):
    bl_idname = "proofcarry.demo"
    bl_label = "ProofCarry: build the demo graph"
    bl_description = "Two nodes and a link, built by the Rust module"

    def execute(self, context):
        self.report({'INFO'}, demo())
        return {'FINISHED'}


def register():
    bpy.utils.register_class(PROOFCARRY_OT_demo)


def unregister():
    bpy.utils.unregister_class(PROOFCARRY_OT_demo)
