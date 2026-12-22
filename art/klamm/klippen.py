"""Klippenscans in Stücke für die Wände zerlegt"""

import numpy as np

from skraw import Part, write
from terrain import fbm, ss
from .verlauf import SPIEL
from .wiesenstuecke import lade

MODULE = [
    ("coastal_cliff_04", 6),
    ("coastal_cliff_02", 3),
    ("namaqualand_cliff_02", 1),
    ("mountainside", 1),
    ("namaqualand_cliff_01", 1),
    ("rock_face_01", 1),
]


def module():
    """Die langen Klippenscans in Stücke zerlegen, aus denen klamm_szene.py die Wände schichtet. Die Ränder verschwinden
    im Nachbarn"""
    n = 0
    for name, k in MODULE:
        P, N, U, C, T, M, mats = lade(name)
        m = P[T].mean(1)
        x, y, z = m.T
        g = np.linspace(P[:, 0].min(), P[:, 0].max(), k + 1)
        gr = np.ptp(np.percentile(y, (2, 98)))
        u = 8.7 / gr
        from scipy.sparse import coo_matrix
        from scipy.sparse.csgraph import connected_components

        for a, b in zip(g[:-1], g[1:]):
            # Der Umriss bricht unregelmäßig: große Ausbrüche, darin kleine Zacken
            bruch = lambda s, o: (
                gr
                * (
                    0.075
                    + 0.19 * fbm(s * 0.55 * u + o, s * 0 + n * 3.1 + z * 0.25 * u, 3)
                    + 0.05 * fbm(s * 2.6 * u + o, z * 1.4 * u, 3)
                )
            )
            rand = 0.07 * gr if k > 1 else 0
            t = T[
                (x - a + rand > bruch(y, 1))
                & (b - x + rand > bruch(y, 9))
                & (y - np.percentile(y, 1) > bruch(x, 17) * 0.8)
            ]
            _, w = np.unique(np.round(P * 500).astype("i8"), axis=0, return_inverse=True)
            w = w.ravel()
            q = w[t]
            nn = w.max() + 1
            _, h = connected_components(
                coo_matrix((np.ones(2 * len(q)), (np.r_[q[:, 0], q[:, 1]], np.r_[q[:, 1], q[:, 2]])), (nn, nn)), False
            )
            gross = np.bincount(h[q[:, 0]]).argmax()
            t = t[h[q[:, 0]] == gross]
            v, i = np.unique(t, return_inverse=True)
            i = i.reshape(-1, 3)
            p = P[v] - np.array([(a + b) / 2, P[v][:, 1].min(), 0], "f4")
            write(SPIEL + f"models/wand{n}.skraw", [Part(mats[0], p, N[v], i, U[v], C[v]), flanke(p, i, n)])
            print(f"wand{n}", name, len(i), np.ptp(p, 0).round(1), flush=True)
            n += 1


def flanke(P, T, saat):
    """Die Scans sind offene Schalen. Vom Rand aus wächst eine unregelmäßige Felsflanke nach hinten, damit von der Seite
    keine Kante zu sehen ist"""
    _, w = np.unique(np.round(P * 500).astype("i8"), axis=0, return_inverse=True)
    w = w.ravel()
    erst = np.zeros(w.max() + 1, int)
    erst[w] = np.arange(len(P))
    t = w[T]
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 2] != t[:, 0])]
    E = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]])
    q = np.sort(E, 1)
    _, i, z = np.unique(q, axis=0, return_index=True, return_counts=True)
    E = E[i[z == 1]]
    # nur lange Ränder, keine kleinen Löcher
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    m = len(erst)
    _, g = connected_components(coo_matrix((np.ones(len(E)), (E[:, 0], E[:, 1])), (m, m)), False)
    lang = np.bincount(g[E[:, 0]], np.linalg.norm(P[erst[E[:, 0]]] - P[erst[E[:, 1]]], axis=1), len(g))
    E = E[lang[g[E[:, 0]]] > np.ptp(P[:, 0]) * 0.8]
    v, e = np.unique(E, return_inverse=True)
    e = e.reshape(-1, 2)
    R = P[erst[v]].astype(float)
    mitte = np.array([(P[:, 0].min() + P[:, 0].max()) / 2, np.ptp(P[:, 1]) * 0.5])
    gr = np.ptp(P[:, 1])
    X = [R]
    hin = mitte - R[:, :2]
    hin /= np.maximum(np.linalg.norm(hin, axis=1, keepdims=True), 1e-3)
    tiefen = np.r_[0.012, 0.03, 0.055, 0.085, 0.12, 0.16, np.linspace(0.21, 0.75, 9)] * gr
    for d in tiefen:
        a = R + 0
        wild = lambda f, o: fbm(
            R[:, 0] * f + R[:, 1] * f * 0.7 + saat * 7, (R[:, 1] + R[:, 2]) * f * 0.6 + d * f + o, 5
        )
        ein = min(d, gr * 0.35) * (0.28 + 0.9 * wild(0.45 / gr * 8.7, 3)) - gr * 0.05 * ss(0, 0.06 * gr, d) * (
            1 + 1.6 * wild(1.6 / gr * 8.7, 9)
        )
        a[:, 2] = np.maximum(R[:, 2], P[:, 2].min() * 0.2) * 0 + R[:, 2] + d * (1 + 0.35 * wild(0.8, 5))
        a[:, :2] += hin * ein[:, None]
        X.append(a)
    # Nur der Saum ist so fein wie der Scan, dahinter trägt jede sechste Randecke die Flanke
    n = len(v)
    nach = np.full(n, -1)
    nach[e[:, 0]] = e[:, 1]
    vor = np.full(n, -1)
    vor[nach[nach >= 0]] = np.flatnonzero(nach >= 0)
    fuehrt = np.full(n, -1)
    for anfang in np.r_[np.flatnonzero(vor < 0), np.arange(n)]:
        i, j = anfang, 0
        while i >= 0 and fuehrt[i] < 0:
            k0 = i if j % 6 == 0 else k0
            fuehrt[i] = k0
            i = nach[i]
            j += 1
    lage = lambda k: (np.arange(n) if k < 2 else fuehrt) + k * n
    T2 = np.concatenate(
        [
            np.concatenate(
                [
                    np.stack([lage(k)[e[:, 1]], lage(k)[e[:, 0]], lage(k + 1)[e[:, 0]]], 1),
                    np.stack([lage(k)[e[:, 1]], lage(k + 1)[e[:, 0]], lage(k + 1)[e[:, 1]]], 1),
                ]
            )
            for k in range(len(tiefen))
        ]
    )
    T2 = T2[(T2[:, 0] != T2[:, 1]) & (T2[:, 1] != T2[:, 2]) & (T2[:, 2] != T2[:, 0])]
    X = np.vstack(X)
    fn = np.cross(X[T2[:, 1]] - X[T2[:, 0]], X[T2[:, 2]] - X[T2[:, 0]])
    N = np.zeros_like(X)
    for a in range(3):
        np.add.at(N, T2[:, a], fn)
    N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
    k = np.repeat(np.r_[0, tiefen] / gr, n)
    C = np.stack([np.clip(1 - 0.8 * k, 0.5, 1), 0 * k, np.full(len(k), 0.5), 0 * k], 1)
    return Part("flanke", X.astype("f4"), N.astype("f4"), T2, None, C)
