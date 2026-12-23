"""Schauplatz der Klangszene: Wiese, Felswand, Gang, Höhle mit Wasserfall, Schänke mit Tür.
python art/labor/klang/welt.py   schreibt games/labor/models/klang_*.skraw"""

import os, sys

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path.insert(0, os.path.join(WURZEL, "art"))
import numpy as np
from rauschen import noise
from sdf import F, box, ell, mesh, poly, smax, smin, st
from skraw import Part, write
from bau import fackel, rolle, schaenke

ZIEL = os.path.join(WURZEL, "games/labor/models")
GANG = [(0, 1.25, 1), (0.2, 1.25, -5), (2.6, 1.2, -11), (4.4, 1.15, -17), (2.6, 1.2, -23), (-0.4, 1.4, -29)]
MITTE, HALB = (-1.5, 3.2, -42), (12.5, 9.0, 13.5)
TEICH = (-3.5, -48.6, 6.6, 5.6)


def boden(x, z):
    """Höhe außen: Wiese, dann steil hinauf"""
    p = np.stack([x, 0 * x, z], 1)
    wiese = 0.5 * noise(p, 0.05, 3, seed=3) + 0.12 * noise(p, 0.4, 2, seed=4)
    # Um Weg und Schänke fast eben
    weg = np.exp(-((x / 3.2) ** 2)) + np.exp(-(((x - 9.5) / 6) ** 2) - ((z - 8) / 6) ** 2)
    wiese = wiese * (1 - 0.92 * np.clip(weg, 0, 1)) + 0.03 * np.abs(x).clip(0, 30) * st(6, 30, np.abs(x)) * 2.2
    kante = -1.2 + 2.6 * noise(p, 0.09, 3, seed=7) - 0.02 * x * x * 0.4
    t = kante - z
    rau = 1.6 * noise(p, 0.13, 4, seed=8) * st(1, 5, t)
    fels = 7.5 * st(0, 2.6, t) + 5.5 * st(3.2, 6.2, t) + 5.0 * st(6, 24, t) + rau
    return wiese + fels


def hohl(p):
    """Gang und Höhle, innen negativ"""
    rau = 0.32 * noise(p, 0.5, 4, 0.55, 11) + 0.10 * noise(p, 2.1, 3, 0.5, 12)
    q = p * np.array([1, 0.86, 1], F)
    gang = poly(q, [(a, b * 0.86, c) for a, b, c in GANG], [1.75, 1.55, 1.5, 1.65, 1.6, 2.1]) + rau
    raum = ell(p, MITTE, HALB) + 1.5 * noise(p, 0.16, 4, 0.5, 13) + rau
    nische = ell(p, (7.5, 1.6, -45), (5, 3.2, 4)) + rau
    schacht = poly(p, [(4.2, 8, -39.5), (5.0, 24, -38)], [1.5, 2.1]) + rau
    h = smin(smin(gang, raum, 1.6), smin(nische, schacht, 0.5), 1.0)
    # Boden: im Gang eben, in der Höhle leicht gewellt, der Teich liegt tiefer
    x, y, z = p.T
    e = np.sqrt(((x - TEICH[0]) / TEICH[2]) ** 2 + ((z - TEICH[1]) / TEICH[3]) ** 2)
    grund = 0.05 * noise(p, 0.7, 3, seed=14) + 0.16 * noise(p, 0.22, 2, seed=15) * st(-29, -34, z)
    grund = grund - 1.15 * st(1.12, 0.62, e) + 1.1 * st(-55, -58, z)
    h = smax(h, grund - y, 0.25)
    return smax(h, -zapfen(p), 0.25)


_r = np.random.RandomState(5)
SPITZEN = []
for _ in range(34):
    a, r = _r.uniform(0, 6.28), _r.uniform(3.5, 11.5)
    c = np.array([MITTE[0] + np.cos(a) * r, 0, MITTE[2] + np.sin(a) * r])
    if np.hypot(c[0] + 0.4, c[2] + 34) < 4.5 or np.hypot(c[0] - 4.2, c[2] + 39.5) < 2.5:
        continue
    SPITZEN.append((c, _r.uniform(0.25, 0.62), _r.uniform(1.2, 3.6), _r.rand() < 0.4))


def zapfen(p):
    """Tropfsteine von der Decke, manche vom Boden"""
    d = np.full(len(p), 9.0, F)
    for c, r, l, unten in SPITZEN:
        q = p - c.astype(F)
        w = np.hypot(q[:, 0], q[:, 2])
        nah = w < 2.5
        if not nah.any():
            continue
        k = np.sqrt(max(1e-3, 1 - ((c[0] - MITTE[0]) / HALB[0]) ** 2 - ((c[2] - MITTE[2]) / HALB[2]) ** 2))
        oben = MITTE[1] + HALB[1] * k + 0.6
        t = q[nah, 1] / (l * 0.55) if unten else (oben - q[nah, 1]) / l
        e = (w[nah] - r * (1.35 - t.clip(0, 1.35)) * (1 + 0.15 * noise(p[nah], 2.0, 2, seed=16))) * 0.8
        d[nah] = np.minimum(d[nah], np.maximum(e, (t - 1.3) * l * 0.4))
    return d


