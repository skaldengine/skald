import os

import numpy as np

from hero_form import normals, nz
from places import ROOT
from sdf import F, V, ln
from .cord import cords


def clothnet(q, fine, shut, uv_m, mat, w, thickness=0.0, hem=None, A=None, mask=None):
    from scipy.ndimage import map_coordinates

    n, m = q.shape[:2]
    nu, nv = int(n * fine), int(m * fine)
    u = np.linspace(0, n if shut else n - 1, nu + 1 if shut else nu)
    v = np.linspace(0, m - 1, nv)
    U, Vv = np.meshgrid(u, v, indexing="ij")
    Q = np.pad(q, ((6, 6), (0, 0), (0, 0)), "wrap") if shut else q
    P = np.stack(
        [map_coordinates(Q[..., k], [U + (6 if shut else 0), Vv], order=3, mode="nearest") for k in range(3)], -1
    )
    nu = P.shape[0]
    P = P.reshape(-1, 3).astype(F)
    i = np.arange((nu - 1) * nv).reshape(nu - 1, nv)[:, :-1].ravel()
    T = np.r_[np.stack([i, i + nv, i + nv + 1], 1), np.stack([i, i + nv + 1, i + 1], 1)]
    uu = (U / (n if shut else n - 1)).ravel().astype(F)
    vv = (Vv / (m - 1)).ravel().astype(F)
    N = normals(P, T)
    if shut:
        a, b = np.arange(nv), np.arange(nv) + (nu - 1) * nv
        N[a] = N[b] = (N[a] + N[b]) / 2
    if mask is not None:
        k = mask(uu, vv, P)
        T = T[k[T].min(1) > 0]
    P = (
        P
        + N
        * (
            0.0007 * nz(np.stack([uu * uv_m[0], vv * uv_m[1], 0 * uu], 1), 55, 3, s=2)
            + 0.0010 * nz(np.stack([uu * uv_m[0], vv * uv_m[1], 0 * uu], 1), 17, 2, s=5)
        )[:, None]
    )
    i, j = np.unique(T, return_inverse=True)
    T = j.reshape(-1, 3).astype(np.uint32)
    P, uu, vv = P[i], uu[i], vv[i]
    N = normals(P, T)
    N = N / np.linalg.norm(N, axis=1)[:, None].clip(1e-9)
    return P, N, T, uu, vv


def outside(P, N, T, middle):
    return (P, N, T) if (N * (P - middle)).sum() > 0 else (P, -N, T[:, ::-1])


def relief(batch, uv):
    from PIL import Image, ImageFilter
    from scipy.ndimage import map_coordinates

    h = (
        np.asarray(
            Image.open(os.path.join(ROOT, "cache", "art", "textures", batch + "_height.png"))
            .convert("L")
            .filter(ImageFilter.GaussianBlur(6)),
            F,
        )
        / 255
    )
    H, B = h.shape
    return np.clip(
        (map_coordinates(h, [(uv[:, 1] % 1) * H, (uv[:, 0] % 1) * B], order=1, mode="wrap") - 0.26) / 0.22, 0, 1
    )


def fringes(P, T, u, v, w, mat, seed, L, wo, dense=700):
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1)
    k, i, c_ = np.unique(e[:, 0].astype(np.int64) * len(P) + e[:, 1], return_index=True, return_counts=True)
    e = e[i[c_ == 1]]
    e = e[wo(v[e].min(1))]
    g = np.random.RandomState(seed)
    l = ln(P[e[:, 0]] - P[e[:, 1]])
    n = int(l.sum() * dense)
    i = g.choice(len(e), n, p=(l / l.sum()).astype(np.float64) / (l / l.sum()).astype(np.float64).sum())
    a = g.rand(n)[:, None]
    p = P[e[i, 0]] * (1 - a) + P[e[i, 1]] * a
    t = np.linspace(0, 1, 4)
    d = g.normal(0, 0.32, (n, 3)) + V(0, -1, 0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    b = g.normal(0, 0.45, (n, 3))
    ll = L * g.uniform(0.15, 1, n) ** 1.6
    way = (
        p[:, None]
        - d[:, None] * 0.002
        + (d[:, None] * t[None, :, None] + b[:, None] * (t[None, :, None] ** 2)) * ll[:, None, None]
    )
    J, W = w(p.astype(F))
    return [cords(way, np.linspace(0.00042, 0.00016, 4), (J, W), sides=3, mat=mat, seed=seed)]
