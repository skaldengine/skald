"""Ärmel, Hose, Rock und Schurz"""

import numpy as np

from held_form import normalen, nz
from held_ruestung import R
from sdf import V, st
from .gewebe import aussen, fransen, relief, stoffnetz
from .knochen import rock_w, schoss_r, schurz_w, tuch
from .stueck import beide, teil
from .verzeichnis import baue


@baue
def aermel():
    q = tuch("aermel").copy()
    h = (q - R.A) @ R.d
    c0 = R.A + h[..., None] * R.d
    D = q - c0
    r = np.linalg.norm(D, axis=-1)
    z = np.interp(h, [0.235, 0.262, 0.29, 0.33], [0.2, 0.056, 0.043, 0.036])
    q = c0 + D * np.minimum(1, z / r.clip(1e-6))[..., None]
    P, N, T, u, v = stoffnetz(q, 1.25, True, (0.42, 0.60), None, None)
    ax = R.A + (P - R.A) @ R.d[:, None] * R.d
    P, N, T = aussen(P, N, T, ax)
    uv = np.stack([u * 0.42, v * 0.62], 1)
    return beide(
        [
            teil(
                "h_steppe",
                P,
                N,
                T,
                lambda P: R.weights(P, ["clav_r", "arm_r", "fore_r"], 0.075),
                uv,
                0.5 + 0.35 * nz(P, 13, 3, s=1),
                0.55 * st(0.1, 0.6, nz(P, 9, 4, s=8)),
            )
        ]
    )


@baue
def hose():
    q = tuch("hose").copy()
    y = q[..., 1]
    D = q - np.stack([0 * y + R.N[0] + (R.H[0] - R.N[0]) * st(0.5, 0.93, y), y, 0 * y], -1)
    r = np.linalg.norm(D, axis=-1)
    q = (
        q
        - D
        + D
        * np.minimum(1, np.interp(y, [0.44, 0.50, 0.56, 0.62], [0.052, 0.058, 0.070, 0.2]) / r.clip(1e-6))[..., None]
    )
    P, N, T, u, v = stoffnetz(q, 1.0, True, (0.60, 0.55), None, None)
    P, N, T = aussen(P, N, T, np.stack([0 * P[:, 0] + R.H[0], P[:, 1], 0 * P[:, 0]], 1))
    uv = np.stack([u * 0.6, v * 0.58], 1)
    return beide(
        [
            teil(
                "h_leinen",
                P,
                N,
                T,
                lambda P: R.weights(P, ["hips", "leg_r", "shin_r"], 0.08),
                uv,
                0.5 + 0.35 * nz(P, 13, 3, s=1),
                st(0.75, 1.0, v + 0.2 * nz(P, 12, 3)) * 0.8,
            )
        ]
    )


@baue
def rock():
    q = tuch("rock").copy()
    y = q[..., 1]
    a, b = schoss_r(y)
    lose = 1 + 0.10 * st(0.60, 0.46, y) - 0.15 * st(0.60, 0.70, y)
    k = np.sqrt((q[..., 0] / ((a - 0.009) * lose)) ** 2 + ((q[..., 2] - 0.004) / ((b - 0.009) * lose)) ** 2)
    s = np.where(k > 1, 1 / k, 1)
    q[..., 0] *= s
    q[..., 2] = (q[..., 2] - 0.004) * s + 0.004

    def weg(u, v, P):
        h = (
            0.955
            + 0.035 * nz(np.stack([u * 26, 0 * u, 0 * u], 1), 1, 4, 0.6, 3)
            - 0.10 * np.exp(-(((u - 0.155) / 0.0035) ** 2))
            - 0.13 * np.exp(-(((u - 0.62) / 0.003) ** 2))
            - 0.09 * np.exp(-(((u - 0.84) / 0.004) ** 2))
        )
        return v < h

    P, N, T, u, v = stoffnetz(q, 1.15, True, (2.4, 0.56), None, None, maske=weg)
    P, N, T = aussen(P, N, T, P * V(0, 1, 0))
    uv = np.stack([u * 2.4, v * 0.56], 1)
    return [
        teil(
            "h_rock",
            P,
            N,
            T,
            rock_w,
            uv,
            0.5 + 0.35 * nz(P, 11, 3, s=1),
            np.clip(st(0.70, 1.02, v + 0.16 * nz(P, 14, 4, s=2)), 0, 1),
        )
    ] + fransen(P, T, u, v, rock_w, "h_rockfaden", 5, 0.016, lambda v: v > 0.3)


