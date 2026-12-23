"""Schnelles Bild eines .skraw mit Cycles auf der CPU, um die Form zu beurteilen, ohne die Engine zu starten.
blender -b -P vorschau.py -- <ausgabe.png> <ansicht,ansicht…> <modell.skraw>[@x,y,z[,spiegeln]] …"""

import json, math, struct, sys
import bpy
import numpy as np
from mathutils import Vector

VIEW = {
    "vorn": ((3.6, 1.15, -5.0), (0.1, 0.5, -0.2), 42),
    "hinten": ((-3.7, 1.5, 4.9), (0.0, 0.55, 0.3), 42),
    "seite": ((7.5, 0.75, 0.0), (0, 0.55, 0.0), 48),
    "front": ((0, 0.7, -7.0), (0, 0.55, 0), 60),
    "heck": ((0, 0.8, 7.0), (0, 0.6, 0), 60),
    "oben": ((0.01, 9.0, 0.0), (0, 0, 0), 55),
    "nah": ((1.9, 0.95, -3.1), (0.55, 0.55, -1.7), 45),
    "rad": ((2.6, 0.6, -1.9), (0.9, 0.36, -1.3), 50),
    "innen": ((-0.30, 1.02, 0.42), (-0.12, 0.80, -0.9), 20),
    "hecknah": ((-1.7, 1.1, 3.4), (-0.4, 0.55, 1.9), 40),
}
LOOK = {
    # Farbe, Rauheit, Metall, Klarlack
    "paint": ((0.02, 0.13, 0.42), 0.35, 0.6, 1.0),
    "second": ((0.75, 0.75, 0.72), 0.35, 0.0, 1.0),
    "glass": ((0.02, 0.025, 0.03), 0.02, 0.0, 0.0),
    "clear": ((0.9, 0.9, 0.9), 0.0, 0.0, 0.0),
    "chrome": ((0.8, 0.8, 0.8), 0.08, 1.0, 0.0),
    "rim": ((0.10, 0.10, 0.11), 0.3, 0.9, 0.3),
    "disc": ((0.42, 0.42, 0.43), 0.3, 1.0, 0.0),
    "caliper": ((0.8, 0.45, 0.02), 0.3, 0.0, 1.0),
    "tyre": ((0.018, 0.018, 0.018), 0.75, 0.0, 0.0),
    "carbon": ((0.03, 0.03, 0.032), 0.3, 0.0, 1.0),
    "lamp": ((1, 1, 1), 0.3, 0.0, 0.0),
    "tail": ((0.7, 0.01, 0.01), 0.15, 0.0, 1.0),
    "seat": ((0.05, 0.05, 0.055), 0.8, 0.0, 0.0),
}


