"""Kahle Sträucher und Gras"""

import bpy
import numpy as np

from lib import beads, fbm, merge, mesh_obj, tube
from .fels import blobs


def shrub(name, seed, coll, mats, H=0.30, snow=0.5):
    """leafless spiky shrub"""
    rn = np.random.RandomState(seed)
    parts = []
    SP = []

    def grow(p, d, l, r, lev):
        n = 14
        pts = [p]
        for i in range(n):
            d = d + rn.normal(size=3) * 0.10 + np.array([0, 0, 0.018])
            d /= np.linalg.norm(d)
            pts.append(pts[-1] + d * l / n)
        pts = np.array(pts)
        parts.append(tube(pts, np.linspace(r, r * 0.45, n + 1), 7))
        flat = 1 - abs(d[2]) * 0.6
        k = rn.rand(int(l / 0.0016)) < flat
        u = rn.uniform(0, n, k.sum())
        q = np.stack([np.interp(u, np.arange(n + 1), pts[:, i]) for i in range(3)], 1)
        SP.append(q)
        if lev:
            for i in range(rn.randint(3, 6)):
                j = rn.randint(3, n)
                e = d + rn.normal(size=3) * 0.62
                e /= np.linalg.norm(e)
                grow(pts[j], e, l * rn.uniform(0.40, 0.68), r * 0.58, lev - 1)

    for i in range(6):
        a = rn.uniform(0, 6.28)
        e = np.array([np.cos(a) * rn.uniform(0.3, 1.2), np.sin(a) * rn.uniform(0.3, 1.2), 1.0])
        grow(
            np.array([rn.normal() * 0.012, rn.normal() * 0.012, -0.02]),
            e / np.linalg.norm(e),
            H * rn.uniform(0.6, 1),
            0.0027,
            3,
        )
    a = mesh_obj(name + "_a", *merge(parts), mats[0], coll=coll)
    SP = np.vstack(SP)
    nn = fbm(SP * 24 + seed, 3)
    m = nn > 0.36 - 0.5 * snow
    SP = SP[m]
    r = rn.uniform(0.0013, 0.0024, len(SP)) + 0.006 * np.clip(nn[m] - 0.36 + 0.5 * snow, 0, 0.5)
    SP[:, 2] += 0.0010 + r * 0.5
    SP += rn.normal(size=SP.shape) * 0.0009
    return [a, blobs(SP, r, 0.0012, name + "_c", mats[2], coll, seed)]


def join(objs, name):
    for o in bpy.context.view_layer.objects:
        o.select_set(False)
    with bpy.context.temp_override(
        active_object=objs[0], object=objs[0], selected_objects=objs, selected_editable_objects=objs
    ):
        bpy.ops.object.join()
    objs[0].name = name
    return objs[0]


def grass(name, seed, coll, mat, H=0.2):
    rn = np.random.RandomState(seed)
    P = []
    for i in range(16):
        a = rn.uniform(0, 6.28)
        h = H * rn.uniform(0.45, 1.1)
        b = h * rn.uniform(0.1, 0.7)
        t = np.linspace(0, 1, 18)
        q = np.stack(
            [
                np.cos(a) * (rn.uniform(0, 0.012) + b * t**2.2),
                np.sin(a) * (rn.uniform(0, 0.012) + b * t**2.2),
                h * t - 0.03 - 0.25 * b * t**3,
            ],
            1,
        )
        P.append(tube(q, np.linspace(0.0013, 0.0004, 18), 5))
        if rn.rand() < 0.6:
            c = q[-7:]
            P.append(beads(np.repeat(c, 3, 0) + rn.normal(size=(21, 3)) * 0.0022, rn.uniform(0.0010, 0.0021, 21), 1))
    return mesh_obj(name, *merge(P), mat, coll=coll)
