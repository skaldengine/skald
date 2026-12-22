"""Gewichte, Schläuche, Dornen und Tuchflächen"""

import numpy as np
from scipy.interpolate import CubicSpline

import sdf as S
from skraw import Part
from .rumpf import d_arm, d_bein, d_leib
from .skelett import BAL, BON, ELL, F, FER, GL, HAND, HUE, IDX, KNI, NS, PI, SCH, V, einheit, ss


# ---------------------------------------------------------------- Gewichte
def vier(G):
    j = np.argpartition(-G, 4, axis=1)[:, :4]
    w = np.take_along_axis(G, j, 1)
    return j.astype(np.uint8), w / w.sum(1, keepdims=True).clip(1e-6)


def wirbel(G, z, was=1.0):
    n = np.arange(len(G))
    q = np.clip(z / GL, 0, NS - 1.001)
    i = np.floor(q).astype(int)
    f = ss(0, 1, q - i)
    G[n, i] += (1 - f) * was
    G[n, i + 1] += f * was


def fest(n, name):
    j = np.zeros((n, 4), np.uint8)
    j[:, 0] = IDX[name]
    w = np.zeros((n, 4), F)
    w[:, 0] = 1
    return j, w


def spur(p):
    G = np.zeros((len(p), len(BON)), F)
    wirbel(G, np.full(len(p), p[:, 2].min()))
    return vier(G)


def gewichte(p):
    G = np.zeros((len(p), len(BON)), F)
    wirbel(G, p[:, 2])
    rumpf = d_leib(p)
    for s, x in (("l", -1), ("r", 1)):
        q = p * V(x, 1, 1)
        seite = ss(-0.02, 0.10, q[:, 0])
        for name, pts, dist, w, sp in (
            ("fl", [SCH, ELL, HAND, HAND + (HAND - ELL) * 0.2], d_arm, 0.10, 0.55),
            ("bein", [HUE, KNI, FER, BAL], d_bein, 0.06, 0.55),
        ):
            seg = [S.seg(q, a, b) for a, b in zip(pts[:-1], pts[1:])]
            D = np.stack([a[0] for a in seg], 1)
            g = np.exp(-(D - D.min(1, keepdims=True)) / w)
            g /= g.sum(1, keepdims=True)
            L = np.linalg.norm(pts[1] - pts[0])
            d = dist(q) - rumpf
            m = np.where(
                g[:, 0] < 0.5, seite * ss(0.3, -0.1, d), seite * ss(0.16, -0.16, d) * ss(-0.05, sp / L * 1.2, seg[0][1])
            )
            G *= (1 - m)[:, None]
            for j in range(3):
                G[:, IDX[f"{name}_{s}_{j}"]] += m * g[:, j]
            if name == "bein":
                u = ss(0.0, 0.16, ((q - BAL) * V(0, -0.35, -1)).sum(1)) * ss(-2.2, -2.45, q[:, 1])
                v = ss(0.02, 0.16, q[:, 2] - BAL[2] - 0.03) * ss(-2.35, -2.5, q[:, 1])
                b_ = IDX[f"bein_{s}_2"]
                for a, b in ((u, 0), (v, 1)):
                    mm = G[:, b_] * a
                    G[:, b_] -= mm
                    G[:, IDX[f"zeh_{s}_{b}"]] += mm
    return vier(G)


# ---------------------------------------------------------------- Einzelteile
def normalen(p, t):
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    return einheit(np.stack([np.bincount(t.ravel(), np.repeat(f[:, k], 3), len(p)) for k in range(3)], 1))


def gitter(nu, nv, zu=False):
    i = np.arange(nu * nv).reshape(nu, nv)
    j = np.roll(i, -1, 1) if zu else i[:, 1:]
    i = i if zu else i[:, :-1]
    return np.concatenate(
        [np.stack([i[:-1], i[1:], j[1:]], -1).reshape(-1, 3), np.stack([i[:-1], j[1:], j[:-1]], -1).reshape(-1, 3)]
    )


def rohr(pts, rad, nu=16, rille=0.0, breit=1.0):
    """Schlauch durch Punkte mit Radien. Gibt pos, nrm, tris, Lage 0..1, uv"""
    pts = np.asarray(pts, float)
    n = len(pts)
    t = einheit(np.gradient(pts, axis=0))
    a = np.zeros_like(t)
    a[0] = einheit(np.cross(t[0], [0, 1, 0.01]))
    for i in range(1, n):
        a[i] = einheit(a[i - 1] - t[i] * (a[i - 1] @ t[i]))
    b = np.cross(t, a)
    u = np.arange(nu) * 2 * PI / nu
    r = np.asarray(rad)[:, None] * (1 + rille * np.cos(u * 5)[None])
    q = (
        pts[:, None]
        + (a[:, None] * np.cos(u)[None, :, None] * breit + b[:, None] * np.sin(u)[None, :, None]) * r[..., None]
    ).reshape(-1, 3)
    T = gitter(n, nu, True)
    N = normalen(q, T)
    if (N * (q - np.repeat(pts, nu, 0))).sum() < 0:
        T = T[:, ::-1]
        N = -N
    return (
        q,
        N,
        T,
        np.repeat(np.linspace(0, 1, n), nu),
        np.stack([np.tile(u / (2 * PI), n), np.repeat(np.linspace(0, 1, n), nu)], 1),
    )


def bogen(a, b, c, n):
    t = np.linspace(0, 1, n)[:, None]
    a, b, c = (np.asarray(x, float) for x in (a, b, c))
    return a * (1 - t) ** 2 + 2 * b * t * (1 - t) + c * t**2


def kurve(P, n):
    P = np.asarray(P, float)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    t = np.linspace(0, s[-1], n)
    return CubicSpline(s, P)(t), t / s[-1], s / s[-1]


def dorn(teile, mat, pts, r0, name=None, nu=14, ringe=0.0, seed=0, breit=1.0, dunkel=True):
    """Horn, Stachel, Zahn, Kralle. Ohne Knochen hängt er an der Wirbelsäule"""
    n = len(pts)
    t = np.linspace(0, 1, n)
    rad = (
        r0 * (1 - t) ** 0.72 * (1 + ringe * np.maximum(np.sin(t * 46), 0) * (1 - t)) * (1 + 0.05 * np.sin(t * 9 + seed))
    )
    rad[-1] = 0.002
    q, N, T, tt, uv = rohr(pts, rad, nu, 0.05, breit)
    j, w = fest(len(q), name) if name else spur(q)
    teile.append(
        Part(
            mat,
            q,
            N,
            T,
            uv=uv,
            col=np.stack(
                [
                    0.45 + 0.55 * ss(0, 0.18, tt),
                    0 * tt,
                    np.full(len(tt), (seed * 0.377) % 1),
                    ss(0.15, 0.9, tt) if dunkel else 0 * tt,
                ],
                1,
            ),
            joints=j,
            weights=w,
        )
    )


# ---------------------------------------------------------------- Flughaut
def tuch(teile, P, G, x, nu, nv):
    q = P.reshape(-1, 3)
    p = q * V(x, 1, 1)
    T = gitter(nu, nv)
    N = normalen(p, T)
    if N[:, 1].mean() < 0:
        T = T[:, ::-1]
        N = -N
    j, w = vier(G)
    teile.append(
        Part(
            "l_flughaut",
            p,
            N,
            T,
            uv=np.stack([(q[:, 0] - 0.3) / 13.4, (q[:, 2] - 2.9) / 8.4], 1),
            col=np.tile(V(1, 0, 0.5, 0), (len(p), 1)),
            joints=j,
            weights=w,
        )
    )