def load(path):
    b = open(path, "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    h = json.loads(b[8 : 8 + n])
    o = 8 + n
    v, t = h["verts"], h["tris"]
    take = lambda kind, c, k: np.frombuffer(b, kind, c, k)
    pos = take("<f4", v * 3, o).reshape(-1, 3)
    nrm = take("<f4", v * 3, o + v * 12).reshape(-1, 3)
    o += v * 36
    tri = take("<u4", t * 3, o).reshape(-1, 3)
    return h["materials"], pos, nrm, tri, take("<u4", t, o + t * 12)


def material(name):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    s = m.node_tree.nodes["Principled BSDF"]
    key = next((k for k in LOOK if k in name), None)
    c, r, metal, coat = LOOK.get(key, ((0.03, 0.03, 0.03), 0.55, 0.0, 0.0))
    s.inputs["Base Color"].default_value = (*c, 1)
    s.inputs["Roughness"].default_value = r
    s.inputs["Metallic"].default_value = metal
    s.inputs["Coat Weight"].default_value = coat
    if key in ("glass", "clear"):
        s.inputs["Transmission Weight"].default_value = 1.0
        s.inputs["IOR"].default_value = 1.02
        s.inputs["Base Color"].default_value = (0.45, 0.5, 0.5, 1) if key == "glass" else (1, 1, 1, 1)
        s.inputs["Coat Weight"].default_value = 0.35
    if key == "lamp":
        s.inputs["Emission Color"].default_value = (1, 1, 1, 1)
        s.inputs["Emission Strength"].default_value = 4.0
    return m


def place(spec, i):
    path, _, at = spec.partition("@")
    mats, pos, nrm, tri, tm = load(path)
    at = at.split(",") if at else ["0", "0", "0"]
    pos, nrm, tri = pos.copy(), nrm.copy(), tri.copy()
    if len(at) > 3:
        pos[:, 0] *= -1
        nrm[:, 0] *= -1
        tri = tri[:, ::-1]
    pos += np.float32([float(q) for q in at[:3]])
    turn = lambda v: np.stack([v[:, 0], -v[:, 2], v[:, 1]], -1)
    me = bpy.data.meshes.new(f"m{i}")
    me.from_pydata(turn(pos).tolist(), [], tri.tolist())
    for m in mats:
        me.materials.append(material(m))
    me.polygons.foreach_set("material_index", tm.astype(np.int32))
    me.polygons.foreach_set("use_smooth", np.ones(len(tri), bool))
    me.normals_split_custom_set_from_vertices(turn(nrm).tolist())
    bpy.context.collection.objects.link(bpy.data.objects.new(f"o{i}", me))


a = sys.argv[sys.argv.index("--") + 1 :]
bpy.ops.wm.read_factory_settings(use_empty=True)
for i, spec in enumerate(a[2:]):
    place(spec, i)
sc = bpy.context.scene
sc.render.engine = "CYCLES"
sc.cycles.samples = 48
sc.cycles.use_denoising = True
sc.render.resolution_x, sc.render.resolution_y = 1200, 675
sc.view_settings.view_transform = "AgX"
bpy.ops.mesh.primitive_plane_add(size=200)
ground = bpy.data.materials.new("boden")
ground.use_nodes = True
ground.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.13, 0.13, 0.13, 1)
ground.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.6
bpy.context.object.data.materials.append(ground)
w = bpy.data.worlds.new("w")
sc.world = w
w.use_nodes = True
nt = w.node_tree
bg = nt.nodes["Background"]
# Studio: heller Streifen über dem Horizont, damit Spiegelungen die Form zeigen
tc, sep = nt.nodes.new("ShaderNodeTexCoord"), nt.nodes.new("ShaderNodeSeparateXYZ")
ramp = nt.nodes.new("ShaderNodeValToRGB")
nt.links.new(tc.outputs["Generated"], sep.inputs[0])
nt.links.new(sep.outputs[2], ramp.inputs[0])
nt.links.new(ramp.outputs[0], bg.inputs[0])
e = ramp.color_ramp.elements
e[0].position, e[0].color = 0.0, (0.10, 0.10, 0.11, 1)
e[1].position, e[1].color = 1.0, (0.45, 0.55, 0.75, 1)
for at, c in [(0.05, 0.25), (0.12, 0.9), (0.30, 1.0), (0.36, 0.45)]:
    q = e.new(at)
    q.color = (c, c, c * 1.03, 1)
sun = bpy.data.lights.new("s", "SUN")
sun.energy, sun.angle = 2.5, 0.05
o = bpy.data.objects.new("s", sun)
o.rotation_euler = (math.radians(48), 0, math.radians(35))
bpy.context.collection.objects.link(o)
cam = bpy.data.cameras.new("c")
co = bpy.data.objects.new("c", cam)
bpy.context.collection.objects.link(co)
sc.camera = co
e2b = lambda v: Vector((v[0], -v[2], v[1]))
for v in a[1].split(","):
    at, to, mm = VIEW[v]
    co.location = e2b(at)
    co.rotation_euler = (e2b(to) - e2b(at)).to_track_quat("-Z", "Y").to_euler()
    cam.lens = mm
    cam.clip_start = 0.02
    sc.render.filepath = a[0].replace(".png", f"_{v}.png")
    bpy.ops.render.render(write_still=True)
