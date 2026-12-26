import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path.insert(0, os.path.join(ROOT, "art"))
import skraw  # noqa: E402

TARGET = os.path.join(ROOT, "tests", "lab")
F = np.float32


def emit(name, parts):
    skraw.write(os.path.join(TARGET, "models", f"glass_{name}.skraw"), parts)


def arc(points, n=8):
    p = [np.array(q[:2], float) for q in points]
    hart = [len(q) > 2 and q[2] for q in points]
    out = [p[0]]
    for i in range(len(p) - 1):
        a = p[i - 1] if i > 0 and not hart[i] else p[i]
        d = p[i + 2] if i + 2 < len(p) and not hart[i + 1] else p[i + 1]
        b, c = p[i], p[i + 1]
        t = np.linspace(0, 1, n + 1)[1:, None]
        m0, m1 = (c - a) * 0.5, (d - b) * 0.5
        out += list(
            (2 * t**3 - 3 * t**2 + 1) * b + (t**3 - 2 * t**2 + t) * m0 + (-2 * t**3 + 3 * t**2) * c + (t**3 - t**2) * m1
        )
    return np.array(out)


def frugal(prof, errors=0.00005):
    prof = np.asarray(prof, float)
    if len(prof) < 3:
        return prof
    a, b = prof[0], prof[-1]
    d = b - a
    q = prof - a
    l = np.linalg.norm(d)
    w = np.abs(q[:, 0] * d[1] - q[:, 1] * d[0]) / l if l > 1e-9 else np.linalg.norm(q, axis=1)
    k = int(w.argmax())
    if w[k] < errors:
        return np.stack([a, b])
    return np.r_[frugal(prof[: k + 1], errors)[:-1], frugal(prof[k:], errors)]


def rotate(mat, prof, n=72, edge=40.0):
    prof = np.asarray(prof, float).copy()
    prof[:, 0] = np.maximum(prof[:, 0], 0)
    ok = np.r_[True, np.linalg.norm(np.diff(prof, axis=0), axis=1) > 1e-6]
    prof = prof[ok]
    d = np.diff(prof, axis=0)
    d = d / np.linalg.norm(d, axis=1)[:, None]
    nn = np.stack([d[:, 1], -d[:, 0]], 1)
    rows = []
    for i in range(len(prof)):
        if i == 0:
            rows.append((prof[i], nn[0], nn[0]))
        elif i == len(prof) - 1:
            rows.append((prof[i], nn[-1], nn[-1]))
        elif np.degrees(np.arccos(np.clip(nn[i - 1] @ nn[i], -1, 1))) > edge:
            rows.append((prof[i], nn[i - 1], nn[i]))
        else:
            m = nn[i - 1] + nn[i]
            m /= np.linalg.norm(m)
            rows.append((prof[i], m, m))
    a = np.linspace(0, 2 * np.pi, n + 1)
    ca, sa = np.cos(a), np.sin(a)
    P, N, U, T = [], [], [], []
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(prof, axis=0), axis=1))]
    for i in range(len(prof) - 1):
        k = sum(len(x) for x in P)
        for (q, _, no), (_, nu, _), v in (
            ((rows[i]), rows[i], L[i]),
            (rows[i + 1], rows[i + 1], L[i + 1]),
        ):
            m = no if v == L[i] else nu
            P.append(np.stack([q[0] * ca, np.full(n + 1, q[1]), q[0] * sa], 1))
            N.append(np.stack([m[0] * ca, np.full(n + 1, m[1]), m[0] * sa], 1))
            U.append(np.stack([a / (2 * np.pi), np.full(n + 1, v)], 1))
        j = np.arange(n)
        o, u = k + j, k + n + 1 + j
        if prof[i][0] > 1e-7:
            T.append(np.stack([o, u, o + 1], 1))
        if prof[i + 1][0] > 1e-7:
            T.append(np.stack([o + 1, u, u + 1], 1))
    return skraw.Part(mat, np.concatenate(P), np.concatenate(N), np.concatenate(T), uv=np.concatenate(U))


def edges(mat, pos, tris, angle=30.0, uv=None):
    pos, tris = np.asarray(pos, float), np.asarray(tris, int)
    v = pos[tris]
    fn = np.cross(v[:, 1] - v[:, 0], v[:, 2] - v[:, 0])
    fl = np.linalg.norm(fn, axis=1)
    fn = fn / fl[:, None].clip(1e-12)
    key = np.unique(np.round(pos, 6), axis=0, return_inverse=True)[1].ravel()
    corner = key[tris].ravel()
    ord_ = np.argsort(corner, kind="stable")
    limit = np.r_[0, np.flatnonzero(np.diff(corner[ord_])) + 1, len(ord_)]
    N = np.zeros((len(corner), 3))
    c = np.cos(np.radians(angle))
    for a, b in zip(limit[:-1], limit[1:]):
        i = ord_[a:b]
        f = i // 3
        n = fn[f]
        w = (n @ n.T >= c) * fl[f][None]
        N[i] = w @ n
    N /= np.linalg.norm(N, axis=1)[:, None].clip(1e-12)
    P = v.reshape(-1, 3)
    U = None if uv is None else np.asarray(uv)[tris].reshape(-1, 2)
    q = np.round(np.concatenate([P, N] + ([U] if U is not None else []), 1), 5)
    _, first, inv = np.unique(q, axis=0, return_index=True, return_inverse=True)
    return skraw.Part(mat, P[first], N[first], inv.ravel().reshape(-1, 3), uv=None if U is None else U[first])


def hull(mat, pts, angle=3.0):
    from scipy.spatial import ConvexHull

    pts = np.asarray(pts, float)
    h = ConvexHull(pts, qhull_options="QJ Pp")
    t = h.simplices.copy()
    v = pts[t]
    n = np.cross(v[:, 1] - v[:, 0], v[:, 2] - v[:, 0])
    about = (n * h.equations[:, :3]).sum(1) < 0
    t[about] = t[about][:, ::-1]
    return edges(mat, pts, t, angle)


def cuboid(mat, middle, half, bevel=0.0):
    h, e = np.asarray(half, float), bevel
    s = np.array([[x, y, z] for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], float)
    p = s * h if e <= 0 else np.concatenate([s * (h - e * (np.arange(3) != k)) for k in range(3)])
    t = hull(mat, p + middle)
    if mat == "glass_wood":
        l = int(h.argmax())
        q = [k for k in range(3) if k != l]
        u = np.where(np.abs(t.nrm[:, q[0]]) > np.abs(t.nrm[:, q[1]]), t.pos[:, q[1]], t.pos[:, q[0]])
        way = np.sin(np.arange(1, 3) * (h @ [127.1, 311.7, 74.7] + np.sum(middle) * 91.3)) * 43.7
        t.uv = np.stack([u, t.pos[:, l]], 1).astype(np.float32) + way.astype(np.float32)
    return t


def moved(part, shift=(0, 0, 0), turn=None, mass=1.0):
    R = np.eye(3) if turn is None else np.asarray(turn, float)
    return skraw.Part(
        part.mat, part.pos @ R.T * mass + np.asarray(shift), part.nrm @ R.T, part.tris, part.uv, part.col
    )


def rotation(x=0.0, y=0.0, z=0.0):
    a, b, c = np.radians([x, y, z])
    X = np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]])
    Y = np.array([[np.cos(b), 0, np.sin(b)], [0, 1, 0], [-np.sin(b), 0, np.cos(b)]])
    Z = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
    return Y @ X @ Z
