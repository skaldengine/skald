"""Boden der Arena aus gebrochenen Steinplatten"""

import numpy as np

from hoehle_form import rn
from hoehle_ring import R0 as RING0, R1 as RING1, SR, relief
from sdf import st
from skraw import Part
from .ausgabe import GROB, schreibe_stuecke

RINGE = [
    (0, 3.15, 1, 0.0),
    (3.15, 5.4, 9, 0.25),
    (5.4, 7.5, 13, 0.05),
    (7.5, 9.3, 17, 0.3),
    (9.3, 12.2, 19, 0.1),
    (12.2, 15.3, 24, 0.4),
    (15.3, 17.7, 27, 0.2),
    (17.7, 19.5, 33, 0.6),
    (19.5, 20.95, 40, 0.35),
]
null = lambda R: 0 * R
puh = lambda x, z: 0.55 * rn(x, z, 0.16, 3, 2) + 0.45 * rn(x, z, 0.7, 3, 3)


def platte(a0, a1, r0, r1, j0, j1, dy, kx, kz, var):
    """a = Winkel, j = Zickzack der Bruchkante links und rechts"""
    fein = (r1 > 9.4 and r0 < 15.2) or r0 < 1
    s = (0.060 if fein else 0.13) * GROB
    rm = (r0 + r1) / 2
    nu = max(int(np.ceil((a1 - a0) * rm / s)), 6)
    nv = max(int(np.ceil((r1 - r0) / s)), 5)
    fug = 0.011

    def achse(n, w):
        e = np.array([0, 0.010, 0.028, 0.06]) / w
        i = np.linspace(0.10 / w, 1 - 0.10 / w, n)
        return np.r_[e, i, 1 - e[::-1]], np.r_[-0.034, -0.012, -0.003, 0, np.zeros(n), 0, -0.003, -0.012, -0.034]

    u, fu = achse(nu, (a1 - a0) * rm)
    v, fv = achse(nv, r1 - r0)
    Uu, Vv = np.meshgrid(u, v, indexing="ij")
    R = r0 + fug + (r1 - r0 - 2 * fug) * Vv
    l = a0 + j0(R) + fug / R
    q = a1 + j1(R) - fug / R
    A = l + (q - l) * Uu
    R = R + 0.012 * np.sin(A * rm * 2.3 + var * 20)
    X, Z_ = R * np.cos(A), R * np.sin(A)
    fase = np.minimum(fu[:, None], fv[None]) * (1 + 1.6 * np.clip(rn(X, Z_, 2.2, 3, 8), -0.4, 1))
    re = relief(X, Z_) if fein else 0 * X
    ab = np.clip(0.62 + 0.55 * rn(X, Z_, 0.45, 4, 12), 0.18, 1)
    Y = (
        fase
        + dy
        + kx * (X - rm * np.cos((a0 + a1) / 2))
        + kz * (Z_ - rm * np.sin((a0 + a1) / 2))
        + 0.052 * re * ab
        - 0.022 * (fein and r0 > 1)
        + 0.006 * rn(X, Z_, 1.1, 4, 4)
        + 0.003 * rn(X, Z_, 6, 3, 5)
        - 0.014 * st(0.05, 0.4, puh(X, Z_))
    )
    Y = np.clip(Y, -0.05, 0.038)
    n, m = X.shape
    P = np.stack([X, Y, Z_], -1)
    du = np.gradient(P, axis=0)
    dv = np.gradient(P, axis=1)
    N = np.cross(dv, du)
    N *= np.sign(N[..., 1:2] + 1e-9)
    N /= np.linalg.norm(N, axis=-1, keepdims=True).clip(1e-9)
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel()
    T = np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])
    fn = np.cross(
        P.reshape(-1, 3)[T[:, 1]] - P.reshape(-1, 3)[T[:, 0]], P.reshape(-1, 3)[T[:, 2]] - P.reshape(-1, 3)[T[:, 0]]
    )
    T = T if fn[:, 1].sum() > 0 else T[:, ::-1]
    # Pfützen stehen in Senken, das Relief ragt heraus; Ruß und Schmutz im Grund des Reliefs
    nass = np.clip(np.maximum(st(0.0, 0.28, puh(X, Z_) - 0.10 * re), 0), 0, 1)
    ao = np.clip(0.62 + 0.38 * st(-0.03, -0.002, fase), 0.3, 1) * np.clip(
        0.34 + 0.75 * np.clip(re * (0.4 + 0.6 * ab) * 1.9, 0, 1) if fein else 1, 0, 1
    )
    C = np.stack([ao, 0 * X, np.full(X.shape, var), nass], -1).reshape(-1, 4)
    P = P.reshape(-1, 3)
    N = N.reshape(-1, 3)
    UV = (
        np.stack(
            [X / (2 * SR) + 0.5, Z_ / (2 * SR) + 0.5]
            if r0 < 1
            else [(A + np.pi / 2) / (2 * np.pi), (R - RING0) / (RING1 - RING0)],
            -1,
        )
        .reshape(-1, 2)
        .astype("f4")
    )
    if fein:
        C[:, 0] = np.clip(0.62 + 0.38 * st(-0.03, -0.002, fase), 0.3, 1).ravel()
        C[:, 3] = 0  # Bronze, Nässe und Schmutz stehen in den Bildern von hoehle_ring.py
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    k = len(ring)
    o = len(P)
    U_ = P[ring] * [1, 0, 1] + [0, -0.16, 0]
    j = np.arange(k)
    jj = (j + 1) % k
    S = np.concatenate([np.stack([ring[j], ring[jj], o + jj], 1), np.stack([ring[j], o + jj, o + j], 1)])
    mi = P.mean(0)
    nn = (P[ring] - mi) * [1, 0, 1]
    nn /= np.linalg.norm(nn, axis=1, keepdims=True)
    fn = np.cross(P[S[0, 1]] - P[S[0, 0]], U_[S[0, 2] - o] - P[S[0, 0]])
    S = S if fn @ nn[0] > 0 else S[:, ::-1]
    # Seiten bekommen eigene Punkte, damit die Kante hart bleibt
    P2 = np.vstack([P, U_, P[ring]])
    S = np.where(S < o, 0, S)
    S = np.concatenate([np.stack([o + k + j, o + k + jj, o + jj], 1), np.stack([o + k + j, o + jj, o + j], 1)])
    fn = np.cross(P2[S[0, 1]] - P2[S[0, 0]], P2[S[0, 2]] - P2[S[0, 0]])
    S = S if fn @ nn[0] > 0 else S[:, ::-1]
    return Part(
        ("hoehle_siegel" if r0 < 1 else "hoehle_ring") if fein else "hoehle_platte",
        P2,
        np.vstack([N, nn, nn]),
        np.concatenate([T, S]),
        np.vstack([UV, UV[ring], UV[ring]]) if fein else None,
        np.vstack([C, np.tile([0.25, 0, var, 0], (k, 1)), np.tile([0.45, 0, var, 0], (k, 1))]),
    )


