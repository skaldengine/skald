"""Fell aus einzelnen Haaren: lose, spitz zulaufende Bänder, die in Strähnen liegen und dem Strich folgen.
Jedes Haar ist ein loser Teil von drei Dreiecken; die Engine verschmilzt sie in der Ferne von selbst zu breiteren.
UV: u läuft von der Wurzel zur Spitze, v wählt die Haarart in der Farbtafel. Farbe: R Licht zwischen den Haaren,
B eigene Tönung, A wie weit es im Wind geht."""

import numpy as np
import sdf as S
from grund import F, Part, V


def einheit(v):
    return v / S.ln(v)[:, None].clip(1e-9)


def streuen(teil, dichte, zahl, rng):
    """`zahl` Punkte auf dem Netz, `dichte` je Ecke (relativ). Gibt Dreieck und Lage darin"""
    a, b, c = (teil.pos[teil.tris[:, k]] for k in range(3))
    fl = S.ln(np.cross(b - a, c - a)) * dichte[teil.tris].mean(1)
    s = np.cumsum(fl.astype(np.float64))
    # Gleichmäßig verteilt statt gewürfelt: weniger Lücken und Haufen
    t = np.searchsorted(s, (np.arange(zahl) + rng.random(zahl)) / zahl * s[-1]).clip(0, len(fl) - 1)
    u, v = rng.random((2, zahl)).astype(F)
    m = u + v > 1
    u[m], v[m] = 1 - u[m], 1 - v[m]
    return t, np.stack([1 - u - v, u, v], 1)


def haare(
    teil,
    strich,
    laenge,
    dichte,
    zahl,
    art,
    stoff,
    dicke=0.0011,
    hebung=0.42,
    straehne=0.018,
    seed=1,
    schwung=0.25,
    buendel=0.55,
    wind=1.0,
    frei=0.0008,
):
    """`strich`, `laenge`, `dichte`, `art` (v der Farbtafel) gelten je Ecke von `teil`. `hebung`: 0 liegt an, 1 steht"""
    rng = np.random.default_rng(seed)
    t, w = streuen(teil, dichte, zahl, rng)
    e = teil.tris[t]
    misch = lambda x: (x[e] * w[:, :, None]).sum(1) if x.ndim == 2 else (x[e] * w).sum(1)
    P, N, D = misch(teil.pos), einheit(misch(teil.nrm)), misch(strich)
    L = misch(laenge) * rng.uniform(0.72, 1.12, zahl).astype(F)
    hoch = misch(np.broadcast_to(np.asarray(hebung, F), len(teil.pos)))
    D = einheit(D - N * (D * N).sum(1, keepdims=True))
    Q = np.cross(N, D)
    # Strähnen: Nachbarn neigen sich zu einem gemeinsamen Ende
    from scipy.spatial import cKDTree

    kern = P[rng.choice(zahl, max(zahl // 26, 1), replace=False)]
    _, zu = cKDTree(kern).query(P, workers=4)
    zufall = rng.normal(size=(len(kern), 3)).astype(F)[zu]
    ziel = kern[zu] - P
    ziel -= N * (ziel * N).sum(1, keepdims=True)
    # Kurzes Haar reicht nicht so weit zur Seite
    ziel *= np.minimum(1, 0.34 * L / S.ln(ziel).clip(1e-6))[:, None]
    eigen = rng.normal(size=(zahl, 3)).astype(F)
    dreh = (0.30 * zufall[:, 0] + 0.16 * eigen[:, 0]) * schwung * 2
    D = einheit(D + Q * dreh[:, None])
    auf = (hoch * (1 + 0.25 * zufall[:, 1] + 0.30 * eigen[:, 1])).clip(0.06, 1.4)
    # Vier Stützen entlang des Haars: steigt auf und legt sich dann in den Strich
    K = np.array([0.0, 0.36, 0.70, 1.0], F)
    X = []
    for k in K:
        steil = auf * k * (1 - 0.42 * k)
        X.append(
            P
            + D * (L * k * np.sqrt((1 - (0.75 * auf) ** 2).clip(0.15)))[:, None]
            + N * (L * steil)[:, None]
            + ziel * (buendel * k**1.4)
            + Q * (L * schwung * 0.22 * zufall[:, 2] * k * k)[:, None]
            - V(0, 1, 0) * (L * 0.10 * k * k)[:, None]
            # Über der Haut bleiben: ihre gröberen Stufen heben sich um bis zu einen Millimeter
            + N * (frei * min(1.0, k * 3))
        )
    X[0] = P - N * 0.0012
    R = einheit(X[3] - X[0])
    kante = einheit(np.cross(R, N + 0.75 * eigen))
    b = dicke * (0.75 + 0.5 * rng.random(zahl).astype(F)) * (L / L.mean()).clip(0.45, 1.3) ** 0.5
    pos = np.stack(
        [
            X[0] - kante * b[:, None] * 0.5,
            X[0] + kante * b[:, None] * 0.5,
            X[1] - kante * b[:, None] * 0.55,
            X[2] + kante * b[:, None] * 0.36,
            X[3],
        ],
        1,
    )
    # Normale: vor allem die der Haut, damit das Fell als Fläche leuchtet, zur Spitze hin etwas vom Haar
    quer = einheit(N - R * (N * R).sum(1, keepdims=True))
    nrm = np.stack([N, N, einheit(N + 0.3 * quer), einheit(N + 0.5 * quer), einheit(N + 0.7 * quer)], 1)
    u = np.array([0.0, 0.0, 0.36, 0.70, 1.0], F)
    v = (misch(art) + 0.030 * eigen[:, 2] + 0.022 * zufall[:, 1]).clip(0.004, 0.996)
    uv = np.stack(np.broadcast_arrays(u[None], v[:, None]), -1)
    licht = np.array([0.38, 0.38, 0.66, 0.90, 1.0], F)
    col = np.zeros((zahl, 5, 4), F)
    col[..., 0] = licht * (0.90 + 0.10 * zufall[:, 1:2].clip(-1, 1))
    col[..., 2] = (0.5 + 0.20 * eigen[:, 1:2] + 0.16 * zufall[:, :1]).clip(0, 1)
    col[..., 3] = (u**1.6) * (L[:, None] / 0.10).clip(0, 1) * wind
    # Knochen von der nächsten Ecke: das ganze Haar hängt an einem Fleck Haut
    nah = e[np.arange(zahl), w.argmax(1)]
    i = np.arange(zahl)[:, None, None] * 5
    tris = (np.array([[0, 1, 2], [2, 1, 3], [2, 3, 4]])[None] + i).reshape(-1, 3)
    f5 = lambda x: np.repeat(x[nah], 5, 0)
    return Part(
        stoff,
        pos.reshape(-1, 3),
        nrm.reshape(-1, 3),
        tris,
        uv.reshape(-1, 2),
        col.reshape(-1, 4),
        f5(teil.joints),
        f5(teil.weights),
    )
