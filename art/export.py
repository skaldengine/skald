"""Blender-Modelle -> cache/art/models/*.skraw.   blender -b --python art/export.py --
sword|logs|rocks|plants|engraving"""

import bpy, sys, os, numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import skraw
from skraw import Part, to_engine

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = ROOT + "/cache/art/models/"
what = sys.argv[-1]
ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))


def soup(ob):
    """Eckendaten eines Objekts: jede Ecke mit eigener Normale und UV, doppelte zusammengefasst"""
    me = ob.data
    me.calc_loop_triangles()
    nt = len(me.loop_triangles)
    nl = len(me.loops)

    def get(c, k, n, t):
        a = np.empty(n, t)
        c.foreach_get(k, a)
        return a

    loops = get(me.loop_triangles, "loops", nt * 3, np.int32)
    mi = get(me.loop_triangles, "material_index", nt, np.int32)
    co = get(me.vertices, "co", len(me.vertices) * 3, np.float32).reshape(-1, 3)
    vi = get(me.loops, "vertex_index", nl, np.int32)
    no = get(me.corner_normals, "vector", nl * 3, np.float32).reshape(-1, 3)
    uv = (
        get(me.uv_layers[0].data, "uv", nl * 2, np.float32).reshape(-1, 2)
        if me.uv_layers
        else np.zeros((nl, 2), np.float32)
    )
    at = {
        a.name: get(a.data, "value", len(a.data), np.float32)
        for a in me.attributes
        if a.data_type == "FLOAT" and a.domain == "POINT"
    }
    k = np.empty((nl, 4), np.int64)
    k[:, 0] = vi
    q = np.round(no * 2000).astype(np.int64) + 4000
    k[:, 1] = q[:, 0] * 100000000 + q[:, 1] * 10000 + q[:, 2]
    r = np.round(uv * 1e6).astype(np.int64)
    k[:, 2:] = r
    h = k[:, 0] * 0x9E3779B1 ^ k[:, 1] * 0x85EBCA6B ^ k[:, 2] * 0xC2B2AE35 ^ k[:, 3] * 0x27D4EB2F
    _, first, inv = np.unique(h, return_index=True, return_inverse=True)
    return dict(
        co=co[vi[first]],
        no=no[first],
        uv=uv[first],
        at={n: a[vi[first]] for n, a in at.items()},
        tri=inv[loops].reshape(-1, 3),
        mi=mi,
        mats=[m.name.split(".")[0] for m in me.materials],
    )


def outward(d):
    """Objekte mit negativem Volumen nach außen drehen"""
    t = d["tri"]
    p = d["co"] - d["co"].mean(0)
    vol = np.einsum("ij,ij->i", np.cross(p[t[:, 0]], p[t[:, 1]]), p[t[:, 2]]).sum()
    if vol < 0:
        d["tri"] = t[:, ::-1]
        d["no"] = -d["no"]
        print("  umgedreht")
    return d


def take(d, m):
    """nur die Dreiecke m behalten"""
    t = d["tri"][m]
    u, inv = np.unique(t, return_inverse=True)
    return dict(
        co=d["co"][u], no=d["no"][u], uv=d["uv"][u], at={k: a[u] for k, a in d["at"].items()}, tri=inv.reshape(-1, 3)
    )


def cols(n, ao=1.0, snow=0.0, var=0.5, mask=0.0):
    return np.stack([np.broadcast_to(np.asarray(x, np.float32), (n,)) for x in (ao, snow, var, mask)], 1)


def parts_of(ob, conv, world=True):
    """conv(d, material) -> Liste (Name, Daten, Farben, UV)"""
    d = outward(soup(ob))
    M = np.array(ob.matrix_world) if world else np.eye(4)
    R = np.linalg.inv(M[:3, :3]).T
    o = []
    for i, m in enumerate(d["mats"] or ["Snow"]):
        k = d["mi"] == i
        if not k.any():
            continue
        for name, e, col, uv in conv(take(d, k), m):
            if len(e["tri"]):
                o.append((name, e["co"] @ M[:3, :3].T + M[:3, 3], e["no"] @ R.T, e["tri"], uv, col))
    return o


def finish(name, L, axis=to_engine):
    skraw.write(OUT + name + ".skraw", [Part(n, axis(p), axis(q), t, uv, c) for n, p, q, t, uv, c in L])


def split(d, masks):
    """Dreiecke nach der stärksten Maske aufteilen: masks = [(Name, Eckenmaske)], Rest = letzter"""
    rest = np.ones(len(d["tri"]), bool)
    o = []
    for name, m in masks:
        k = rest & m[d["tri"]].any(1)
        rest &= ~k
        o.append((name, take(d, k)))
    return o + [(None, take(d, rest))]