def platten():
    """Große Steinplatten in Ringen, jede ein eigener Block mit Fase, viele gesprungen, gekippt, ausgetreten"""
    r_ = np.random.default_rng(11)
    teile = []
    for r0, r1, n, o in RINGE:
        if n == 1:
            teile.append(platte(0, 2 * np.pi - 1e-4, 0.02, r1, null, null, 0, 0, 0, 0.5))
            continue
        g = o + np.arange(n + 1) * 2 * np.pi / n
        g[1:-1] += r_.uniform(-0.13, 0.13, n - 1) * 2 * np.pi / n
        for i in range(n):
            a0, a1 = g[i], g[i + 1]
            var = r_.random()
            stueck = [(a0, a1, null, null)]
            if r_.random() < 0.38:  # Sprung quer durch die Platte
                ph = r_.uniform(0, 6, 3)
                m = a0 + (a1 - a0) * r_.uniform(0.3, 0.7)
                rm = (r0 + r1) / 2
                zz = lambda R, ph=ph, rm=rm, sl=r_.uniform(-0.5, 0.5): (
                    (
                        sl * (R - rm)
                        + 0.10 * np.sin(R * 5 + ph[0])
                        + 0.05 * np.sin(R * 13 + ph[1])
                        + 0.022 * np.sin(R * 37 + ph[2])
                    )
                    / rm
                )
                stueck = [(a0, m, null, zz), (m, a1, zz, null)]
            for b0, b1, j0, j1 in stueck:
                if r1 > 17.8 and r_.random() < 0.05:
                    continue
                teile.append(
                    platte(
                        b0,
                        b1,
                        r0,
                        r1,
                        j0,
                        j1,
                        r_.normal(0, 0.006),
                        *r_.normal(0, 0.0035, 2),
                        np.clip(var + r_.normal(0, 0.08), 0, 1),
                    )
                )
    print("Platten", len(teile), sum(len(t.pos) for t in teile), flush=True)
    for name, mat in (
        ("hoehle_arena", "hoehle_platte"),
        ("hoehle_ring", "hoehle_ring"),
        ("hoehle_siegel", "hoehle_siegel"),
    ):
        T_ = [t for t in teile if t.mat == mat]
        o = np.cumsum([0] + [len(t.pos) for t in T_])
        schreibe_stuecke(
            name,
            mat,
            [
                (
                    np.vstack([t.pos for t in T_]),
                    np.vstack([t.nrm for t in T_]),
                    np.vstack([t.tris + a for t, a in zip(T_, o)]),
                    np.vstack([t.col for t in T_]),
                    None if T_[0].uv is None else np.vstack([t.uv for t in T_]),
                )
            ],
        )
