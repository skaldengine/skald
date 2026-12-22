"""Wände und Boden der Höhle"""

import numpy as np
from scipy.ndimage import gaussian_filter

from hoehle_form import hohl, rn, weg_w, weg_x, weg_y
from sdf import F, ev, mesh as netz, noise, st
from skraw import Part, write
from .ausgabe import GROB, M, farbe, schreibe_stuecke
from .laufhoehe import grundhoehe


def huelle():
    """Fels in Stücken; dahinter liegt ein grober Mantel, der die Sonne von außen abhält"""

    def netze():
        for h, lo, hi in (
            (0.30 * GROB, (-60, -3.4, -68), (60, 70, 33.2)),
            (0.17 * GROB, (-22, -3.4, 32.2), (22, 18, 108)),
        ):
            P, N, T = netz(hohl, lo, hi, h, B=10, grow=2.6)
            N = -N
            T = T[:, ::-1].copy()
            m = P[T].mean(1)
            r = np.hypot(m[:, 0], m[:, 2])
            weg = (
                ((r < 20.6) & (m[:, 1] < 0.3)) | (m[:, 1] > 69) | (m[:, 2] > 107.3) | (m[:, 2] > 33)
                if lo[2] < 0
                else (m[:, 2] > 107.3) | (m[:, 2] < 32.9)
            )
            T = T[~weg]
            v, T = np.unique(T, return_inverse=True)
            T = T.reshape(-1, 3)
            P, N = P[v], N[v]
            ao = np.ones(len(P), F)
            for R in (0.35, 0.9, 2.2):
                ao *= 0.5 + 0.5 * np.clip(-ev(hohl, P + N * R) / R, 0, 1) ** 0.8
            # Maske: heller Kalksinter, wo Wasser läuft: in den Fahnen und an der Decke
            w = np.clip(
                st(0.02, 0.30, noise(P, (0.5, 0.05, 0.5), 3, 0.5, 7) + 0.25 * noise(P, 0.09, 3, 0.5, 8))
                * st(1.5, 6, P[:, 1])
                + 0.35 * st(-0.2, -0.8, N[:, 1]) * st(8, 20, P[:, 1]),
                0,
                1,
            )
            print("Hülle", len(P), len(T), flush=True)
            yield P, N, T, farbe(ao.clip(0.18, 1), 0.5 + 0.5 * noise(P, 0.7, 2), w)

    schreibe_stuecke("hoehle_fels", "hoehle_fels", netze())
    P, N, T = netz(lambda p: hohl(p) - 2.6, (-62, -6, -70), (62, 72, 109), 1.1, B=10, grow=3)
    m = P[T].mean(1)
    T = T[(m[:, 1] < 70) & (m[:, 1] > -4)]
    write(M + "hoehle_mantel.skraw", [Part("hoehle_fels", P, -N, T[:, ::-1], None, farbe(np.full(len(P), 0.3)))])


def grund():
    """Stollenboden aus feinem Gelände: Kies, Lehm, nasse Mulden"""
    s = 0.07 * GROB
    zs = np.arange(26.6, 104, s)
    u = np.arange(-1.25, 1.2501, s / 3.2)
    Z, U = np.meshgrid(zs, u, indexing="ij")
    X = weg_x(Z) + U * (weg_w(Z) + 0.9)
    Y = grundhoehe(X, Z)
    e = 0.05
    nx, nz = (
        -(grundhoehe(X + e, Z) - grundhoehe(X - e, Z)) / (2 * e),
        -(grundhoehe(X, Z + e) - grundhoehe(X, Z - e)) / (2 * e),
    )
    n, m = X.shape
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel()
    T = np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])
    kies = np.clip(st(-0.1, 0.35, rn(X, Z, 0.5, 4, 3)) + st(0.55, 1, np.abs(U)), 0, 1)
    hell = np.clip(1 + (Y - gaussian_filter(Y, 9 / GROB)) * 2.5, 0.45, 1) * np.clip(
        1.25 - 0.45 * np.abs(U) ** 3, 0.5, 1
    )
    nass = st(0.02, -0.06, Y - weg_y(Z))
    C = np.stack([hell, kies, nass, 0 * X], -1).reshape(-1, 4)
    schreibe_stuecke(
        "hoehle_grund",
        "hoehle_grund",
        [(np.stack([X, Y, Z], -1).reshape(-1, 3), np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3), T, C)],
    )
