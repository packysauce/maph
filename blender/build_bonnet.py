"""A bonnet with ruffles, from the portal's own machinery.

Run:  blender -b -P blender/build_bonnet.py -- [--out FILE] [--render FILE] [--lobes N]

The zetaverse portal is a **doorway**: a box of zeta you look through. A bonnet is the same field worn instead of
entered -- a dome over the head with a gathered brim, and the gather is the whole of the silhouette. So this is not a
new idea, it is the portal's geometry bent round: a spherical cap where the radius carries a **cosine in the azimuth**
whose amplitude grows toward the rim, so the flutes are deepest where the fabric is gathered and vanish at the crown.

Three numbers decide the shape, and they are the three a milliner would name:

    lobes    how many pleats round the head   -- 18 reads as a bonnet, 8 as a mushroom, 40 as corrugated
    gather   how deep the pleats cut          -- 0.10 of the radius is cloth, 0.30 is a stiffened frill
    flare    how far the brim lifts from the face

Measured on the way here, because each cost a render:

* **the pleat has to move in and out *and* up and down.** A radius-only cosine reads as a cog from every angle: the
  rim stays a flat circle and the eye sees teeth. Carrying the same cosine into `z` tips each flute, and the rim
  becomes scalloped rather than notched.
* **the crown must be round.** The amplitude is multiplied by `(theta / theta_max) ** 2`, so it is zero at the pole
  by construction and the top never puckers. A linear ramp leaves a visible crease at the first ring.
* **the brim is a separate sheet.** Made by continuing the dome past the rim, the gather and the dome fight over the
  same normals and the whole thing shades as one crumpled surface.

Headless only: a volume plus the Metal device took Blender down with `malloc` corruption twice in earlier work, and
the same caution applies to a heavy subdivision. `--render` uses EEVEE at 512 px, which is enough to judge the pleats.
"""

import math
import os
import sys

import bpy
import bmesh


def parse():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    out = "/tmp/bonnet.blend"
    render = None
    lobes = 18
    if "--out" in argv:
        out = argv[argv.index("--out") + 1]
    if "--render" in argv:
        render = argv[argv.index("--render") + 1]
    if "--lobes" in argv:
        lobes = int(argv[argv.index("--lobes") + 1])
    return out, render, lobes


def ring_count(theta_max, gauge):
    """Rings from the pole to the rim. The gauge is the cap's height in rings per radian."""
    return max(6, int(theta_max * gauge))


def bonnet_mesh(lobes, gather=0.13, flare=0.55, radius=1.0, theta_max=math.radians(104.0),
                sectors=288, gauge=48, brim_rings=16, brim_reach=0.30, brim_drop=0.22,
                brim_lobes=None):
    """A dome with a gathered brim, as one bmesh.

    One parametric surface over `(u, phi)`, where `u` runs from the crown to the outer edge of the brim and the two
    halves are joined at `u = SPLIT`:

    ```text
      u < SPLIT    the dome     theta = theta_max * (u / SPLIT)
      u >= SPLIT   the brim     r and z run outward and down, and the gather grows with the distance
    ```

    Continuing one surface is what makes the pleats **continuous** from crown to hem; a separate brim object shades as
    a second thing and the seam reads as a crease.

    The gather is `gather * cos(lobes * phi)` weighted by how far up the surface you are, so it is zero at the crown
    (no pucker) and full at the hem, and the same cosine tips `z` -- a radius-only wave reads as a cog, because the
    rim stays a flat circle and the eye sees teeth rather than cloth.
    """
    SPLIT = 0.72
    brim_lobes = brim_lobes or lobes * 3
    rings = ring_count(SPLIT * theta_max, gauge) + brim_rings
    mesh = bmesh.new()
    grid = []

    for j in range(rings + 1):
        u = j / rings
        ring = []
        for i in range(sectors):
            phi = 2.0 * math.pi * (i / sectors)
            ripple = math.cos(lobes * phi)
            # the ruffles are a **fine** wave. Giving the brim the dome's lobe count at a larger amplitude made
            # blades -- eighteen separated spokes, which is a sunburst and not a gathered hem. Three times the lobes
            # at a third of the depth is a corrugated band, which is what a ruffle is.
            brim_ripple = math.cos(brim_lobes * phi)
            if u <= SPLIT:
                theta = theta_max * (u / SPLIT)
                shaped = (theta / theta_max) ** 2
                r = radius * math.sin(theta) * (1.0 + gather * ripple * shaped)
                z = radius * math.cos(theta) + gather * ripple * shaped * radius * 0.45
            else:
                # the brim: outward and down from the rim, with the gather growing as the fabric opens out
                s = (u - SPLIT) / (1.0 - SPLIT)
                theta = theta_max
                base_r = radius * math.sin(theta)
                # a band that flares, corrugated at `brim_lobes` and only lightly in and out
                r = base_r * (1.0 + brim_reach * s) * (1.0 + gather * 0.34 * brim_ripple)
                z = radius * math.cos(theta) * (1.0 - brim_drop * s)
                # the hem rises and falls with the corrugation -- this is the ruffle, and it is mostly in `z`
                z += 0.055 * radius * brim_ripple * (0.35 + 0.65 * s)
            ring.append(mesh.verts.new((r * math.cos(phi), r * math.sin(phi), z)))
        grid.append(ring)

    for j in range(rings):
        for i in range(sectors):
            a = grid[j][i]
            b = grid[j][(i + 1) % sectors]
            c = grid[j + 1][(i + 1) % sectors]
            d = grid[j + 1][i]
            try:
                mesh.faces.new((a, b, c, d))
            except ValueError:
                # the crown's first ring collapses to the pole; a degenerate quad there is expected
                pass

    pole = mesh.verts.new((0.0, 0.0, radius))
    top = grid[0]
    for i in range(sectors):
        mesh.faces.new((pole, top[(i + 1) % sectors], top[i]))

    return mesh


