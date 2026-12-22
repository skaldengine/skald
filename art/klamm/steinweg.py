"""Alte Steinplatten auf dem Uferweg"""

import numpy as np
from scipy.ndimage import gaussian_filter

from skraw import Part, write
from terrain import fbm, ss
from .gelaende import boden_y
from .verlauf import MUND, SPIEL, UFER_N, UFER_P, UFER_S, pfad_x, ufer


def pfad():
    """Alte Steinplatten: unregelmäßige Vielecke, gekippt, abgetreten, manche fehlen"""
    r = np.random.default_rng(4)
    from scipy.spatial import Voronoi

    P = []
    s = np.arange(-22, 74, 0.62)
    for k, z in enumerate(s):
        for u in np.arange(-1.55, 1.6, 0.74):
            P.append((u + (k % 2) * 0.33 + r.uniform(-0.2, 0.2), z + r.uniform(-0.2, 0.2)))
    # Uferweg: Länge am Weg statt z, weit weg abgelegt
    for k, l in enumerate(np.arange(2.6, 29.5, 0.62)):
        for u in np.arange(-1.55, 1.6, 0.74):
            P.append((u + (k % 2) * 0.33 + r.uniform(-0.2, 0.2), 1000 + l + r.uniform(-0.2, 0.2)))
    P = np.array(P)
    V = Voronoi(P)
    teile = []
    for i, (u, z) in enumerate(P):
        reg = V.regions[V.point_region[i]]
        if -1 in reg or len(reg) < 4:
            continue
        am_ufer = z > 900
        rand = abs(u) / (1.25 if am_ufer else 1.6)
        weg = (
            (0.10 if not am_ufer else 0.22)
            + 0.55 * rand**3
            + 0.35 * ss(0.1, 0.4, fbm(np.array(u * 0.4), np.array(z * 0.25 + 3), 3))
        )
        if r.random() < weg:
            continue
        q = V.vertices[reg]
        if np.abs(q - P[i]).max() > 1.3:
            continue
        c = q.mean(0)
        w = np.arctan2(q[:, 1] - c[1], q[:, 0] - c[0])
        q = q[np.argsort(w)]
        # Umriss fein abtasten, Ecken rund, Kanten ausgebrochen
        L = np.vstack(
            [
                q[j] + (q[(j + 1) % len(q)] - q[j]) * np.linspace(0, 1, 10, endpoint=False)[:, None]
                for j in range(len(q))
            ]
        )
        L = np.stack([gaussian_filter(L[:, a], 1.6, mode="wrap") for a in (0, 1)], 1) - c
        m = len(L)
        L *= (0.93 + 0.05 * fbm(L[:, 0] * 5 + i, L[:, 1] * 5, 3))[:, None]
        H = 0.16
        ringe = [(1.0, -H), (1.0, -0.035), (0.975, -0.010), (0.93, 0.0), (0.72, 0.002), (0.48, 0.003), (0.24, 0.002)]
        X = []
        for f, h in ringe:
            X.append(np.column_stack([L[:, 0] * f, np.full(m, h), L[:, 1] * f]))
        X.append([[0, 0.002, 0]])
        X = np.vstack(X)
        ob = X[:, 1] > -0.03
        X[ob, 1] += 0.010 * fbm(X[ob, 0] * 4 + i * 3.1, X[ob, 2] * 4, 4) - 0.012 * ss(
            0.35, 0, np.hypot(X[ob, 0], X[ob, 2])
        )
        T = []
        for a in range(len(ringe) - 1):
            o, p = a * m, (a + 1) * m
            j = np.arange(m)
            j2 = (j + 1) % m
            T += [np.stack([o + j, p + j, p + j2], 1), np.stack([o + j, p + j2, o + j2], 1)]
        o = (len(ringe) - 1) * m
        j = np.arange(m)
        T.append(np.stack([o + j, np.full(m, len(X) - 1), o + (j + 1) % m], 1))
        T = np.concatenate(T)
        kx, kz = r.normal(0, 0.035, 2)
        R = np.array([[1, -kx, 0], [kx, 1, -kz], [0, kz, 1]])
        X = X @ R.T
        wx, wz = c[0] + float(pfad_x(np.array(c[1]))), c[1]
        if am_ufer:
            j = min(np.searchsorted(UFER_S, c[1] - 1000), len(UFER_S) - 1)
            tx, tz = UFER_N[j]
            nx, nz = -tz, tx
            X = np.column_stack([X[:, 0] * nx + X[:, 2] * tx, X[:, 1], X[:, 0] * nz + X[:, 2] * tz])
            wx, wz = UFER_P[j, 0] + nx * c[0], UFER_P[j, 1] + nz * c[0]
        X = X + [
            wx,
            (float(boden_y([wx], [wz])[0]) if wz > MUND + 0.3 else float(ufer(wx, wz)[1]) - 0.05)
            + 0.045
            + r.normal(0, 0.014),
            wz,
        ]
        fn = np.cross(X[T[:, 1]] - X[T[:, 0]], X[T[:, 2]] - X[T[:, 0]])
        N = np.zeros_like(X)
        for a in range(3):
            np.add.at(N, T[:, a], fn)
        if N[-1, 1] < 0:
            T = T[:, ::-1]
            N = -N
        C = np.column_stack([np.where(ob, 1, 0.55), np.zeros(len(X)), np.full(len(X), r.random()), np.zeros(len(X))])
        teile.append(Part("platte", X, N, T, None, C))
    write(SPIEL + "models/pfad.skraw", teile)
    print("Platten", len(teile), flush=True)
