"""Netze aus Zahlen: Drehkörper, Platten, geschliffene Steine. Alles geschlossen und mit Ecken nach außen, sonst weiß
ein Strahl nicht, ob er im Glas steckt."""

import os
import sys

import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path.insert(0, os.path.join(WURZEL, "art"))
import skraw  # noqa: E402

ZIEL = os.path.join(WURZEL, "games", "labor")
F = np.float32


def schreiben(name, teile):
    skraw.write(os.path.join(ZIEL, "models", f"glas_{name}.skraw"), teile)


def bogen(punkte, n=8):
    """Glatte Kurve durch Punkte (r, y). Ein dritter Wert 1 macht dort eine harte Ecke"""
    p = [np.array(q[:2], float) for q in punkte]
    hart = [len(q) > 2 and q[2] for q in punkte]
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


def sparsam(prof, fehler=0.00005):
    """Punkte weglassen, die von der Kurve weniger als `fehler` Meter abweichen (Douglas-Peucker)"""
    prof = np.asarray(prof, float)
    if len(prof) < 3:
        return prof
    a, b = prof[0], prof[-1]
    d = b - a
    q = prof - a
    l = np.linalg.norm(d)
    w = np.abs(q[:, 0] * d[1] - q[:, 1] * d[0]) / l if l > 1e-9 else np.linalg.norm(q, axis=1)
    k = int(w.argmax())
    if w[k] < fehler:
        return np.stack([a, b])
    return np.r_[sparsam(prof[: k + 1], fehler)[:-1], sparsam(prof[k:], fehler)]


def drehen(mat, prof, n=72, kante=40.0):
    """Kurve (r, y) um y drehen. Von unten außen nach oben, innen wieder hinab: So zeigen die Normalen nach außen"""
    prof = np.asarray(prof, float).copy()
    prof[:, 0] = np.maximum(prof[:, 0], 0)
    ok = np.r_[True, np.linalg.norm(np.diff(prof, axis=0), axis=1) > 1e-6]
    prof = prof[ok]
    d = np.diff(prof, axis=0)
    d = d / np.linalg.norm(d, axis=1)[:, None]
    nn = np.stack([d[:, 1], -d[:, 0]], 1)
    # Je Punkt eine oder zwei Reihen, je nachdem ob dort eine Kante ist
    reihen = []
    for i in range(len(prof)):
        if i == 0:
            reihen.append((prof[i], nn[0], nn[0]))
        elif i == len(prof) - 1:
            reihen.append((prof[i], nn[-1], nn[-1]))
        elif np.degrees(np.arccos(np.clip(nn[i - 1] @ nn[i], -1, 1))) > kante:
            reihen.append((prof[i], nn[i - 1], nn[i]))
        else:
            m = nn[i - 1] + nn[i]
            m /= np.linalg.norm(m)
            reihen.append((prof[i], m, m))
    a = np.linspace(0, 2 * np.pi, n + 1)
    ca, sa = np.cos(a), np.sin(a)
    P, N, U, T = [], [], [], []
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(prof, axis=0), axis=1))]
    for i in range(len(prof) - 1):
        k = sum(len(x) for x in P)
        for (q, _, no), (_, nu, _), v in (
            ((reihen[i]), reihen[i], L[i]),
            (reihen[i + 1], reihen[i + 1], L[i + 1]),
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


def kanten(mat, pos, tris, winkel=30.0, uv=None):
    """Netz mit harten Kanten: Ecken werden geteilt, wo die Flächen stärker knicken als `winkel`"""
    pos, tris = np.asarray(pos, float), np.asarray(tris, int)
    v = pos[tris]
    fn = np.cross(v[:, 1] - v[:, 0], v[:, 2] - v[:, 0])
    fl = np.linalg.norm(fn, axis=1)
    fn = fn / fl[:, None].clip(1e-12)
    key = np.unique(np.round(pos, 6), axis=0, return_inverse=True)[1].ravel()
    ecke = key[tris].ravel()
    ord_ = np.argsort(ecke, kind="stable")
    grenz = np.r_[0, np.flatnonzero(np.diff(ecke[ord_])) + 1, len(ord_)]
    N = np.zeros((len(ecke), 3))
    c = np.cos(np.radians(winkel))
    for a, b in zip(grenz[:-1], grenz[1:]):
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


def huelle(mat, pts, winkel=3.0):
    """Konvexer Körper aus Punkten, jede Fläche eben: geschliffene Steine, Kristalle"""
    from scipy.spatial import ConvexHull

    pts = np.asarray(pts, float)
    h = ConvexHull(pts, qhull_options="QJ Pp")
    t = h.simplices.copy()
    v = pts[t]
    n = np.cross(v[:, 1] - v[:, 0], v[:, 2] - v[:, 0])
    um = (n * h.equations[:, :3]).sum(1) < 0
    t[um] = t[um][:, ::-1]
    return kanten(mat, pts, t, winkel)


def quader(mat, mitte, halb, fase=0.0):
    """Quader, mit `fase` abgeschrägten Kanten"""
    h, e = np.asarray(halb, float), fase
    s = np.array([[x, y, z] for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], float)
    p = s * h if e <= 0 else np.concatenate([s * (h - e * (np.arange(3) != k)) for k in range(3)])
    t = huelle(mat, p + mitte)
    if mat == "glas_holz":
        # Die Maserung läuft längs, jedes Brett hat seine eigene
        l = int(h.argmax())
        q = [k for k in range(3) if k != l]
        u = np.where(np.abs(t.nrm[:, q[0]]) > np.abs(t.nrm[:, q[1]]), t.pos[:, q[1]], t.pos[:, q[0]])
        weg = np.sin(np.arange(1, 3) * (h @ [127.1, 311.7, 74.7] + np.sum(mitte) * 91.3)) * 43.7
        t.uv = np.stack([u, t.pos[:, l]], 1).astype(np.float32) + weg.astype(np.float32)
    return t


def bewegt(teil, verschub=(0, 0, 0), dreh=None, mass=1.0):
    """Kopie an anderer Stelle"""
    R = np.eye(3) if dreh is None else np.asarray(dreh, float)
    return skraw.Part(
        teil.mat, teil.pos @ R.T * mass + np.asarray(verschub), teil.nrm @ R.T, teil.tris, teil.uv, teil.col
    )


def drehung(x=0.0, y=0.0, z=0.0):
    a, b, c = np.radians([x, y, z])
    X = np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]])
    Y = np.array([[np.cos(b), 0, np.sin(b)], [0, 1, 0], [-np.sin(b), 0, np.cos(b)]])
    Z = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
    return Y @ X @ Z
