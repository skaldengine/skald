"""Felsbrocken und Schneeklumpen"""

import bpy
import numpy as np

from lib import fbm, ico, mesh_obj, worley


def rock_mesh(seed, sub=7, stretch=(1, 0.8, 0.6)):
    v, f = ico(sub)
    rn = np.random.RandomState(seed)
    d = v.copy()
    p = v * np.array(stretch)
    o = rn.uniform(0, 50, 3)
    for _ in range(13):  # chipped planes
        n = rn.normal(size=3)
        n /= np.linalg.norm(n)
        k = rn.uniform(0.55, 0.88) * np.linalg.norm(np.array(stretch) * n)
        e = p @ n - k
        p = p - np.where(e > 0, e * 0.9, 0)[:, None] * n
    F1, F2, cr = worley(p * 2.2 + o)
    big = 0.10 * fbm(p * 1.6 + o, 4) - 0.055 * np.exp(-(((F2 - F1) / 0.05) ** 2))
    h = big + 0.05 * fbm(p * 5 + o, 6, mode="ridge") + 0.012 * fbm(p * 26 + o, 4)
    q = p + d * h[:, None]
    sm = 0.10 * fbm(p * 1.6 + o, 3)
    return q.astype(np.float32), f, np.clip(h - sm - 0.0, -0.2, 0.2) * 0.25


def blobs(centers, radii, voxel, name, mat, coll, seed=0):
    """merge snow blobs into one lumpy skin with a voxel remesh"""
    v, f = ico(2)
    n = len(centers)
    V = (v[None] * radii[:, None, None] * np.array([1, 1, 0.8]) + centers[:, None]).reshape(-1, 3)
    F = (f[None] + (np.arange(n) * len(v))[:, None, None]).reshape(-1, 3)
    ob = mesh_obj(name, V, F, mat, coll=coll)
    m = ob.modifiers.new("r", "REMESH")
    m.mode = "VOXEL"
    m.voxel_size = voxel
    m.use_smooth_shade = True
    sm = ob.modifiers.new("s", "SMOOTH")
    sm.iterations = 3
    sm.factor = 0.5
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
    ob.modifiers.clear()
    ob.data = me
    c = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("co", c)
    c = c.reshape(-1, 3)
    c = c + np.stack([fbm(c * 210 + k * 7 + seed, 4) for k in range(3)], 1) * voxel * 2.4
    me.vertices.foreach_set("co", c.ravel())
    me.update()
    if not me.materials:
        me.materials.append(mat)
    me.shade_smooth()
    return ob
