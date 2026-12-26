import os, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", ".."))
from skraw import Part, write

TARGET = os.path.normpath(os.path.join(HERE, "..", "..", "..", "tests", "lab"))
P = "simulation_"


class Form:
    def __init__(s, seed=1):
        s.parts = {}
        s.rng = np.random.default_rng(seed)
        s.pose = np.eye(4)

    def spot(s, x=0.0, y=0.0, z=0.0, yaw=0.0, k=1.0):
        alt, a = s.pose, np.radians(yaw)
        m = np.eye(4)
        m[:3, :3] = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]) * k
        m[:3, 3] = x, y, z
        s.pose = alt @ m
        return alt

    def mesh(s, mat, pos, nrm, tris, uv=None, var=None, ao=1.0, mask=0.0):
        pos, nrm = np.asarray(pos, float).reshape(-1, 3), np.asarray(nrm, float).reshape(-1, 3)
        n = len(pos)
        pos = pos @ s.pose[:3, :3].T + s.pose[:3, 3]
        nrm = nrm @ s.pose[:3, :3].T
        c = np.zeros((n, 4))
        c[:, 0] = ao
        c[:, 2] = s.rng.random() if var is None else var
        c[:, 3] = mask
        uv = np.zeros((n, 2)) if uv is None else np.asarray(uv, float).reshape(-1, 2)
        l = s.parts.setdefault(P + mat, [[], [], [], [], [], 0])
        l[0].append(pos), l[1].append(nrm), l[2].append(np.asarray(tris).reshape(-1, 3) + l[5])
        l[3].append(uv), l[4].append(c)
        l[5] += n

    def area(s, mat, corners, uv=None, **kw):
        e = np.asarray(corners, float)
        n = np.cross(e[1] - e[0], e[2] - e[0])
        n /= max(np.linalg.norm(n), 1e-9)
        t = [[0, i, i + 1] for i in range(1, len(e) - 1)]
        s.mesh(mat, e, np.tile(n, (len(e), 1)), t, uv, **kw)

    def casing(s, mat, middle, half, turn=None, without="", **kw):
        m, h = np.asarray(middle, float), np.asarray(half, float)
        R = np.eye(3) if turn is None else turn
        kw.setdefault("var", s.rng.random())
        pos, nrm, tri = [], [], []
        for a in range(3):
            for v, w in ((-1, "xyz"[a]), (1, "XYZ"[a])):
                if w in without:
                    continue
                b, c = (a + 1) % 3, (a + 2) % 3
                o = len(pos)
                for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    e = np.zeros(3)
                    e[a], e[b], e[c] = v * h[a], p * h[b], q * h[c]
                    pos.append(m + R @ e)
                    n = np.zeros(3)
                    n[a] = v
                    nrm.append(R @ n)
                tri += [[o, o + 1, o + 2], [o, o + 2, o + 3]] if v > 0 else [[o, o + 2, o + 1], [o, o + 3, o + 2]]
        s.mesh(mat, pos, nrm, tri, **kw)

    def beam(s, mat, a, b, wide, deep, outside, **kw):
        a, b, n = (np.asarray(v, float) for v in (a, b, outside))
        z = b - a
        l = np.linalg.norm(z)
        z = z / l
        x = np.cross(n, z)
        s.casing(mat, (a + b) / 2, (wide / 2, deep / 2, l / 2), np.stack([x, n, z], 1), without="y", **kw)

    def turner(s, mat, profile, sides=12, middle=(0, 0, 0), lid=True, circular=360, **kw):
        p = np.asarray(profile, float)
        w = np.radians(np.linspace(0, circular, sides + 1))
        kw.setdefault("var", s.rng.random())
        kr = np.stack([np.sin(w), np.zeros_like(w), np.cos(w)], 1)
        for (r0, y0), (r1, y1) in zip(p[:-1], p[1:]):
            n2 = np.array([y1 - y0, r0 - r1])
            n2 = n2 / max(np.linalg.norm(n2), 1e-9)
            pos = np.concatenate([kr * r0 + [0, y0, 0], kr * r1 + [0, y1, 0]]) + middle
            nr = np.tile(kr * n2[0] + [0, n2[1], 0], (2, 1))
            k = sides + 1
            t = [q for i in range(sides) for q in ([i, i + 1, i + k + 1], [i, i + k + 1, i + k])]
            about = w * max(r0, r1)
            uv = np.concatenate([np.stack([about, np.full(k, y0)], 1), np.stack([about, np.full(k, y1)], 1)])
            s.mesh(mat, pos, nr, t, uv, **kw)
        if lid and p[-1][0] > 0.01:
            s.area(mat, [kr[i] * p[-1][0] + [0, p[-1][1], 0] + middle for i in range(sides)], **kw)

    def emit(s, name):
        parts = [
            Part(m, np.concatenate(l[0]), np.concatenate(l[1]), np.concatenate(l[2]), np.concatenate(l[3]),
                 np.concatenate(l[4]))
            for m, l in s.parts.items()
        ]
        write(os.path.join(TARGET, "models", P + name + ".skraw"), parts)


def noised(x, z, seed=0):
    ix, iz = np.floor(x).astype(np.int64), np.floor(z).astype(np.int64)
    fx, fz = x - ix, z - iz
    fx, fz = fx * fx * fx * (fx * (fx * 6 - 15) + 10), fz * fz * fz * (fz * (fz * 6 - 15) + 10)

    def h(a, b):
        v = (a * 73856093 ^ b * 83492791 ^ (seed * 2654435761 & 0xFFFFFFF)) & 0xFFFFFFFF
        v = (v ^ v >> 13) * 1274126177 & 0xFFFFFFFF
        return ((v ^ v >> 16) & 0xFFFF) / 32767.5 - 1

    a = h(ix, iz) * (1 - fx) + h(ix + 1, iz) * fx
    b = h(ix, iz + 1) * (1 - fx) + h(ix + 1, iz + 1) * fx
    return a * (1 - fz) + b * fz


def fbm(x, z, n=4, seed=0):
    return sum(noised(x * 2.03**k + 7.7 * k, z * 2.03**k - 3.1 * k, seed + k) * 0.5**k for k in range(n))
