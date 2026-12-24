"""Vögel für den Himmel, billig gebaut: vogel0-3 und segler0-2 sind Stellungen eines Flügelschlags (ein Ding,
das sein Modell wechselt), reiher mit eigenen Flügeln.
python art/voegel.py      schreibt cache/art/models/{vogel?,segler?,reiher,reiher_l,reiher_r}.skraw"""

import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import leise
import numpy as np
from skraw import Part, write

ART = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "cache", "art", "models")
PI = np.pi


def netz(P, zu=False):
    nu, nv = P.shape[:2]
    i = np.arange(nu * nv).reshape(nu, nv)
    j = np.roll(i, -1, 1) if zu else i[:, 1:]
    a = i if zu else i[:, :-1]
    t = np.concatenate(
        [np.stack([a[:-1], a[1:], j[1:]], -1).reshape(-1, 3), np.stack([a[:-1], j[1:], j[:-1]], -1).reshape(-1, 3)]
    )
    p = P.reshape(-1, 3)
    n = np.zeros_like(p)
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    [np.add.at(n, t[:, k], f) for k in range(3)]
    return p, n / np.linalg.norm(n, axis=1, keepdims=True).clip(1e-9), t


def teil(P, zu=False, hell=0.5, m="gefieder"):
    p, n, t = netz(P, zu)
    if zu and (n * (p - p.mean(0))).sum() < 0:
        t = t[:, ::-1]
        n = -n
    if not zu and n[:, 1].mean() < 0:
        t = t[:, ::-1]
        n = -n
    return Part(m, p, n, t, col=np.stack([np.ones(len(p)), 0 * p[:, 0], np.full(len(p), hell), 0 * p[:, 0]], 1))


def leib(z, r, y, n=9):
    a = np.arange(n) * 2 * PI / n
    return np.stack([np.stack([np.cos(a) * b, np.sin(a) * b + h, np.full(n, c)], 1) for c, b, h in zip(z, r, y)])


def fluegel(s, spann, tiefe, winkel, knick, zurueck, spitz=0.25, finger=5, zurueck2=None):
    """Fläche mit Armknick und Handschwingen. winkel = Oberarm, knick = Hand dazu, zurueck = Pfeilung der Hand"""
    u = np.linspace(0, 1, 15)
    L = u * spann
    P = np.zeros((len(u), 5, 3))
    x = y = z = 0
    b = 0.42
    for i, q in enumerate(u):
        d = L[i] - (L[i - 1] if i else 0)
        w = np.radians(winkel + (knick * np.clip((q - b) / 0.3, 0, 1)))
        sw = np.radians(-14 if q < b else zurueck * np.clip((q - b) / 0.2, 0, 1))
        x += d * np.cos(w) * np.cos(sw)
        y += d * np.sin(w)
        z += d * np.sin(sw)
        t = tiefe * np.interp(q, [0, 0.15, b, 0.75, 1], [0.85, 1, 0.95, 0.72, spitz])
        fr = 1 - (0.20 * (np.abs(np.sin((q - b) / (1 - b) * PI * finger)) < 0.45) if q > b + 0.1 and finger else 0)
        for k, v in enumerate(np.linspace(0, 1, 5)):
            P[i, k] = (s * x, y + 0.10 * t * np.sin(v**0.7 * PI), z + t * (v * (fr if v > 0.7 else 1) - 0.25))
    return P


def schwanz(z, l, b, y=0):
    u = np.linspace(-1, 1, 7)
    return np.stack(
        [np.stack([u * 0.02, 0 * u + y, 0 * u + z], 1), np.stack([u * b, 0 * u + y, z + l * (1 - 0.18 * u * u)], 1)]
    )


if __name__ == "__main__":
    k = leib(
        [-0.30, -0.26, -0.20, -0.15, -0.08, 0.02, 0.14, 0.24, 0.30],
        [0.003, 0.012, 0.038, 0.042, 0.058, 0.075, 0.062, 0.030, 0.010],
        [0.01, 0.012, 0.015, 0.012, 0, -0.01, 0, 0.01, 0.012],
    )
    for i, (w, kn) in enumerate(((46, 14), (16, -4), (-4, -6), (-34, 10))):
        write(
            f"{ART}/vogel{i}.skraw",
            [teil(k, True), teil(schwanz(0.24, 0.20, 0.09, 0.01))]
            + [teil(fluegel(s, 0.56, 0.20, w, kn, 22 if i < 3 else 34)) for s in (-1, 1)],
        )
    k = leib([-0.10, -0.075, -0.03, 0.03, 0.08], [0.004, 0.018, 0.024, 0.018, 0.004], [0] * 5, 7)
    for i, w in enumerate((26, -3, -28)):
        write(
            f"{ART}/segler{i}.skraw",
            [teil(k, True), teil(schwanz(0.06, 0.07, 0.022))]
            + [teil(fluegel(s, 0.23, 0.05, w, -6, 42, 0.10, 0)) for s in (-1, 1)],
        )
    # Reiher: Hals eingezogen, Beine lang nach hinten
    k = leib(
        [-0.62, -0.52, -0.43, -0.38, -0.31, -0.24, -0.12, 0.05, 0.22, 0.34],
        [0.002, 0.010, 0.030, 0.032, 0.034, 0.060, 0.095, 0.10, 0.062, 0.015],
        [0.05, 0.05, 0.055, 0.05, 0.0, -0.05, -0.03, 0, 0.01, 0.01],
        12,
    )
    beine = [
        teil(
            leib([0.25, 0.5, 0.78, 0.92], [0.012, 0.009, 0.009, 0.004], [-0.02, -0.01, -0.02, -0.05], 5)
            + np.array([s * 0.03, 0, 0]),
            True,
            m="schnabel",
        )
        for s in (-1, 1)
    ]
    write(
        f"{ART}/reiher.skraw",
        [teil(k[2:], True), teil(k[:3], True, m="schnabel"), teil(schwanz(0.30, 0.16, 0.08, 0.01))] + beine,
    )
    for n, s in (("l", -1), ("r", 1)):
        write(
            f"{ART}/reiher_{n}.skraw",
            [teil(fluegel(s, 0.88, 0.33, 0, -7, 24, 0.30, 6) + np.array([s * 0.05, 0.03, -0.05]))],
        )