def fest(p):
    x, y, z = p.T
    rau = 0.45 * noise(p, 0.35, 5, 0.55, 21)
    h = boden(x, z)
    steil = st(1.0, 4.0, h)
    # Bänke im Fels
    stufe = 0.22 * np.sin(y * 2.3 + 2 * noise(p, 0.12, 2, seed=22)) * steil
    d = (y - h) * (0.92 - 0.42 * steil) + rau * steil + stufe
    return smax(d, -hohl(p), 0.35)


def teilen(P, N, T):
    """Nach Oberfläche getrennt: Wiese, Fels, Höhle"""
    m, n = P[T].mean(1), N[T].mean(1)
    innen = hohl(m.astype(F)) < 0.55
    tief = innen & (m[:, 2] < 0.8)
    wiese = ~tief & (n[:, 1] > 0.72) & (m[:, 1] < 3.0)
    unten = tief & (n[:, 1] > 0.75)
    return dict(wiese=wiese, fels=~tief & ~wiese, boden=unten, hoehle=tief & ~unten)


def teil(name, mat, P, N, T, farbe):
    k, neu = np.unique(T, return_inverse=True)
    write(os.path.join(ZIEL, "klang_%s.skraw" % name), [Part(mat, P[k], N[k], neu.reshape(-1, 3), col=farbe[k])])


def landschaft():
    P, N, T = mesh(fest, (-46, -2.6, -62), (46, 25, 44), float(os.environ.get("GITTER", 0.24)))
    # Oberkante des Gitters und Außenränder weg
    m = P[T].mean(1)
    T = T[(m[:, 1] < 24.6) & (m[:, 1] > -2.3) & (np.abs(m[:, 0]) < 45.8) & (m[:, 2] < 43.8) & (m[:, 2] > -61.8)]
    ao = np.ones(len(P), F)
    for a in (0.35, 0.9, 2.2):
        ao *= 1 - 0.42 * np.clip(1 - fest((P + N * a).astype(F)) / a, 0, 1)
    moos = np.clip(0.5 + 0.9 * noise(P, 0.5, 4, seed=31) + 0.5 * (N[:, 1] - 0.3), 0, 1)
    # Auf der Wiese zeigt die Maske den ausgetretenen Weg
    weg = np.exp(-(((P[:, 0] - 0.5 * np.sin(P[:, 2] * 0.25)) / 0.95) ** 2) * (1 + 0.5 * noise(P, 0.8, 3, seed=32)))
    tuer = np.exp(-(((P[:, 2] - 8) / 0.9) ** 2)) * st(0, 1, P[:, 0]) * st(7.5, 5.8, P[:, 0])
    weg = np.clip(np.maximum(weg, tuer), 0, 1)
    aussen = (N[:, 1] > 0.6) & (P[:, 1] < 3) & (P[:, 2] > -3)
    maske = np.where(aussen, weg, moos)
    farbe = np.stack([ao, 0 * ao, 0.5 + 0.5 * noise(P, 0.2, 2, seed=33), maske], 1)
    for n, w in teilen(P, N, T).items():
        teil(n, "klang_" + n, P, N, T[w], farbe)


def ferne():
    """Dasselbe Gelände grob bis zum Horizont, mit einem Loch, wo das feine liegt"""
    a = np.sinh(np.linspace(-3.2, 3.2, 221)) * 38
    x, z = np.meshgrid(a, a - 9, indexing="ij")
    n = len(a)
    h = boden(x.ravel().astype(F), z.ravel().astype(F)).reshape(n, n) - 0.05
    P = np.stack([x, h, z], -1)
    d = np.cross(np.gradient(P, axis=1), np.gradient(P, axis=0))
    N = (d / np.linalg.norm(d, axis=-1, keepdims=True)).reshape(-1, 3)
    P = P.reshape(-1, 3)
    i = (np.arange(n - 1)[:, None] * n + np.arange(n - 1)).ravel()
    T = np.concatenate([np.stack([i, i + 1, i + n], 1), np.stack([i + 1, i + n + 1, i + n], 1)])
    m = P[T]
    innen = ((np.abs(m[..., 0]) < 45.7) & (m[..., 2] < 43.7) & (m[..., 2] > -61.7)).all(1)
    T, eben = T[~innen], N[T[~innen], 1].mean(1) > 0.8
    farbe = np.stack([np.ones(len(P)), 0 * P[:, 0], 0.5 + 0.5 * noise(P.astype(F), 0.02, 3, seed=33), 0 * P[:, 0]], 1)
    teile = []
    for mat, w in (("klang_wiese", eben), ("klang_fels", ~eben)):
        k, neu = np.unique(T[w], return_inverse=True)
        teile.append(Part(mat, P[k], N[k], neu.reshape(-1, 3), col=farbe[k]))
    write(os.path.join(ZIEL, "klang_ferne.skraw"), teile)


if __name__ == "__main__":
    was = sys.argv[1:] or ["landschaft", "ferne", "schaenke", "rolle", "fackel"]
    for w in was:
        globals()[w]()
