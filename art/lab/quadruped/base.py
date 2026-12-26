import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path.insert(0, os.path.join(ROOT, "art"))
import numpy as np
import sdf as S
from noises import noise  # noqa: F401
from skraw import Part, write  # noqa: F401

F = np.float32
TARGET = os.path.join(ROOT, "tests", "lab")
V = S.V


def mirror(p):
    return np.abs(p[:, :1]) * V(1, 0, 0) + p * V(0, 1, 1)


class Skeleton:
    def __init__(s):
        s.name, s.parents, s.place, s.limbs = [], [], [], []

    def new(s, name, parents, place):
        s.name.append(name)
        s.parents.append(s.name.index(parents) if parents else -1)
        s.place.append(np.array(place, F))
        return name

    def pair(s, name, parents, place, **k):
        for side, v in (("_l", -1), ("_r", 1)):
            s.new(
                name + side, parents[:-1] + side if parents[-1] == "*" else parents, (place[0] * v, place[1], place[2])
            )

    def wo(s, name):
        return s.place[s.name.index(name)]

    def joint(s, bone, a, b, ra, rb, stroke=None, soft=1.0):
        a, b = np.array(a, F), np.array(b, F)
        stroke = b - a if stroke is None else np.array(stroke, F)
        s.limbs.append((s.name.index(bone), a, b, ra, rb, stroke / np.linalg.norm(stroke), soft))

    def joint2(s, bone, a, b, ra, rb, stroke=None, soft=1.0):
        for side, v in (("_l", -1), ("_r", 1)):
            m = lambda q: None if q is None else (q[0] * v, q[1], q[2])
            s.joint(bone + side, m(a), m(b), ra, rb, m(stroke), soft)

    def bone(s):
        return [
            dict(
                name=n, parent=e, pos=[float(x) for x in (o - (s.place[e] if e >= 0 else 0))], rot=[0.0, 0.0, 0.0, 1.0]
            )
            for n, e, o in zip(s.name, s.parents, s.place)
        ]

    def skin(s, p, reach=0.022, only=None, never=()):
        W = np.zeros((len(p), len(s.name)), F)
        stroke = np.zeros((len(p), 3), F)
        d = []
        for k, a, b, ra, rb, st, soft in s.limbs:
            e, h = S.seg(p, a, b)
            e = (e - (ra + (rb - ra) * h)) / soft
            if s.name[k].endswith("_l"):
                e = e + np.maximum(p[:, 0] + 0.004, 0) * 6
            elif s.name[k].endswith("_r"):
                e = e + np.maximum(0.004 - p[:, 0], 0) * 6
            if (only is not None and s.name[k] not in only) or s.name[k] in never:
                e = e + 9
            d.append(e)
        d = np.stack(d, 1)
        w = np.exp(-(d - d.min(1, keepdims=True)) / reach)
        for i, g in enumerate(s.limbs):
            W[:, g[0]] += w[:, i]
            stroke += w[:, i : i + 1] * g[5]
        j = np.argsort(-W, 1)[:, :4]
        g = np.take_along_axis(W, j, 1)
        g[g < 0.02 * g[:, :1]] = 0
        g /= g.sum(1, keepdims=True)
        return j.astype(np.uint8), g, stroke / S.ln(stroke)[:, None].clip(1e-6)


def torso(p, cuts, corner=2.2):
    q = np.array(cuts, F)
    q = q[np.argsort(q[:, 0])]
    from scipy.interpolate import PchipInterpolator

    z = p[:, 2].clip(q[0, 0], q[-1, 0])
    o, u, b = PchipInterpolator(q[:, 0], q[:, 1:])(z).astype(F).T
    m, h = (o + u) / 2, (o - u) / 2
    x, y = np.abs(p[:, 0]) / b, np.abs(p[:, 1] - m) / h
    r = (x**corner + y**corner) ** (1 / corner)
    d = (r - 1) * np.minimum(b, h) * (0.55 + 0.45 * np.minimum(b, h) / np.maximum(b, h))
    d = np.where(r > 1, np.maximum(d, 0), d)
    before = np.maximum(q[0, 0] - p[:, 2], p[:, 2] - q[-1, 0])
    return np.where(before > 0, np.sqrt(np.maximum(d, 0) ** 2 + before**2), d)


def show(file, parts, gaze="side", high=900, middle=(0, 0.5, 0), wide=1.8, colour=None):
    from PIL import Image

    R = {
        "side": S.rot("y", -90),
        "front": S.rot("y", 180),
        "slanted": S.rot("x", 12) @ S.rot("y", 215),
        "upper": S.rot("x", 90),
        "behind": S.rot("y", 20),
    }[gaze]
    deep = np.full((high, high), 1e9, F)
    picture = np.full((high, high, 3), 0.18, F)
    light = V(-0.4, 0.75, 0.55) / np.linalg.norm(V(-0.4, 0.75, 0.55))
    for t in parts:
        a, b, c = t.pos[t.tris[:, 0]], t.pos[t.tris[:, 1]], t.pos[t.tris[:, 2]]
        n = max(1, int(np.ceil(np.sqrt(S.ln(np.cross(b - a, c - a)).max() / 2) / (wide / high) * 1.3)))
        n = min(n, 6)
        for i in range(n):
            for j in range(n - i):
                u, v = (i + 0.33) / n, (j + 0.33) / n
                w = 1 - u - v
                P = (a * w + b * u + c * v - V(*middle)) @ R.T
                N = (t.nrm[t.tris[:, 0]] * w + t.nrm[t.tris[:, 1]] * u + t.nrm[t.tris[:, 2]] * v) @ R.T
                C = t.col[t.tris[:, 0], 0] * (w + u + v)
                X = ((P[:, 0] / wide + 0.5) * high).astype(int)
                Y = ((0.5 - P[:, 1] / wide) * high).astype(int)
                ok = (X >= 0) & (X < high) & (Y >= 0) & (Y < high)
                X, Y, Z = X[ok], Y[ok], -P[ok, 2]
                o = np.argsort(-Z)
                X, Y, Z = X[o], Y[o], Z[o]
                L = (0.25 + 0.75 * np.clip(N[ok][o] @ light, 0, 1)) * C[ok][o]
                F_ = np.array(colour(t) if colour else (0.8, 0.78, 0.75), F) * L[:, None]
                m = Z < deep[Y, X]
                deep[Y[m], X[m]] = Z[m]
                picture[Y[m], X[m]] = F_[m]
    Image.fromarray((np.clip(picture, 0, 1) ** (1 / 1.6) * 255).astype(np.uint8)).save(file)
