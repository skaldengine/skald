"""Verfilzte Strähnen und ihre Gewichte"""

import numpy as np
from scipy.spatial import cKDTree

from held_form import nz
from sdf import F, V
from ..form import R
from ..werk import schnuere


def straehnen(W, r0, je, seed, w, mat, br=0.00050, wind=5.0, offen=0.35):
    """Verfilzte Strähnen: je Mittellinie (n, k, 3) ein Kern und lose Haare, die sich darum winden und unten
    auffächern"""
    g = np.random.RandomState(seed)
    n, k = W.shape[:2]
    t = np.linspace(0, 1, k)
    T = np.gradient(W, axis=1)
    T /= np.linalg.norm(T, axis=2)[..., None]
    u = np.cross(T, V(0.2, 0.1, 0.97))
    u /= np.linalg.norm(u, axis=2)[..., None]
    v = np.cross(T, u)
    r0 = np.broadcast_to(r0, n)
    pr = (0.55 + 0.75 * np.sin(np.pi * np.minimum(t * 1.25, 1)) ** 0.8) * (1 - t**3 * 0.75)
    r = (
        r0[:, None]
        * pr
        * (
            1
            + 0.35
            * nz(
                np.stack([np.tile(t * 7, n), np.repeat(np.arange(n) * 3.1, k), np.zeros(n * k)], 1), 1, 2, s=seed
            ).reshape(n, k)
        )
    )
    out = [
        schnuere(
            W,
            r * 0.80 * (1 - t**2 * 0.9),
            w(W.reshape(-1, 3).astype(F)),
            up=(0, 0.2, 1),
            seiten=7,
            flach=0.8,
            mat=mat,
            seed=seed,
            uvs=0.05,
            belag=0.25 + 0.7 * t**1.4,
        )
    ]
    m = n * je
    i = np.repeat(np.arange(n), je)
    a = g.uniform(0, 6.283, m)
    q = np.sqrt(g.rand(m))
    L = np.clip(g.normal(0.92, 0.16, m), 0.4, 1.12)
    ph = (
        a[:, None]
        + wind * t[None] * np.where(i % 2, 1, -1)[:, None]
        + 0.5
        * nz(
            np.stack([np.tile(t * 4, m), np.repeat(np.arange(m) * 1.7, k), np.zeros(m * k)], 1), 1, 2, s=seed + 1
        ).reshape(-1, k)
    )
    rr = (
        r[i]
        * (0.72 + 0.42 * q[:, None])
        * (1 + offen * 3 * t[None] ** 4 * q[:, None])
        * (1 + (g.rand(m) < 0.10)[:, None] * t[None] ** 1.2 * g.uniform(0.4, 2.2, (m, 1)))
    )
    f = t[None] * L[:, None] * (k - 1)
    f0 = np.minimum(f.astype(int), k - 2)
    ff = (f - f0)[..., None]
    hol = lambda A: A[i[:, None], f0] * (1 - ff) + A[i[:, None], f0 + 1] * ff
    N = hol(u) * np.cos(ph)[..., None] + hol(v) * np.sin(ph)[..., None]
    weg = hol(W) + N * rr[..., None]
    e = np.unique(np.round(np.linspace(0, k - 1, k * 2 // 3)).astype(int))
    weg = weg[:, e]
    out.append(
        schnuere(
            weg,
            br * g.uniform(0.6, 1.3, (m, 1)) * (1 - t[e] ** 4 * 0.85)[None],
            w(weg.reshape(-1, 3).astype(F)),
            up=N.mean(1),
            seiten=2,
            mat=mat + "2",
            seed=seed,
            belag=np.clip(0.85 * t[e] ** 1.6 + g.uniform(-0.2, 0.25, (m, 1)), 0, 0.9),
        )
    )
    return out


def bahn_w(n, f):
    """Gewichte einer Haarbahn: nächste Lage (u, v) auf der Fläche f"""
    U, Vv = np.meshgrid(np.linspace(0, 1, 13), np.linspace(0, 1, 40), indexing="ij")
    U, Vv = U.ravel(), Vv.ravel()
    b = cKDTree(f(U, Vv))
    return lambda P: (lambda i: R.sheet_weights(n, U[i], Vv[i]))(b.query(P)[1])


def wirr(n, k, t, f, amp, s):
    return np.stack(
        [
            nz(
                np.stack([np.tile(t * f, n), np.repeat(np.arange(n) * 2.3, k), np.full(n * k, a * 5.0)], 1),
                1,
                3,
                s=s + a,
            ).reshape(n, k)
            * amp
            * t**0.7
            for a in range(3)
        ],
        -1,
    )