def solidify(obj, thickness):
    """Give the sheet a shell so it shades as cloth and not as paper."""
    mod = obj.modifiers.new(name="Shell", type="SOLIDIFY")
    mod.thickness = thickness
    mod.offset = 0.0
    return obj


def cloth_material(name, lobes):
    """A fabric: soft base, a ribbon-fine sheen, and a colour that follows the pleats."""
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    tree = material.node_tree
    nodes, links = tree.nodes, tree.links
    for node in list(nodes):
        nodes.remove(node)

    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    geometry = nodes.new("ShaderNodeNewGeometry")
    # the pleats are a function of the azimuth, so the material reads the same angle the mesh does
    separate = nodes.new("ShaderNodeSeparateXYZ")
    angle = nodes.new("ShaderNodeMath")
    angle.operation = "ARCTAN2"
    ramp = nodes.new("ShaderNodeValToRGB")
    wave = nodes.new("ShaderNodeTexWave")
    wave.wave_type = "RINGS"
    wave.inputs["Scale"].default_value = float(lobes) * 0.5

    links.new(geometry.outputs["Position"], separate.inputs["Vector"])
    links.new(separate.outputs["Y"], angle.inputs[0])
    links.new(separate.outputs["X"], angle.inputs[1])
    links.new(angle.outputs["Value"], ramp.inputs["Fac"])
    links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])
    links.new(wave.outputs["Fac"], bsdf.inputs["Roughness"])

    # cream to rose, the way a lining shows at the gather
    ramp.color_ramp.elements[0].color = (0.95, 0.90, 0.76, 1.0)
    ramp.color_ramp.elements[1].color = (0.52, 0.20, 0.26, 1.0)
    bsdf.inputs["Sheen Weight"].default_value = 0.6
    bsdf.inputs["Roughness"].default_value = 0.75
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return material


def stage(bonnet):
    """A camera and a key light, aimed at the crown, so `--render` frames the pleats rather than the floor."""
    scene = bpy.context.scene
    camera_data = bpy.data.cameras.new("BonnetCamera")
    camera = bpy.data.objects.new("BonnetCamera", camera_data)
    scene.collection.objects.link(camera)
    # far enough back that the *hem* is in frame: at 2.1 the camera sat inside the rim and the render was a
    # ribbed dome cut off at the bottom, which is not a bonnet
    camera.location = (3.4, -3.4, 1.9)
    camera.rotation_euler = (math.radians(72.0), 0.0, math.radians(45.0))
    camera_data.lens = 45.0
    scene.camera = camera

    key_data = bpy.data.lights.new("Key", type="AREA")
    key_data.energy = 90.0
    key_data.size = 2.2
    key = bpy.data.objects.new("Key", key_data)
    key.location = (2.4, -2.0, 2.6)
    key.rotation_euler = (math.radians(50.0), 0.0, math.radians(50.0))
    scene.collection.objects.link(key)
    return scene


def main():
    out, render, lobes = parse()
    # a clean file: the bonnet is the whole subject and a leftover scene would put a box of haze round it
    bpy.ops.wm.read_factory_settings(use_empty=True)

    mesh = bonnet_mesh(lobes=lobes)
    made = bpy.data.meshes.new("BonnetMesh")
    mesh.to_mesh(made)
    mesh.free()
    bonnet = bpy.data.objects.new("Bonnet", made)
    bpy.context.scene.collection.objects.link(bonnet)
    solidify(bonnet, thickness=0.012)
    bonnet.data.materials.append(cloth_material("BonnetCloth", lobes))

    print(f"@@BONNET@@ lobes={lobes} verts={len(bonnet.data.vertices)} faces={len(bonnet.data.polygons)}")
    # the silhouette test: the rim's radius must vary, or the gather produced nothing
    rim = [v for v in bonnet.data.vertices if v.co.z < 0.0]
    if rim:
        radii = [math.hypot(v.co.x, v.co.y) for v in rim]
        print(f"@@BONNET@@ rim_r min={min(radii):.4f} max={max(radii):.4f} "
              f"gather={(max(radii) - min(radii)):.4f}")
        if max(radii) - min(radii) < 0.01:
            raise RuntimeError("maph: the rim is a circle -- the gather did not reach the mesh")

    stage(bonnet)
    if render:
        scene = bpy.context.scene
        # 5.3 spells it `BLENDER_EEVEE`; `_NEXT` was the 4.x name and is refused as an enum value
        scene.render.engine = "BLENDER_EEVEE"
        scene.render.resolution_x = 512
        scene.render.resolution_y = 512
        scene.render.filepath = render
        bpy.ops.render.render(write_still=True)
        print(f"@@BONNET@@ rendered {render}")

    bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out))
    print(f"@@BONNET@@ saved {out}")


if __name__ == "__main__":
    main()