@baue
def schurz():
    from scipy.ndimage import gaussian_filter

    gaussian = lambda z: gaussian_filter(z, (12, 3), mode="nearest")
    q = tuch("schurz").copy()
    x, y = q[..., 0], q[..., 1]
    a, b = schoss_r(y)
    fl = st(0.985, 0.90, y)
    a, b = a - 0.036 * (1 - fl) + 0.004, b - 0.030 * (1 - fl) + 0.004
    q[..., 2] = (
        np.minimum(q[..., 2] + 0.022 * (1 - fl), 0.004 - b * np.sqrt(np.clip(1 - (x / a) ** 2, 0.05, 1)))
        - 0.10 * (0.17 - 0.17 * np.sqrt(np.clip(1 - (x / 0.2) ** 2, 0, 1))) * 0
        + 0.35 * (q[..., 2] - gaussian(q[..., 2]))
    )

    def weg(u, v, P):
        h = (
            0.965
            + 0.03 * nz(np.stack([u * 11, 0 * u, 0 * u], 1), 1, 4, 0.6, 9)
            - 0.07 * np.exp(-(((u - 0.30) / 0.016) ** 2))
        )
        return v < h

    U, W_ = np.meshgrid(np.linspace(0, 1, q.shape[0]), np.linspace(0, 1, q.shape[1]), indexing="ij")
    s_ = U * 1.0 + 0.07 * np.sin(W_ * 3.1 + 0.6)
    fa = 0.5 + 0.5 * np.sin(s_ * 2 * np.pi * 2.6 + 0.7 + 0.5 * np.sin(W_ * 4))
    q[..., 2] -= (0.013 * fa**1.4 + 0.005 * (0.5 + 0.5 * np.sin(s_ * 2 * np.pi * 5.7 + 2 + W_ * 2))) * st(
        0.04, 0.55, W_
    )
    P, N, T, u, v = stoffnetz(q, 2.1, False, (0.2, 0.6), None, None, maske=weg)
    P, N, T = aussen(P, N, T, P * V(1, 1, 0))
    b = (u - 0.5) * (0.152 + 0.068 * v)
    uv = np.stack([b, v * 0.60], 1)
    P0 = P - N * 0.0028
    P = (
        P
        + N
        * (
            0.0009 * relief("h_brokat", uv / 0.16) * (np.minimum(u, 1 - u) * 0.19 > 0.021)
            + 0.0016 * st(0.026, 0.019, np.minimum(u, 1 - u) * 0.19)
        )[:, None]
    )
    N = normalen(P, T)
    N /= np.linalg.norm(N, axis=1)[:, None].clip(1e-9)
    rand = np.minimum(np.minimum(u, 1 - u) * 0.19, 1)
    t = rand[T].mean(1) < 0.021
    w = schurz_w
    out = []
    for m, k, U in (
        ("h_brokat", ~t, uv / 0.16),
        ("h_borte", t, np.stack([v * 0.60 / 0.24, 0.5 - np.clip(np.minimum(u, 1 - u) * 0.19 / 0.0255, 0, 1) * 0.5], 1)),
    ):
        i, j = np.unique(T[k], return_inverse=True)
        out.append(
            teil(
                m,
                P[i] - N[i] * (2e-5 * len(out)),
                N[i],
                j.reshape(-1, 3).astype(np.uint32),
                w,
                U[i],
                (0.5 + 0.35 * nz(P[i], 11, 3, s=1)),
                0.8 * st(0.72, 1.02, v[i] + 0.16 * nz(P[i], 14, 4, s=2)),
            )
        )
    # Eingeschlagene Kante: der Schurz ist ein doppelt gelegtes Stück Stoff, kein Blatt Papier
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1)
    e, c_ = np.unique(e, axis=0, return_counts=True)
    e = e[c_ == 1]
    i, j = np.unique(e, return_inverse=True)
    j = j.reshape(-1, 2)
    l = len(i)
    KP = np.r_[P[i], P0[i]]
    KT = np.r_[np.stack([j[:, 0], j[:, 1], j[:, 1] + l], 1), np.stack([j[:, 0], j[:, 1] + l, j[:, 0] + l], 1)].astype(
        np.uint32
    )
    m_ = P.mean(0)
    KN = normalen(KP, KT)
    KN /= np.linalg.norm(KN, axis=1)[:, None].clip(1e-9)
    out.append(
        teil(
            "h_rock",
            KP - V(0, 1e-5, 0),
            KN,
            KT,
            w,
            np.r_[uv[i], uv[i] + 0.003],
            0.4 + 0 * KP[:, 0],
            0.6 * st(0.72, 1.02, np.r_[v[i], v[i]]),
        )
    )
    return out + fransen(P, T, u, v, schurz_w, "h_goldfaden", 7, 0.022, lambda v: v > 0.3)