def conv_sword(d, m):
    n = len(d["co"])
    a = d["at"]
    cav = a.get("cav", np.zeros(n))
    ao = np.clip(1 + np.minimum(cav, 0) * 16, 0.22, 1)
    if m == "Steel":
        return [("blade", d, cols(n), d["uv"] * np.array([0.75, 1], np.float32))]
    if m == "OldGold":
        return [("gold", d, cols(n, ao, 0, np.clip(0.5 + cav * 6, 0.2, 0.9), a["enam"]), d["uv"])]
    if m == "Leather":
        return [("grip", d, cols(n, np.clip(1 + np.minimum(cav, 0) * 10, 0.3, 1)), d["uv"])]
    return [("gem", d, cols(n), d["uv"])] if m == "Gem" else []


def conv_log(R0):
    def f(d, m):
        n = len(d["co"])
        if m == "Snow":
            return [("snow", d, cols(n), d["co"][:, :2] * 1.0)]
        a = d["at"]
        p = d["co"]
        R = R0 * 2 * np.pi
        k = max(1, round(R / 0.7))
        out = []
        # UV: x rundherum, y entlang des Stammes (Rinde und Fasern laufen in der Textur senkrecht); die Naht wird an der
        # Ecke verdoppelt
        th = np.arctan2(p[:, 2], p[:, 1]) / (2 * np.pi) + 0.5
        t = d["tri"]
        T = th[t]
        wrap = T.max(1) - T.min(1) > 0.5
        nt = t.copy()
        need = wrap[:, None] & (T < 0.5)
        ids = np.unique(t[need])
        mp = np.full(n, -1)
        mp[ids] = n + np.arange(len(ids))
        nt[need] = mp[t[need]]
        d = dict(
            co=np.vstack([p, p[ids]]),
            no=np.vstack([d["no"], d["no"][ids]]),
            uv=np.stack([np.r_[th, th[ids] + 1] * k * 0.7, np.r_[p[:, 0], p[ids, 0]]], 1).astype(np.float32),
            at={q: np.r_[v, v[ids]] for q, v in a.items()},
            tri=nt,
        )
        a = d["at"]
        for name, e in split(d, [("end", a["endr"] > 0.5), ("burnt", a["char"] > 0.05)]):
            A = e["at"]
            q = len(e["co"])
            ao = 0.30 + 0.70 * ss(0, 0.5, A["fis"])
            if name == "end":
                out.append(("log_end", e, cols(q, 1, 0, 0.5, ss(0.3, 0.8, A["char"])), e["co"][:, 1:] + 0.15))
            elif name == "burnt":
                out.append(
                    ("log_burnt", e, cols(q, ao, 0, ss(0.55, 1.1, A["char"]), ss(0.08, 0.55, A["char"])), e["uv"])
                )
            else:
                out.append(("log", e, cols(q, ao, 0, 0.25 + 0.5 * A["cellr"], A["bare"]), e["uv"]))
        return out

    return f


def conv_nature(d, m):
    n = len(d["co"])
    a = d["at"]
    z = d["co"][:, 2]
    r = np.hypot(d["co"][:, 0], d["co"][:, 1])
    if m == "Rock":
        return [
            (
                "rock",
                d,
                cols(n, np.clip(1 + np.minimum(a["cav"], 0) * 22, 0.3, 1), 0, np.clip(0.5 + a["cav"] * 8, 0.2, 0.8)),
                d["uv"],
            )
        ]
    if m == "Snow":
        return [("snow", d, cols(n), d["co"][:, :2])]
    w = {
        "Needles": ss(0, 0.4, r) * 0.05,
        "Twig": ss(0, 0.4, np.maximum(r, z)) * 0.05,
        "DryGrass": ss(-0.02, 0.22, z) * 0.10,
    }[m]
    return [
        (
            {"Needles": "needles", "Twig": "twig", "DryGrass": "drygrass"}[m],
            d,
            cols(n, 1, 0, a.get("rnd", np.full(n, 0.5)), w),
            d["co"][:, :2],
        )
    ]


if what != "engraving":
    bpy.ops.wm.open_mainfile(filepath=ROOT + "/cache/blend/%s.blend" % {"sword": "sword"}.get(what, "assets_" + what))
O = bpy.data.objects
if what == "sword":
    # Klinge zeigt nach +X, flache Seite nach oben, Ursprung an der Parierstange
    finish("sword", sum([parts_of(o, conv_sword) for o in bpy.data.collections["SWORD"].objects], []))
elif what == "logs":

    def rad(o):
        return float(np.percentile(np.hypot(*soup(o)["co"][::97, 1:].T), 90))

    def grp(c):
        return sum([parts_of(o, conv_log(rad(o))) for o in bpy.data.collections[c].objects], [])

    finish("campfire", grp("CAMPFIRE"))
    finish("woodpile", grp("WOODPILE"))
    finish("fallen_log", grp("FALLEN"))
elif what in ("rocks", "plants"):
    for c in ("ROCKS", "PEBBLES", "CLODS") if what == "rocks" else ("SPRIGS", "SHRUBS", "GRASS", "BITS"):
        for o in bpy.data.collections[c].objects:
            finish(o.name.lower(), parts_of(o, conv_nature))
