"""Kutte: Rock, Umhang, Schulterkragen und zusammengefallene Kapuze fallen als Stoff auf den Körper.
python platz.py cpu -- blender -b --factory-startup -P art/labor/gesichter/kutte.py  →  cache/gesichter/kutte.npz"""

import os, sys, time
import bpy
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from leib import koerper

ZIEL = "cache/gesichter/kutte.npz"
zu_blender = lambda p: np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)
zu_engine = lambda p: np.stack([p[..., 0], p[..., 2], -p[..., 1]], -1)
rng = np.random.default_rng(5)


def netz(name, v, f):
    m = bpy.data.meshes.new(name)
    m.from_pydata(zu_blender(np.asarray(v)).tolist(), [], np.asarray(f).tolist())
    m.update()
    o = bpy.data.objects.new(name, m)
    bpy.context.scene.collection.objects.link(o)
    return o


def huelle():
    """Körper als Netz: Abstandsfeld auf einem Gitter"""
    s = 0.012
    ax = [np.arange(a, b, s) for a, b in ((-0.34, 0.34), (0.0, 1.62), (-0.34, 0.2))]
    g = np.stack(np.meshgrid(*ax, indexing="ij"), -1)
    d = koerper(g)
    # Marching Cubes gibt es in Blender nicht: Metaebene über Voxel-Remesh
    innen = np.argwhere(d < 0)
    rand = [
        q
        for q in innen
        if (d[tuple(np.minimum(q + 1, np.array(d.shape) - 1))] > 0)
        or (d[tuple(np.maximum(q - 1, 0))] > 0)
        or any(
            d[tuple(np.clip(q + e, 0, np.array(d.shape) - 1))] > 0
            for e in np.vstack([np.eye(3, dtype=int), -np.eye(3, dtype=int)])
        )
    ]
    v, f = [], []
    W = np.array([[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) - 0.5
    Q = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [2, 3, 7, 6], [1, 2, 6, 5], [0, 4, 7, 3]]
    for q in rand:
        b = len(v)
        v.extend((np.array([ax[k][q[k]] for k in range(3)]) + W * s * 1.02).tolist())
        f.extend([[b + i for i in e] for e in Q])
    o = netz("leib", v, f)
    r = o.modifiers.new("r", "REMESH")
    r.mode, r.voxel_size = "VOXEL", 0.012
    fest(o)
    # Auf die wahre Oberfläche ziehen
    p = zu_engine(orte(o))
    for _ in range(4):
        e = 1e-3
        d = koerper(p)
        n = np.stack([koerper(p + np.eye(3)[k] * e) - koerper(p - np.eye(3)[k] * e) for k in range(3)], -1)
        p -= d[:, None] * n / np.linalg.norm(n, axis=1, keepdims=True).clip(1e-9)
    o.data.vertices.foreach_set("co", zu_blender(p).astype(np.float32).ravel())
    o.data.update()
    return o


def orte(o):
    a = np.empty(len(o.data.vertices) * 3, np.float32)
    o.data.vertices.foreach_get("co", a)
    return a.reshape(-1, 3).astype(float)


def fest(o):
    """Alle Modifikatoren anwenden"""
    dg = bpy.context.evaluated_depsgraph_get()
    m = bpy.data.meshes.new_from_object(o.evaluated_get(dg))
    o.modifiers.clear()
    o.data = m


def hindernis(o, dick=0.005):
    o.modifiers.new("k", "COLLISION")
    o.collision.thickness_outer, o.collision.thickness_inner = dick, 0.02
    o.collision.cloth_friction = 12


def fallen(o, pin, bilder, biege, steif=22.0, masse=0.35, selbst=True, druck=None):
    g = o.vertex_groups.new(name="pin")
    for i, w in enumerate(pin):
        if w > 0:
            g.add([i], float(w), "REPLACE")
    c = o.modifiers.new("c", "CLOTH")
    s, k = c.settings, c.collision_settings
    s.quality, s.mass, s.air_damping = 7, masse, 1.5
    s.tension_stiffness = s.compression_stiffness = steif
    s.shear_stiffness, s.bending_stiffness = steif * 0.4, biege
    s.tension_damping = s.compression_damping = 8
    if max(pin) > 0:
        s.vertex_group_mass = "pin"
    k.collision_quality, k.distance_min = 4, 0.004
    k.use_self_collision, k.self_distance_min = selbst, 0.005
    sc = bpy.context.scene
    c.point_cache.frame_end = sc.frame_end = bilder
    t = time.time()
    for b in range(1, bilder + 1):
        sc.frame_set(b)
    fest(o)
    print("%s: %d Ecken, %.0f s" % (o.name, len(o.data.vertices), time.time() - t), flush=True)


def ring(name, n, reihen, form):
    """Schlauch oder Kragen: form(Winkel, 0..1) → Orte"""
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    v = np.concatenate([form(a, k / (reihen - 1)) for k in range(reihen)])
    f = [
        [k * n + i, k * n + (i + 1) % n, (k + 1) * n + (i + 1) % n, (k + 1) * n + i]
        for k in range(reihen - 1)
        for i in range(n)
    ]
    o = netz(name, v, f)
    u = np.stack([np.tile(a / (2 * np.pi), reihen), np.repeat(np.linspace(0, 1, reihen), n)], 1)
    return o, u


def rock(a, t):
    r = 0.155 + 0.05 * t + 0.030 * np.sin(a * 17 + 0.6 * np.sin(a * 3)) * (0.35 + t)
    return np.stack([np.cos(a) * r * 1.12, np.full_like(a, 1.04 - 1.02 * t), np.sin(a) * r * 0.95], 1)


def glocke(a, t, innen, aussen, fall, weit, hoch, wogen):
    """Erst flach über die Schultern, dann glockig nach unten. So viel weiter als der Körper, dass es Falten wirft"""
    lang = aussen - innen + fall
    flach = np.clip(t * lang / (aussen - innen), 0, 1)
    tief = np.clip((t * lang - (aussen - innen)) / fall, 0, 1)
    r = innen + (aussen - innen) * flach + weit * tief + wogen * np.sin(a * 13 + 0.9 * np.sin(a * 2)) * tief
    y = np.full_like(a, hoch + 0.02 * (1 - flach) - fall * tief)
    return np.stack([np.cos(a) * r * 1.05, y, np.sin(a) * r * (1 - 0.26 * flach) + 0.015], 1)


def umhang(a, t):
    return glocke(a, t, 0.082, 0.285, 0.50, 0.075, 1.500, 0.016)


def kragen(a, t):
    return glocke(a, t, 0.080, 0.300, 0.085, 0.022, 1.535, 0.010)


def kapuze(a, t):
    """Schlauch mit etwas zu viel Stoff um den Hals, hinten höher und weiter"""
    hinten = 0.5 + 0.5 * np.sin(a)
    r = 0.104 + 0.040 * hinten + 0.006 * np.sin(a * 4 + t * 3)
    return np.stack([np.cos(a) * r, 1.535 + (0.075 + 0.13 * hinten) * t, np.sin(a) * r + 0.02 + 0.03 * hinten], 1)


def main():
    leib = huelle()
    hindernis(leib)
    out = {}
    for name, n, reihen, form, bilder, biege, oben in (
        ("rock", 150, 40, rock, 40, 0.6, True),
        ("umhang", 230, 44, umhang, 90, 3.0, True),
        ("kragen", 190, 22, kragen, 70, 3.0, True),
        ("kapuze", 130, 22, kapuze, 60, 2.0, False),
    ):
        o, u = ring(name, n, reihen, form)
        fallen(o, np.where(np.arange(n * reihen) < n, 1.0, 0.0) if oben else np.zeros(n * reihen), bilder, biege)
        hindernis(o, 0.004)
        out[name + "_p"] = zu_engine(orte(o))
        out[name + "_uv"] = u
        out[name + "_n"] = np.array([n, reihen])
        np.savez(ZIEL, **out)
    out["leib_p"] = zu_engine(orte(leib))
    m = leib.data
    m.calc_loop_triangles()
    out["leib_t"] = np.array([list(t.vertices) for t in m.loop_triangles])
    np.savez(ZIEL, **out)


main()
