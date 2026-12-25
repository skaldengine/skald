"""Weiche Körper: Strohsack und Lederball. Geschlossene Häute, damit sich Zellen hineinlegen lassen"""

from formen import *


def strohsack():
    """1,1 × 0,36 × 0,7 m, zugebunden bei +x, liegt mit der Unterseite auf y 0"""
    p, t = wuerfel(40)
    halb = np.array([0.5, 0.18, 0.34])
    # Kissenform: zu den Rändern hin dünner, Ecken abgerundet
    q = p / (np.abs(p) ** 5).sum(1)[:, None] ** 0.2
    duenn = np.sqrt(np.clip(1 - 0.8 * np.maximum(np.abs(q[:, 0]) ** 3, np.abs(q[:, 2]) ** 4), 0.05, 1))
    p = q * halb
    p[:, 1] *= duenn
    # Hals: vor dem Ende eingeschnürt, dahinter wieder aufgefächert
    hals = np.exp(-(((p[:, 0] - 0.40) / 0.05) ** 2))
    p[:, 2] *= 1 - 0.72 * hals
    p[:, 1] *= 1 - 0.55 * hals
    # Falten strahlen vom Hals aus, Stroh beult die Haut
    nah = np.exp(-(((p[:, 0] - 0.40) / 0.22) ** 2))
    n = normalen(p, t)
    p = p + n * (np.sin(np.arctan2(p[:, 1], p[:, 2]) * 13 + noise(p, 3, 2) * 2) * 0.012 * nah)[:, None]
    p = p + n * (noise(p + 7.3, 7, 3)[:, None] * 0.022 + noise(p + 2.1, 26, 2)[:, None] * 0.004)
    p[:, 1] -= p[:, 1].min()
    fleck = np.clip(noise(p + 3.7, 4.0, 3) * 1.5 - 0.3, 0, 1)
    w = np.linspace(0, 2 * np.pi, 25)[:-1]
    schnur = []
    for k in range(3):
        x = 0.385 + k * 0.014
        ring = np.abs(p[:, 0] - x) < 0.02
        hy, hz, my = np.ptp(p[ring, 1]) / 2 + 0.004, np.abs(p[ring, 2]).max() + 0.004, p[ring, 1].mean()
        schnur.append(np.stack([0 * w + x, my + hy * np.sin(w), hz * np.cos(w)], 1))
    return [teil("physik_sack", p, t, None, None, 0.5, fleck)] + [reif(s, 0.0075) for s in schnur]


def reif(mitte, r, n=7):
    """Geschlossene Schnur entlang eines Rings von Punkten"""
    m, a = len(mitte), np.arange(n) / n * 2 * np.pi
    kern = mitte.mean(0)
    aus = mitte - kern
    aus /= np.linalg.norm(aus, axis=1)[:, None]
    quer = np.array([1.0, 0, 0])
    weg = np.cos(a)[None, :, None] * aus[:, None] + np.sin(a)[None, :, None] * quer
    p = (mitte[:, None] + r * weg).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(m), np.arange(n), indexing="ij")
    q = lambda x, y: ((x % m) * n + y % n).ravel()
    t = np.concatenate(
        [np.stack([q(i, j), q(i + 1, j), q(i + 1, j + 1)], 1), np.stack([q(i, j), q(i + 1, j + 1), q(i, j + 1)], 1)]
    )
    # Nach außen drehen
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    ring = mitte[(t[:, 0] // n)]
    if (f * (p[t[:, 0]] - ring)).sum() < 0:
        t = t[:, ::-1]
    return teil(SEIL, p, t)


def lederball():
    """Halbmesser 0,3 m, zwölf Bahnen mit eingezogenen Nähten"""
    p, t = wuerfel(34)
    p = p / np.linalg.norm(p, axis=1)[:, None]
    lang = np.arctan2(p[:, 2], p[:, 0])
    naht = np.abs(((lang / (2 * np.pi) * 12) % 1) - 0.5) * 2
    tief = np.clip((naht - 0.86) / 0.14, 0, 1) * np.clip((0.97 - np.abs(p[:, 1])) / 0.1, 0, 1)
    r = 0.30 - tief * 0.007 + noise(p * 2.0, 2.2, 3) * 0.006
    bahn = np.floor(lang / (2 * np.pi) * 12) % 2
    return [teil("physik_leder", p * r[:, None], t, None, None, 0.35 + 0.3 * bahn, tief)]
