"""Netze in Blender anlegen, Kugeln, Flächen aus Abstandsfeldern, Normalen"""

import bpy
import numpy as np


def mesh_obj(name, verts, faces, mat=None, attrs=None, uv=None, smooth=True, coll=None):
    """faces: (F,k) int array (k=3|4) or list of such arrays"""
    verts = np.asarray(verts, np.float32).reshape(-1, 3)
    fl = faces if isinstance(faces, list) else [faces]
    fl = [np.asarray(f, np.int32) for f in fl if len(f)]
    me = bpy.data.meshes.new(name)
    me.vertices.add(len(verts))
    me.vertices.foreach_set("co", verts.ravel())
    loops = np.concatenate([f.ravel() for f in fl])
    tot = np.concatenate([np.full(len(f), f.shape[1], np.int32) for f in fl])
    start = np.concatenate([[0], np.cumsum(tot)[:-1]]).astype(np.int32)
    me.loops.add(len(loops))
    me.loops.foreach_set("vertex_index", loops)
    me.polygons.add(len(tot))
    me.polygons.foreach_set("loop_start", start)
    me.update(calc_edges=True)
    if uv is not None:
        l = me.uv_layers.new(name="UVMap")
        l.data.foreach_set("uv", np.asarray(uv, np.float32)[loops].ravel())
    for k, v in (attrs or {}).items():
        a = me.attributes.new(k, "FLOAT", "POINT")
        a.data.foreach_set("value", np.asarray(v, np.float32).ravel())
    if smooth:
        me.shade_smooth()
    else:
        me.shade_flat()
    if me.validate():
        print("mesh fixed:", name)
    ob = bpy.data.objects.new(name, me)
    if mat:
        me.materials.append(mat)
    (coll or bpy.context.scene.collection).objects.link(ob)
    return ob


_ico = {}


def ico(sub):
    if sub not in _ico:
        import bmesh

        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=sub, radius=1)
        _ico[sub] = (
            np.array([v.co[:] for v in bm.verts], np.float32),
            np.array([[v.index for v in f.verts] for f in bm.faces], np.int32),
        )
        bm.free()
    return _ico[sub]


def beads(centers, r, sub=2):
    v, f = ico(sub)
    c = np.asarray(centers, np.float32)
    r = np.broadcast_to(np.asarray(r, np.float32), (len(c),))
    V = (v[None] * r[:, None, None] + c[:, None]).reshape(-1, 3)
    F = (f[None] + (np.arange(len(c)) * len(v))[:, None, None]).reshape(-1, 3)
    return V, [F]


def sdf_mesh(field, h, origin):
    import openvdb as vdb

    g = vdb.FloatGrid(float(h * 4))
    g.copyFromArray(np.clip(field, -4 * h, 4 * h).astype(np.float32))
    v, q = g.convertToQuads(0.0)
    return np.asarray(v) * h + np.asarray(origin), [np.asarray(q)[:, ::-1].astype(np.int32)]


def normals(ob):
    n = np.empty(len(ob.data.vertices) * 3, np.float32)
    ob.data.vertices.foreach_get("normal", n)
    return n.reshape(-1, 3)


def vnormals(v, f):
    n = np.zeros_like(v, np.float64)
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    fn = np.cross(b - a, c - a) if f.shape[1] == 3 else np.cross(c - a, v[f[:, 3]] - b)
    for k in range(f.shape[1]):
        for ax in range(3):
            n[:, ax] += np.bincount(f[:, k], fn[:, ax], len(v))
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-12)


def smooth_v(v, f, it):
    k = f.shape[1]
    a = f.ravel()
    b = np.roll(f, -1, 1).ravel()
    I = np.concatenate([a, b])
    J = np.concatenate([b, a])
    cnt = np.bincount(I, minlength=len(v))[:, None]
    v = v.astype(np.float64)
    for _ in range(it):
        v = 0.3 * v + 0.7 * np.stack([np.bincount(I, v[J, k], len(v)) for k in range(3)], 1) / cnt
    return v.astype(np.float32)
