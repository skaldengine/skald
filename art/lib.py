"""Shared modelling helpers: noise, param surfaces, SDF meshing, scattering, shader building."""

import bpy, numpy as np, math
from mathutils import Matrix, Vector

# ---------------------------------------------------------------- noise
_rs = np.random.RandomState(7)
_P = _rs.permutation(256).astype(np.int32)
_P = np.concatenate([_P, _P, _P])
_G = _rs.normal(size=(256, 3)).astype(np.float32)
_G /= np.linalg.norm(_G, axis=1)[:, None]


def perlin(p):
    """3D gradient noise, p (...,3) -> approx [-1,1]"""
    p = np.asarray(p, np.float32)
    sh = p.shape[:-1]
    p = p.reshape(-1, 3)
    out = np.empty(len(p), np.float32)
    for a in range(0, len(p), 1000000):
        q = p[a : a + 1000000]
        f0 = np.floor(q)
        i = f0.astype(np.int32) & 255
        f = q - f0
        w = f * f * f * (f * (f * 6 - 15) + 10)
        r = 0
        for dx in (0, 1):
            wx = w[:, 0] if dx else 1 - w[:, 0]
            for dy in (0, 1):
                wy = w[:, 1] if dy else 1 - w[:, 1]
                h = _P[_P[(i[:, 0] + dx) & 255] + ((i[:, 1] + dy) & 255)]
                for dz in (0, 1):
                    wz = w[:, 2] if dz else 1 - w[:, 2]
                    g = _G[_P[h + ((i[:, 2] + dz) & 255)]]
                    r = r + wx * wy * wz * (
                        (f[:, 0] - dx) * g[:, 0] + (f[:, 1] - dy) * g[:, 1] + (f[:, 2] - dz) * g[:, 2]
                    )
        out[a : a + 1000000] = r
    return out.reshape(sh) * 1.5


def fbm(p, octaves=5, lac=2.03, gain=0.5, mode=None):
    p = np.asarray(p, np.float32)
    s = 0
    a = 1
    n = 0
    for o in range(octaves):
        v = perlin(p + 17.3 * o)
        if mode == "ridge":
            v = 1 - 2 * np.abs(v)
        elif mode == "billow":
            v = 2 * np.abs(v) - 0.6
        s = s + a * v
        n += a
        a *= gain
        p = p * lac
    return s / n


def sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


# ---------------------------------------------------------------- mesh creation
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


def grid_faces(nu, nv, wrap_v=False, wrap_u=False, off=0, flip=False):
    u = np.arange(nu if wrap_u else nu - 1)
    v = np.arange(nv if wrap_v else nv - 1)
    U, V = np.meshgrid(u, v, indexing="ij")
    U = U.ravel()
    V = V.ravel()
    U2 = (U + 1) % nu
    V2 = (V + 1) % nv
    f = np.stack([U * nv + V, U2 * nv + V, U2 * nv + V2, U * nv + V2], 1) + off
    return f[:, ::-1] if flip else f


