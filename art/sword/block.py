"""Mittelblock der Parierstange mit Zierrändern und dem Edelstein"""

import bmesh
import bpy
import numpy as np
from lib import beads, merge, mesh_obj, resample, rope, sdf_mesh, spline, sstep, tube

from .stoffe import foil_mat
from .werkstatt import CM, C, add, blur

poly = np.array([(6.2, 0), (1.3, 3.35), (-1.7, 3.35), (-3.7, 1.95), (-3.7, -1.95), (-1.7, -3.35), (1.3, -3.35)], float)
e = np.roll(poly, -1, 0) - poly
nr = np.stack([e[:, 1], -e[:, 0]], 1)
nr /= np.linalg.norm(nr, axis=1)[:, None]
if np.dot(nr[0], poly[0]) < 0:
    nr = -nr
cs = (nr * poly).sum(1)


def inset(d):
    pts = []
    for i in range(len(poly)):
        j = (i - 1) % len(poly)
        pts.append(np.linalg.solve(np.array([nr[j], nr[i]]), [cs[j] - d, cs[i] - d]))
    return np.array(pts)


GC = np.array([0.35, 0.0])  # gem centre


def ztop(s):
    st = lambda a: sstep(a - 0.045, a + 0.045, s)
    z = 1.05 * np.ones_like(s)
    z = z - 0.13 * st(0.26) + 0.36 * st(0.70)  # rim | channel 1 | ridge
    z = z - 0.13 * st(0.92) + 0.36 * st(1.32)  # channel 2 | ridge
    z = z - 0.10 * st(1.52) + 0.0 * s
    return z


def enam_of(s):
    return ((s > 0.28) & (s < 0.67) | (s > 0.94) & (s < 1.29)).astype(np.float32)


def block(gold):
    """Block aus einem Abstandsfeld, Email in den Rillen"""
    h = 0.022
    ax = [np.arange(a, b, h, dtype=np.float32) for a, b in ((-3.95, 6.45), (-3.6, 3.6), (-0.02, 2.0))]
    GX, GY = np.meshgrid(ax[0], ax[1], indexing="ij")
    Lp = np.max([nr[i, 0] * GX + nr[i, 1] * GY - cs[i] for i in range(len(poly))], 0)
    s = -Lp
    gr = np.hypot((GX - GC[0]) / 1.42, GY / 1.06)  # gem bezel (oval)
    Z2 = ztop(s)
    bez = 1.72 - 0.12 * sstep(1.0, 0.9, gr)
    Z2 = np.where(gr < 1.22, np.maximum(Z2, bez * sstep(1.24, 1.16, gr) + Z2 * (1 - sstep(1.24, 1.16, gr))), Z2)
    Z2 = np.where(gr < 1.02, Z2 - 1.0 * sstep(1.01, 0.97, gr), Z2)
    Z2 += 0.035 * np.cos(np.arctan2(GY, GX - GC[0]) * 36) * sstep(1.05, 1.1, gr) * sstep(1.2, 1.15, gr)
    F3 = np.empty((len(ax[0]), len(ax[1]), len(ax[2])), np.float32)
    for k, zz in enumerate(ax[2]):
        side = (
            Lp
            + 0.10 * (np.exp(-(((zz - 0.62) / 0.05) ** 2)) + np.exp(-(((zz - 0.40) / 0.05) ** 2)))
            - 0.05 * np.exp(-(((zz - 0.0) / 0.22) ** 2))
        )
        cham = (Lp + zz - 1.05 + 0.05) * 0.7071
        F3[:, :, k] = np.maximum(np.maximum(side, cham), (zz - Z2) * 0.7)
    full = np.concatenate([F3[:, :, :0:-1], F3], 2)[:, :, :]
    v, f = sdf_mesh(full, h, (ax[0][0], ax[1][0], -(ax[2][-1])))
    i = np.clip(((v[:, 0] - ax[0][0]) / h).round().astype(int), 0, len(ax[0]) - 1)
    j = np.clip(((v[:, 1] - ax[1][0]) / h).round().astype(int), 0, len(ax[1]) - 1)
    sv = s[i, j]
    onTop = np.abs(np.abs(v[:, 2]) - Z2[i, j]) < 0.06
    zb = blur(blur(Z2, 7, 0).T, 7, 0).T
    cav = np.where(onTop, (Z2 - zb)[i, j] * 0.8, -0.02 * np.exp(-(((np.abs(v[:, 2]) - 0.51) / 0.1) ** 2)) * 2)
    en = enam_of(sv) * onTop * (gr[i, j] > 1.23)
    band = (np.abs(np.abs(v[:, 2]) - 0.51) < 0.075) * (~onTop)
    add("GuardBlock", (v, f), gold, cav=np.where(en > 0, 0, cav), enam=np.maximum(en, band))


