"""Umhang, Halstuch und Unterkleid"""

import numpy as np

from held_form import Form, nz
from held_ruestung import PROF, R
from sdf import V, st
from .gewebe import aussen, fransen, stoffnetz
from .knochen import glatt_w, tuch
from .stueck import gussteil, teil
from .verzeichnis import baue


@baue
def umhang():
    q = tuch("umhang")
    riss = (
        (0.17, 0.16, 0.006),
        (0.285, 0.30, 0.0045),
        (0.52, 0.12, 0.008),
        (0.66, 0.22, 0.005),
        (0.815, 0.34, 0.0045),
        (0.93, 0.10, 0.010),
    )

    def weg(u, v, P):
        h = 0.955 + 0.040 * nz(np.stack([u * 17, 0 * u, 0 * u], 1), 1, 5, 0.62, 2)
        for a, t, b in riss:
            h = np.minimum(
                h,
                1
                - t
                * np.clip(1 - np.abs(u - a - 0.010 * np.sin(v * 30)) / (b * (1 + 1.8 * st(1 - t, 1, v))), 0, 1) ** 0.35,
            )
        l = 1.0
        for a, b, r in ((0.36, 0.72, 0.013), (0.60, 0.83, 0.017), (0.74, 0.62, 0.009), (0.22, 0.86, 0.012)):
            l = l * (
                (((u - a) * 1.35) ** 2 + ((v - b) * 1.15) ** 2) ** 0.5
                > r * (1 + 0.5 * nz(np.stack([u * 40, v * 40, 0 * u], 1), 1, 3, s=6))
            )
        return (v < h) & (l > 0)

    P, N, T, u, v = stoffnetz(q, 1.55, False, (1.5, 1.2), None, None, maske=weg)
    P, N, T = aussen(P, N, T, P * V(1, 1, 0))
    b = 0.86 + 0.84 * v
    s = (u - 0.5) * b
    r_ = np.minimum((b / 2 - np.abs(s)), (1 - v) * 1.17)
    t = r_[T].mean(1) < 0.118
    seite = (b / 2 - np.abs(s)) < (1 - v) * 1.17
    w = lambda P: None
    J, W = R.sheet_weights("cape", u, v)
    out = []
    S_ = seite[T[:, 0]]
    mud = np.clip(st(0.74, 1.0, v + 0.17 * nz(P, 8, 5, s=2)), 0, 1)
    for m, k, U in (
        ("h_umhang", ~t, np.stack([s, v * 1.17], 1)),
        ("h_borte", t & S_, np.stack([v * 1.17 / 0.24, np.clip(0.5 - 0.5 * (b / 2 - np.abs(s)) / 0.12, 0, 0.5)], 1)),
        ("h_borte", t & ~S_, np.stack([s / 0.24, np.clip(0.5 - 0.5 * (1 - v) * 1.17 / 0.12, 0, 0.5)], 1)),
    ):
        i, j = np.unique(T[k], return_inverse=True)
        out.append(
            teil(
                m,
                P[i] - N[i] * (2e-5 * len(out)),
                N[i],
                j.reshape(-1, 3).astype(np.uint32),
                (J[i], W[i]),
                U[i],
                0.5 + 0.35 * nz(P[i], 7, 4, s=1),
                mud[i] * 0.9,
            )
        )

    def nah(p):
        from scipy.spatial import cKDTree

        i = cKDTree(P).query(p)[1]
        return J[i], W[i]

    return out + fransen(
        P,
        T,
        u,
        np.where((np.minimum(u, 1 - u) < 0.012) & (v < 0.93), 0, v),
        nah,
        "h_wollfaden",
        3,
        0.024,
        lambda v: v > 0.55,
    )


@baue
def halstuch():
    out = []
    for i, n in enumerate(("halstuch", "halstuch2")):
        q = tuch(n)
        P, N, T, u, v = stoffnetz(q, 1.7, True, (0.80, 0.20), None, None)
        P, N, T = aussen(P, N, T, P * V(0, 1, 0) + V(0, 0, 0.02))
        out.append(
            teil(
                "h_tuch",
                P,
                N,
                T,
                lambda P: R.weights(P, ["chest", "neck"], 0.05),
                np.stack([u * 0.80, v * 0.21 + i * 0.37], 1),
                0.5 + 0.35 * nz(P, 13, 3, s=1),
                0.6 * st(0.15, 0.6, nz(P, 14, 4, s=8)),
            )
        )
    return out


@baue
def gambeson():
    """Gestepptes Unterkleid am Rumpf, sichtbar an Hals und Achseln"""
    S = Form()
    S.rumpf(PROF, 0.009)
    S.kurve([R.A - R.d * 0.02, R.A + R.d * 0.07], [0.070, 0.068], 0.05, glatt=False)
    S.rauh(0.004, 22, 3, 4)
    S.ebene((0, 0.93, 0), (0, -1, 0), 0.01)
    S.ebene(R.A + R.d * 0.06, R.d, 0.004)
    return gussteil(
        S,
        ((-0.27, 0.92, -0.17), (0.27, 1.57, 0.19)),
        0.003,
        24000,
        {0: "h_steppe2"},
        glatt_w(["hips", "spine", "chest", "neck", "clav", "arm"], 0.07),
    )
