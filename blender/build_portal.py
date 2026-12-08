"""Open the zetaverse portal, through the plugin.

Run:  blender -b blender/riemann.blend -P blender/build_portal.py -- [--cpu] [--out FILE]

This script decides nothing about the picture. It enables the **maph extension** and calls its operator, which bakes
zeta to an OpenVDB and builds the doorway, the volume material and the camera. The point of going through the plugin
is that a person can do the same thing from the sidebar, and that the two paths cannot drift.

Two things measured on the way here, both recorded because they cost a render each:

* **`blender -b` is the only safe way to try a new volume.** A 160x320x80 VDB on the Metal device took Blender down
  with `BUG IN CLIENT OF LIBMALLOC: memory corruption of free block` -- heap corruption inside Cycles, not a Python
  error, so nothing catches it and the GUI loses whatever was unsaved. Headless, the same frame either renders or
  prints. `--cpu` switches the device.
* **the scene's own haze has to go.** `build_sheet.py` puts a volume on the *world* and another in the `Field` box.
  Render the doorway with either one on and the camera sits inside a milky room, which reads as a bad material rather
  than as two volumes fighting. This unhooks both before the render and says so.
"""

import os
import sys

import bpy


def parse():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    cpu = "--cpu" in argv
    out = None
    if "--out" in argv:
        out = argv[argv.index("--out") + 1]
    return cpu, out


def main():
    cpu, out = parse()
    here = os.path.dirname(os.path.abspath(bpy.data.filepath)) or os.path.dirname(os.path.abspath(__file__))
    os.environ.setdefault("MAPH_ROOT", os.path.dirname(here))

    # the plugin, not a copy of it
    bpy.ops.preferences.addon_enable(module="bl_ext.user_default.maph")
    print("@@ADDON@@ ops:", [name for name in dir(bpy.ops.maph) if not name.startswith("_")])

    # one volume at a time: the room's haze and the world's, both off
    world = bpy.context.scene.world
    if world and world.node_tree:
        out_node = next((n for n in world.node_tree.nodes if n.type == "OUTPUT_WORLD"), None)
        if out_node is not None:
            for link in list(world.node_tree.links):
                if link.to_node is out_node and link.to_socket.name == "Volume":
                    world.node_tree.links.remove(link)
                    print("@@VOLUME@@ world volume unlinked")
        background = next((n for n in world.node_tree.nodes if n.type == "BACKGROUND"), None)
        if background is not None:
            background.inputs["Color"].default_value = (0.01, 0.012, 0.025, 1.0)
    field = bpy.data.objects.get("Field")
    if field is not None:
        field.hide_render = True
        print("@@VOLUME@@ Field hidden from render")

    result = bpy.ops.maph.portal(across=160, up=320, rebake=True)
    print("@@PORTAL@@", result)

    # one subject at a time: the room's curtain, the sun disc and the pins are all still in the file, and with the
    # doorway in frame they read as the doorway. Hide everything the portal did not make.
    keep = {"Zetaverse", "PortalFrame", "PortalCamera", "SunLamp", "Camera"}
    for obj in bpy.data.objects:
        obj.hide_render = obj.name not in keep
    print("@@VOLUME@@ rendering only:", sorted(o.name for o in bpy.data.objects if not o.hide_render))

    scene = bpy.context.scene
    scene.cycles.device = "CPU" if cpu else "GPU"
    if not cpu:
        preferences = bpy.context.preferences.addons["cycles"].preferences
        preferences.compute_device_type = "METAL"
        preferences.get_devices()
        for device in preferences.devices:
            device.use = True
    scene.cycles.samples = 64
    scene.cycles.use_denoising = True
    # The scene's compositor is a Bloom with a 0.35 threshold and size 0.9, tuned for the ribbon. On a doorway that
    # is itself the light source it blooms every sheet into its neighbours and the picture goes white. Off for
    # this shot; the glow the volume already has is the glow it needs.
    scene.render.use_compositing = False
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.exposure = 1.2

    path = out or os.path.join("/tmp", "zetaverse_portal.png")
    scene.render.filepath = path
    print("@@RENDER@@", path, "device", scene.cycles.device)
    bpy.ops.render.render(write_still=True)

    saved = os.path.join(here, "riemann.blend")
    bpy.ops.wm.save_as_mainfile(filepath=saved)
    print("@@SAVED@@", saved)


main()
