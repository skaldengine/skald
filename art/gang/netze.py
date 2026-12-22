"""Netze des Gangs: Fels in Stücken, Boden, Pfützen und die beiden Höhenkarten.
-> games/klamm/models/gang_{vorn,naht,innen,…}NNN.skraw, games/klamm/{klamm,hoehle}.hgt"""

import struct

import numpy as np

import hoehle_form as form
from hoehle.ausgabe import GROB, M, SPIEL, farbe, stuecke
from sdf import F, ev, mesh as netz, noise, st
from skraw import Part, write
from .form import PFUETZEN, bodenhoehe, kammer, spiegel_y, _blob
from .linie import GETEILT, VERSATZ, bei, lage

TEILE = ("vorn", "naht", "innen")  # nur Klamm, beide Szenen, nur Höhle
HALLE = 33.0  # ab hier gehört der Fels zu hoehle_fels


def teil(s):
    return np.where(s < GETEILT[0], 0, np.where(s < GETEILT[1], 1, 2))


def schreibe(name, netze):
    """netze: (stoff, P, N, T, C[, UV]). Teilt nach Szene und in kleine Stücke"""
    import glob
    import os

    for t in TEILE:
        for f in glob.glob(M + f"gang_{t}_{name}[0-9]*.skraw"):
            os.remove(f)
    nr = [0, 0, 0]
    n = 0
    for mat, P, N, T, C in netze:
        w = teil(lage(P[T].mean(1)[:, 0], P[T].mean(1)[:, 2])[0])
        for k in range(3):
            if not (w == k).any():
                continue
            for t in stuecke(T[w == k], P[T[w == k]].mean(1)):
                v, i = np.unique(t, return_inverse=True)
                write(
                    M + f"gang_{TEILE[k]}_{name}{nr[k]:02d}.skraw",
                    [Part(mat, P[v], N[v], i.reshape(-1, 3), None, C[v])],
                )
                nr[k] += 1
                n += len(t)
    print("Gang", name, nr, "Stücke", n, "Dreiecke", flush=True)


def fels():
    """Wände und Decke. Drei Stoffe: vorn mit Moos bewachsen, zur Tiefe hin kahl"""
    h = 0.10 * GROB
    f = form.hohl
    P, N, T = netz(f, (-24, -3.4, HALLE - 0.6), (17, 14.5, 128.5), h, B=12, grow=2.4)
    N, T = -N, T[:, ::-1].copy()
    m = P[T].mean(1)
    s, u, _ = lage(m[:, 0], m[:, 2])
    # Die Rückseite des Bodens sieht niemand: dort liegt das feine Gelände
    unten = m[:, 1] < bei(s)[:, 2] - 0.35
    T = T[(m[:, 2] > HALLE - 0.15) & (m[:, 2] < 126.6) & ~unten]
    v, T = np.unique(T, return_inverse=True)
    T = T.reshape(-1, 3)
    P, N = P[v], N[v]
    ao = np.ones(len(P), F)
    for R in (0.18, 0.45, 1.1):
        ao *= 0.5 + 0.5 * np.clip(-ev(f, P + N * R) / R, 0, 1) ** 0.8
    # Maske: heller Kalksinter in den Kaskaden und in Fahnen, wo Wasser über die Wand läuft
    sint = np.concatenate([kammer(P[k : k + 400000])[1] for k in range(0, len(P), 400000)])
    s, u, _ = lage(P[:, 0], P[:, 2])
    v = P[:, 1] - bei(s)[:, 2]
    fahne = st(0.10, 0.34, noise(P, (0.9, 0.06, 0.9), 3, 0.5, 7) + 0.25 * noise(P, 0.2, 3, 0.5, 8)) * st(0.6, 2.2, v)
    decke = 0.55 * st(-0.45, -0.9, N[:, 1])
    C = farbe(
        ao.clip(0.16, 1), 0.5 + 0.5 * noise(P, 0.9, 2), np.clip(np.maximum(sint, np.maximum(0.8 * fahne, decke)), 0, 1)
    )
    m = P[T].mean(1)
    wo = lage(m[:, 0], m[:, 2])[0] + 3.5 * noise(m.astype(F), 0.5, 3, 0.5, 40)
    stoff = np.where(wo < 7, 0, np.where(wo < 19, 1, 2))
    schreibe(
        "fels", [(n, P, N, T[stoff == k], C) for k, n in enumerate(("gang_fels_moos", "gang_fels_feucht", "gang_fels"))]
    )


def gitter(schritt, weit):
    """Punkte des Rasters, die zum Gang gehören, und ihre Dreiecke"""
    x, z = np.arange(-25, 17, schritt), np.arange(26.6, 127.4, schritt)
    X, Z = np.meshgrid(x, z, indexing="ij")
    s, u, i = lage(X, Z)
    da = np.abs(u) < bei(s)[..., 3] * 1.12 + weit
    n = np.arange(X.size).reshape(X.shape)
    voll = da[:-1, :-1] & da[1:, :-1] & da[1:, 1:] & da[:-1, 1:]
    a, b, c, d = n[:-1, :-1][voll], n[1:, :-1][voll], n[1:, 1:][voll], n[:-1, 1:][voll]
    T = np.concatenate([np.stack([a, c, b], 1), np.stack([a, d, c], 1)])
    v, T = np.unique(T, return_inverse=True)
    return X.ravel()[v], Z.ravel()[v], T.reshape(-1, 3)