def zierrand(gold):
    """Seile, Perlen und Krallen um den Stein"""
    parts = []
    for sg in (1, -1):
        q = inset(0.80)
        parts.append(
            rope(
                np.c_[
                    resample(np.c_[q, 0 * q[:, :1]], 0.05, True)[:, :2],
                    np.full(len(resample(np.c_[q, 0 * q[:, :1]], 0.05, True)), sg * 1.30),
                ],
                0.075,
                2,
                0.34,
                True,
            )
        )
        q = resample(np.c_[inset(0.13), np.zeros(7)], 0.155, True)
        q[:, 2] = sg * 1.055
        parts.append(beads(q, 0.062))
        t = np.linspace(0, 2 * np.pi, 60, endpoint=False)
        parts.append(
            beads(
                np.stack([GC[0] + 1.33 * 1.42 * np.cos(t), 1.33 * 1.06 * np.sin(t), np.full(60, sg * 1.56)], 1), 0.075
            )
        )
        for a in np.radians([35, 90, 145, 215, 270, 325]):  # claws
            d = np.array([np.cos(a) * 1.42, np.sin(a) * 1.06])
            pth = spline(
                [
                    (GC[0] + d[0] * 1.12, d[1] * 1.12, sg * 1.5),
                    (GC[0] + d[0] * 1.10, d[1] * 1.10, sg * 1.80),
                    (GC[0] + d[0] * 0.98, d[1] * 0.98, sg * 1.93),
                    (GC[0] + d[0] * 0.86, d[1] * 0.86, sg * 1.90),
                ],
                24,
            )
            parts.append(tube(pth, np.linspace(0.15, 0.085, 24), 14))
    add("GuardTrim", merge(parts), gold)


def stein(stoff):
    """Geschliffener Edelstein auf beiden Seiten, dahinter Folie"""
    for sg in (1, -1):
        n = 12
        pts = []
        for rr, zz, off in (
            (0.99, 1.55, 0),
            (0.99, 1.60, 0),
            (0.84, 1.86, 0.5),
            (0.60, 1.99, 0),
            (0.70, 1.22, 0.5),
            (0.0, 0.98, 0),
        ):
            a = (np.arange(n) + off) * 2 * np.pi / n if rr else np.zeros(1)
            pts.append(np.stack([GC[0] + 1.40 * rr * np.cos(a), 1.04 * rr * np.sin(a), np.full(len(a), sg * zz)], 1))
        bm = bmesh.new()
        [bm.verts.new(p * CM) for p in np.vstack(pts)]
        bmesh.ops.convex_hull(bm, input=bm.verts)
        bmesh.ops.dissolve_limit(bm, angle_limit=0.02, verts=bm.verts, edges=bm.edges)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.00012, segments=1, affect="EDGES")
        me = bpy.data.meshes.new("Gem")
        bm.to_mesh(me)
        me.materials.append(stoff)
        C.objects.link(bpy.data.objects.new("Gem", me))
        a = np.linspace(0, 2 * np.pi, 48, endpoint=False)
        cv = np.vstack(
            [np.stack([GC[0] + 1.42 * np.cos(a), 1.06 * np.sin(a), np.full(48, sg * 0.94)], 1), [[GC[0], 0, sg * 0.94]]]
        )
        mesh_obj(
            "GemFoil",
            cv * CM,
            np.stack([np.arange(48), (np.arange(48) + 1) % 48, np.full(48, 48)], 1),
            foil_mat(),
            coll=C,
        )


def ausduennen():
    """Der Block hat viel mehr Dreiecke, als seine Form braucht"""
    gb = bpy.data.objects["GuardBlock"]
    dm = gb.modifiers.new("d", "DECIMATE")
    dm.ratio = 0.38
    me = bpy.data.meshes.new_from_object(gb.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    gb.modifiers.clear()
    gb.data = me