def frames(path):
    """parallel transport frames for polyline"""
    p = np.asarray(path, float)
    t = np.gradient(p, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    n = np.zeros_like(p)
    a = np.array([0, 0, 1.0]) if abs(t[0, 2]) < 0.9 else np.array([1.0, 0, 0])
    n[0] = np.cross(t[0], a)
    n[0] /= np.linalg.norm(n[0])
    for i in range(1, len(p)):
        v = n[i - 1] - t[i] * np.dot(n[i - 1], t[i])
        n[i] = v / np.linalg.norm(v)
    return p, t, n, np.cross(t, n)


def tube(path, r, seg=12, closed=False, cap=True):
    """returns verts, faces. r scalar, (n,) or (n,seg)"""
    p, t, n, b = frames(path)
    N = len(p)
    th = np.linspace(0, 2 * np.pi, seg, endpoint=False)
    r = np.asarray(r, float)
    r = np.broadcast_to(r[:, None] if r.ndim == 1 else r, (N, seg))
    v = p[:, None] + r[..., None] * (np.cos(th)[None, :, None] * n[:, None] + np.sin(th)[None, :, None] * b[:, None])
    v = v.reshape(-1, 3)
    f = [grid_faces(N, seg, wrap_v=True, wrap_u=closed)]
    if cap and not closed:
        v = np.vstack([v, p[0], p[-1]])
        i = np.arange(seg)
        j = (i + 1) % seg
        f.append(np.stack([np.full(seg, N * seg), i, j], 1))
        f.append(np.stack([np.full(seg, N * seg + 1), (N - 1) * seg + j, (N - 1) * seg + i], 1))
    return v, f


def resample(path, step, closed=False):
    p = np.asarray(path, float)
    if closed:
        p = np.vstack([p, p[:1]])
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    n = max(3, int(d[-1] / step))
    s = np.linspace(0, d[-1], n, endpoint=not closed)
    return np.stack([np.interp(s, d, p[:, k]) for k in range(3)], 1)


def spline(pts, n=200):
    """Catmull-Rom"""
    p = np.asarray(pts, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    o = []
    m = len(p) - 3
    t = np.linspace(0, m, n)
    k = np.minimum(t.astype(int), m - 1)
    u = (t - k)[:, None]
    a, b, c, d = p[k], p[k + 1], p[k + 2], p[k + 3]
    return 0.5 * ((2 * b) + (-a + c) * u + (2 * a - 5 * b + 4 * c - d) * u**2 + (-a + 3 * b - 3 * c + d) * u**3)


def rope(path, r, strands=2, pitch=0.6, closed=False, seg=10, step=None):
    """twisted wire; returns merged verts, faces"""
    path = resample(path, step or r * 0.6, closed)
    p, t, n, b = frames(path)
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    tot = L[-1]
    if closed:
        tot += np.linalg.norm(p[0] - p[-1])
        pitch = tot / max(1, round(tot / pitch))
    parts = []
    rs = r * (0.5 if strands == 2 else 0.46)
    for k in range(strands):
        ph = 2 * np.pi * (L / pitch + k / strands)
        q = p + (r - rs) * (np.cos(ph)[:, None] * n + np.sin(ph)[:, None] * b)
        parts.append(tube(q, rs, seg, closed=closed))
    return merge(parts)


def merge(parts):
    V = []
    F = {}
    o = 0
    for v, f in parts:
        for a in f if isinstance(f, list) else [f]:
            a = np.asarray(a)
            if len(a):
                F.setdefault(a.shape[1], []).append(a + o)
        V.append(np.asarray(v, np.float32))
        o += len(v)
    return np.vstack(V), [np.vstack(x) for x in F.values()]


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


def lathe_x(s, prof, seg, xdir=1, x0=0, sy=1, sz=1):
    """surface around X axis. s (n,), prof (n,seg)"""
    th = np.linspace(0, 2 * np.pi, seg, endpoint=False)
    x = np.broadcast_to((x0 + xdir * s)[:, None], prof.shape)
    v = np.stack([x, prof * np.cos(th) * sy, prof * np.sin(th) * sz], -1).reshape(-1, 3)
    return v, [grid_faces(len(s), seg, wrap_v=True, flip=xdir > 0)]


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


# ---------------------------------------------------------------- scattering through geometry nodes
def scatter(name, pos, rot, scale, coll_src, idx=None, coll=None):
    """instances children of coll_src (sorted by name) at points"""
    pos = np.asarray(pos, np.float32)
    n = len(pos)
    me = bpy.data.meshes.new(name)
    me.vertices.add(n)
    me.vertices.foreach_set("co", pos.ravel())
    sc = np.asarray(scale, np.float32)
    sc = np.repeat(sc[:, None], 3, 1) if sc.ndim == 1 else sc
    for k, v in (("rot", rot), ("scl", sc)):
        a = me.attributes.new(k, "FLOAT_VECTOR", "POINT")
        a.data.foreach_set("vector", np.asarray(v, np.float32).ravel())
    a = me.attributes.new("idx", "INT", "POINT")
    a.data.foreach_set("value", np.zeros(n, np.int32) if idx is None else np.asarray(idx, np.int32))
    ob = bpy.data.objects.new(name, me)
    (coll or bpy.context.scene.collection).objects.link(ob)
    g = bpy.data.node_groups.new(name + "_gn", "GeometryNodeTree")
    g.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    g.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    N = g.nodes
    L = g.links
    i = N.new("NodeGroupInput")
    o = N.new("NodeGroupOutput")
    iop = N.new("GeometryNodeInstanceOnPoints")
    ci = N.new("GeometryNodeCollectionInfo")
    ci.inputs["Collection"].default_value = coll_src
    ci.inputs["Separate Children"].default_value = True
    ci.inputs["Reset Children"].default_value = True

    def attr(nm, t):
        x = N.new("GeometryNodeInputNamedAttribute")
        x.data_type = t
        x.inputs["Name"].default_value = nm
        return x.outputs["Attribute"]

    L.new(i.outputs[0], iop.inputs["Points"])
    L.new(ci.outputs[0], iop.inputs["Instance"])
    iop.inputs["Pick Instance"].default_value = True
    L.new(attr("idx", "INT"), iop.inputs["Instance Index"])
    e = N.new("FunctionNodeEulerToRotation")
    L.new(attr("rot", "FLOAT_VECTOR"), e.inputs[0])
    L.new(e.outputs[0], iop.inputs["Rotation"])
    L.new(attr("scl", "FLOAT_VECTOR"), iop.inputs["Scale"])
    L.new(iop.outputs[0], o.inputs[0])
    ob.modifiers.new("scatter", "NODES").node_group = g
    return ob


def new_coll(name, hidden=False):
    c = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(c)
    if hidden:
        c.hide_render = True
        c.hide_viewport = True
    return c


# ---------------------------------------------------------------- shader helper
class Sh:
    """tiny DSL around shader nodes"""

    def __init__(s, name):
        s.mat = bpy.data.materials.new(name)
        s.mat.use_nodes = True
        s.t = s.mat.node_tree
        s.N = s.t.nodes
        s.L = s.t.links
        s.bsdf = s.N["Principled BSDF"]
        s.out = s.N["Material Output"]
        s._tc = None

    def set(s, inp, v):
        if hasattr(v, "links") or hasattr(v, "is_output"):
            s.L.new(v, inp)
        elif isinstance(v, (tuple, list)) and len(v) == 3 and inp.type == "RGBA":
            inp.default_value = (*v, 1)
        else:
            inp.default_value = v

    def n(s, typ, props=None, out=0, **inputs):
        x = s.N.new("ShaderNode" + typ)
        for k, v in (props or {}).items():
            setattr(x, k, v)
        for k, v in inputs.items():
            key = int(k[1:]) if k[0] == "_" and k[1:].isdigit() else k.replace("_", " ")
            s.set(x.inputs[key], v)
        return x.outputs[out]

    def obj(s):
        return s.n("TexCoord", out="Object")

    def pos(s):
        return s.n("NewGeometry", out="Position")

    def map(s, vec, scale=(1, 1, 1), loc=(0, 0, 0), rot=(0, 0, 0)):
        return s.n("Mapping", Vector=vec, Scale=scale, Location=loc, Rotation=rot)

    def noise(s, vec, scale, detail=4, rough=0.55, dist=0, out="Fac"):
        x = s.N.new("ShaderNodeTexNoise")
        s.L.new(vec, x.inputs["Vector"])
        for k, v in (("Scale", scale), ("Detail", detail), ("Roughness", rough), ("Distortion", dist)):
            s.set(x.inputs[k], v)
        return x.outputs[0 if out == "Fac" else 1]

    def voro(s, vec, scale, feature="F1", out="Distance", rand=1):
        x = s.N.new("ShaderNodeTexVoronoi")
        x.feature = feature
        s.L.new(vec, x.inputs["Vector"])
        x.inputs["Scale"].default_value = scale
        x.inputs["Randomness"].default_value = rand
        return x.outputs[out]

    def m(s, op, a, b=0.0, c=0.0, clamp=False):
        x = s.N.new("ShaderNodeMath")
        x.operation = op
        x.use_clamp = clamp
        for i, v in enumerate((a, b, c)):
            if i < len(x.inputs):
                s.set(x.inputs[i], v)
        return x.outputs[0]

    def ramp(s, f, a, b, c=0.0, d=1.0, smooth=True):
        x = s.N.new("ShaderNodeMapRange")
        x.interpolation_type = "SMOOTHSTEP" if smooth else "LINEAR"
        x.clamp = True
        for i, v in enumerate((f, a, b, c, d)):
            s.set(x.inputs[i], v)
        return x.outputs[0]

    def cramp(s, f, stops, interp="LINEAR"):
        x = s.N.new("ShaderNodeValToRGB")
        s.L.new(f, x.inputs[0])
        e = x.color_ramp.elements
        x.color_ramp.interpolation = interp
        while len(e) < len(stops):
            e.new(0.5)
        for k, (p, c) in zip(e, stops):
            k.position = p
            k.color = (*c, 1) if len(c) == 3 else c
        return x.outputs[0]

    def mix(s, f, a, b, blend="MIX"):
        x = s.N.new("ShaderNodeMix")
        x.data_type = "RGBA"
        x.blend_type = blend
        s.set(x.inputs[0], f)
        s.set(x.inputs[6], a)
        s.set(x.inputs[7], b)
        return x.outputs[2]

    def attr(s, name):
        return s.n("Attribute", dict(attribute_name=name), out="Fac")

    def bump(s, h, dist, strength=1.0, normal=None):
        x = s.N.new("ShaderNodeBump")
        s.set(x.inputs["Height"], h)
        x.inputs["Distance"].default_value = dist
        s.set(x.inputs["Strength"], strength)
        if normal:
            s.L.new(normal, x.inputs["Normal"])
        return x.outputs[0]

    def point(s):
        return s.n("NewGeometry", out="Pointiness")

    def p(s, **kw):
        for k, v in kw.items():
            s.set(s.bsdf.inputs[k.replace("_", " ")], v)
        return s

    def mixf(s, f, a, b):
        x = s.N.new("ShaderNodeMix")
        x.data_type = "FLOAT"
        s.set(x.inputs[0], f)
        s.set(x.inputs[2], a)
        s.set(x.inputs[3], b)
        return x.outputs[0]


# ---------------------------------------------------------------- cellular noise + natural objects
_J = np.random.RandomState(99).rand(256, 4).astype(np.float32)


def worley(p, jitter=1.0):
    """returns F1, F2, random value of the nearest cell"""
    p = np.asarray(p, np.float32)
    sh = p.shape[:-1]
    p = p.reshape(-1, 3)
    c = np.floor(p)
    f = p - c
    c = c.astype(np.int32)
    F1 = np.full(len(p), 9, np.float32)
    F2 = F1.copy()
    R = np.zeros(len(p), np.float32)
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                h = _P[_P[_P[(c[:, 0] + dx) & 255] + ((c[:, 1] + dy) & 255)] + ((c[:, 2] + dz) & 255)]
                j = _J[h]
                d = np.sqrt(
                    (dx + 0.5 + jitter * (j[:, 0] - 0.5) - f[:, 0]) ** 2
                    + (dy + 0.5 + jitter * (j[:, 1] - 0.5) - f[:, 1]) ** 2
                    + (dz + 0.5 + jitter * (j[:, 2] - 0.5) - f[:, 2]) ** 2
                )
                m = d < F1
                F2 = np.where(m, F1, np.minimum(F2, d))
                R = np.where(m, j[:, 3], R)
                F1 = np.where(m, d, F1)
    return F1.reshape(sh), F2.reshape(sh), R.reshape(sh)


def vnormals(v, f):
    n = np.zeros_like(v, np.float64)
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    fn = np.cross(b - a, c - a) if f.shape[1] == 3 else np.cross(c - a, v[f[:, 3]] - b)
    for k in range(f.shape[1]):
        for ax in range(3):
            n[:, ax] += np.bincount(f[:, k], fn[:, ax], len(v))
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-12)


def snow_cap(v, n, thick, seed=0, lo=0.35, hi=0.85, fq=9, minz=-9, mask=1.0):
    """snow layer sitting on the upward facing part of a mesh; dives inside of the object where there is no snow"""
    nz = n[:, 2] + 0.28 * fbm(v * fq + seed, 4) + 0.12 * fbm(v * fq * 5 + seed, 3)
    m = sstep(lo, hi, nz) * sstep(minz, minz + 0.05, v[:, 2]) * mask
    h = (
        thick * (m**0.55) * (1 + 0.35 * fbm(v * fq * 1.7 + seed + 5, 4))
        + 0.05 * thick * fbm(v * fq * 14, 3)
        - thick * 0.30 * (1 - m)
        - 0.002
    )
    return v + np.stack([n[:, 0] * 0.35, n[:, 1] * 0.35, 0.65 + 0.35 * np.abs(n[:, 2])], 1) * h[:, None]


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


def capped(v, f, thick, seed=0, it=40, **kw):
    """smooth, soft snow cap for a rough object"""
    q = smooth_v(v, f, it)
    return snow_cap(q, vnormals(q, f), thick, seed, **kw)