def grund():
    """Boden: Lehm und Kies, dazu die Wasserspiegel der Pfützen"""
    X, Z, T = gitter(0.075 * GROB, 0.75)
    Y, tief, q = bodenhoehe(X, Z)
    e = 0.05
    nx = -(bodenhoehe(X + e, Z)[0] - bodenhoehe(X - e, Z)[0]) / (2 * e)
    nz = -(bodenhoehe(X, Z + e)[0] - bodenhoehe(X, Z - e)[0]) / (2 * e)
    N = np.stack([nx, np.ones_like(nx), nz], 1)
    N /= np.linalg.norm(N, axis=1, keepdims=True)
    s, u, _ = lage(X, Z)
    a = bei(s)
    P = np.stack([X, Y, Z], 1)
    p = P.astype(F)
    d = np.abs(u) / a[:, 3]
    kies = np.clip(
        st(0.0, 0.40, noise(p * [1, 0, 1], 0.55, 4, 0.5, 3)) + 0.9 * st(0.62, 1.0, d) + 0.8 * np.exp(-((q / 0.3) ** 2)),
        0,
        1,
    )
    kies *= 1 - 0.8 * tief
    hoch = Y - a[:, 2]
    hell = np.clip(0.92 + hoch * 1.6, 0.45, 1) * np.clip(1.25 - 0.5 * d**3, 0.42, 1)
    C = np.stack([hell, kies, st(16, 3, s + 4 * noise(p, 0.6, 3)) * st(0.45, 1, d), 0 * s], 1)
    o = np.arange(len(X))[T].reshape(-1, 3)
    fn = np.cross(P[o[0, 1]] - P[o[0, 0]], P[o[0, 2]] - P[o[0, 0]])
    T = T if fn[1] > 0 else T[:, ::-1]
    schreibe("grund", [("gang_grund", P, N, T, C)])
    # Wasser: je Pfütze eine ebene Fläche, der Boden schneidet das Ufer aus
    X, Z, T = gitter(0.12, 0.2)
    Y, tief, _ = bodenhoehe(X, Z)
    s, u, _ = lage(X, Z)
    V = []
    for k in range(len(PFUETZEN)):
        y = spiegel_y(k)
        r = _blob(s, u, k)
        nass = (Y < y + 0.012) & (r < 1.9) & (np.abs(s - PFUETZEN[k][0]) < PFUETZEN[k][2] * 2 + 1)
        t = T[nass[T].any(1)]
        if not len(t):
            print("Pfütze", k, "trocken")
            continue
        v, t = np.unique(t, return_inverse=True)
        t = t.reshape(-1, 3)
        Q = np.stack([X[v], np.full(len(v), y), Z[v]], 1)
        fn = np.cross(Q[t[0, 1]] - Q[t[0, 0]], Q[t[0, 2]] - Q[t[0, 0]])
        t = t if fn[1] > 0 else t[:, ::-1]
        V.append(("gang_wasser", Q, np.tile([0, 1.0, 0], (len(v), 1)), t, np.tile([1.0, 0, 0.5, 0], (len(v), 1))))
    schreibe("wasser", V)


def _karte(datei, neu=None):
    roh = open(SPIEL + datei, "rb").read()
    _, n, o, d = struct.unpack("<4sIff", roh[:16])
    a = o + d * np.arange(n)
    return a, np.frombuffer(roh[16:], "<f4").reshape(n, n).copy(), o, d


def hoehen():
    """Der Boden des Gangs in den Höhenkarten beider Szenen, um VERSATZ verschoben gleich"""
    # Höhle: Karte bis z = 128, damit das gemeinsame Stück hineinpasst
    a = np.arange(-128, 128.01, 0.25)
    X, Z = np.meshgrid(a, a, indexing="ij")
    from hoehle.laufhoehe import gehhoehe

    Y = gehhoehe(X, Z).astype("<f4")
    open(SPIEL + "hoehle.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -128.0, 0.25) + Y.tobytes())
    r = np.hypot(X, Z)
    print("Höhen Höhle", Y.shape, "Arena", Y[r < 20].min(), Y[r < 20].max(), flush=True)
    b, K, o, d = _karte("klamm.hgt")
    XK, ZK = np.meshgrid(b, b, indexing="ij")
    XK, ZK = XK + VERSATZ[0], ZK + VERSATZ[2]
    s, u, _ = lage(XK, ZK)
    weg = (np.abs(u) < bei(s)[..., 3] * 1.15 + 1.6) & (s > 0.4) & (s < GETEILT[1] + 6)
    K[weg] = (bodenhoehe(XK[weg], ZK[weg])[0] - VERSATZ[1]).astype("<f4")
    open(SPIEL + "klamm.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(b), o, d) + K.astype("<f4").tobytes())
    print("Höhen Klamm", int(weg.sum()), "Felder", flush=True)
