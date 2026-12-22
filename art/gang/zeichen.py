"""Zeichen der Pilger in Ocker auf dem Fels: Hände, Rad, sitzende Figur. Ein kleines Bild mit vier Feldern, die Netze
schmiegen sich an die Wand. -> games/klamm/textures/gang_zeichen_*.png, games/klamm/models/gang_zeichen_*.skraw"""

import numpy as np
from PIL import Image

from hoehle.ausgabe import M, SPIEL
from hoehle_szene.buch import strahl
from sdf import F, noise
from skraw import Part, write
from .linie import punkt, richtung
from .netze import TEILE, teil

HAND, SCHATTEN, RAD, FIGUR = range(4)
# Meter, Seite, Höhe über dem Boden, Größe, Feld, Drehung in Grad
ZEICHEN = [
    (17.8, 1, 1.62, 0.21, HAND, 8),
    (18.05, 1, 1.86, 0.20, HAND, -14),
    (18.35, 1, 1.55, 0.19, HAND, 20),
    (18.7, 1, 1.80, 0.30, SCHATTEN, 4),
    (19.15, 1, 1.42, 0.16, HAND, -6),
    (19.3, 1, 2.05, 0.21, HAND, 11),
    (19.7, 1, 1.70, 0.28, SCHATTEN, -18),
    (20.1, 1, 1.95, 0.19, HAND, 3),
    (28.4, 1, 1.75, 0.62, RAD, 5),
    (29.5, 1, 1.35, 0.60, FIGUR, -2),
    (30.2, 1, 1.40, 0.52, FIGUR, 3),
    (48.6, -1, 1.70, 0.75, FIGUR, 0),
    (49.3, -1, 1.35, 0.20, HAND, 12),
    (49.6, -1, 1.60, 0.21, HAND, -9),
    (49.9, -1, 1.95, 0.29, SCHATTEN, 6),
    (62.0, 1, 1.35, 0.60, RAD, -8),
    (98.2, -1, 1.80, 0.65, RAD, 4),
    (99.3, -1, 1.45, 0.55, FIGUR, 2),
    (100.1, -1, 1.50, 0.58, FIGUR, -3),
    (100.8, -1, 1.72, 0.20, HAND, 15),
]


def _kapsel(X, Y, a, b, r):
    ab = np.subtract(b, a)
    h = np.clip(((X - a[0]) * ab[0] + (Y - a[1]) * ab[1]) / (ab @ ab), 0, 1)
    return np.hypot(X - a[0] - h * ab[0], Y - a[1] - h * ab[1]) - r


def bild():
    """Deckung 0..1 der vier Felder, mit trockenem Pinsel und abgeblättert"""
    n = 512
    y, x = np.mgrid[0:n, 0:n] / (n - 1) * 2 - 1
    y = -y
    p = np.stack([x.ravel(), y.ravel(), 0 * x.ravel()], 1).astype(F)
    R = lambda f, o, s: noise(p, f, o, 0.55, s).reshape(n, n)
    hand = np.minimum.reduce(
        [
            np.hypot(x / 0.36, (y + 0.28) / 0.40) * 0.37 - 0.37,
            *[
                _kapsel(x, y, a, b, r)
                for a, b, r in (
                    ((-0.25, 0.0), (-0.42, 0.48), 0.072),
                    ((-0.08, 0.05), (-0.13, 0.74), 0.078),
                    ((0.09, 0.05), (0.13, 0.78), 0.078),
                    ((0.25, 0.0), (0.37, 0.60), 0.072),
                    ((0.28, -0.35), (0.66, 0.10), 0.080),
                )
            ],
        ]
    )
    r, w = np.hypot(x, y), np.arctan2(y, x)
    rad = np.minimum.reduce(
        [
            np.abs(r - 0.82) - 0.045,
            np.abs(r - 0.66) - 0.018,
            r - 0.13,
            np.maximum(np.abs(np.sin(w * 4)) * r / 4 - 0.022, r - 0.66),
        ]
    )
    figur = np.minimum.reduce(
        [
            np.hypot(x, y - 0.50) - 0.155,
            np.abs(np.hypot(x, y - 0.50) - 0.33) - 0.020,
            _kapsel(x, y, (0, 0.26), (0, -0.25), 0.19),
            _kapsel(x, y, (-0.2, 0.18), (-0.34, -0.22), 0.065),
            _kapsel(x, y, (0.2, 0.18), (0.34, -0.22), 0.065),
            _kapsel(x, y, (-0.48, -0.42), (0.48, -0.42), 0.125),
            np.maximum(np.abs(y + 0.66) - 0.03, np.abs(x) - 0.66),
        ]
    )
    felder = []
    for k, d in enumerate((hand, hand, rad, figur)):
        z = 0.05 * R(5, 3, k) + 0.02 * R(22, 2, k + 4)
        a = np.clip(0.5 - (d + z) / 0.02, 0, 1)
        if k == SCHATTEN:  # um die Hand herum gesprüht
            a = np.clip(1.15 - r * 1.15 + 0.35 * R(3, 3, 9), 0, 1) ** 0.7 * (1 - np.clip(0.5 - d / 0.04, 0, 1))
            a = np.clip((a - 0.5 * (0.5 + 0.5 * R(60, 2, 5))) * 2.4, 0, 1)
        a = a * np.clip(1.0 + 2.1 * R(4.5, 5, k + 20) + 0.7 * R(30, 2, k + 30), 0, 1)
        felder.append(a)
    return np.vstack([np.hstack(felder[:2]), np.hstack(felder[2:])])


def textur():
    a = bild()
    n = len(a)
    y, x = np.mgrid[0:n, 0:n] / n
    f = noise(np.stack([x.ravel(), y.ravel(), 0 * x.ravel()], 1).astype(F), 7, 5, 0.6, 3).reshape(n, n)
    farbe = (
        np.array([0.40, 0.205, 0.135]) * (1 + 0.45 * f[..., None])
        + np.array([0.05, 0.035, 0.0]) * np.clip(f, 0, 1)[..., None]
    )
    T = SPIEL + "textures/gang_zeichen_"
    sichern = lambda name, q: Image.fromarray((np.clip(q, 0, 1) * 255 + 0.5).astype("u1")).save(T + name + ".png")
    sichern("base", farbe)
    sichern("alpha", a)
    sichern("norm", np.broadcast_to([0.5, 0.5, 1.0], (n, n, 3)))
    sichern("orm", np.broadcast_to([1.0, 0.8, 0.0], (n, n, 3)))
    sichern("height", 0.5 + 0.2 * f)


def netze():
    V = [[], [], []]
    for s, seite, hoch, g, feld, dreh in ZEICHEN:
        m = punkt(s, 0.0, hoch)
        n = richtung(np.array(s))
        quer = np.array([-n[1], 0, n[0]]) * seite
        laengs = np.array([n[0], 0, n[1]]) * -seite  # von vorn gesehen nach rechts
        k = 17
        a, b = np.meshgrid(np.linspace(-0.5, 0.5, k), np.linspace(-0.5, 0.5, k), indexing="ij")
        w = np.radians(dreh)
        u, v = a * np.cos(w) - b * np.sin(w), a * np.sin(w) + b * np.cos(w)
        o = m + laengs * (u.ravel() * g)[:, None] + np.array([0, 1.0, 0]) * (v.ravel() * g)[:, None]
        P, N, t = strahl(o, quer)
        P = P + N * 0.006
        i = np.arange(k * k).reshape(k, k)
        T = np.concatenate(
            [
                np.stack([i[:-1, :-1], i[1:, :-1], i[1:, 1:]], -1).reshape(-1, 3),
                np.stack([i[:-1, :-1], i[1:, 1:], i[:-1, 1:]], -1).reshape(-1, 3),
            ]
        )
        # An Kanten nicht über die Tiefe spannen
        T = T[np.ptp(t[T], axis=1) < g / k * 4]
        fn = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
        um = (fn * N[T].mean(1)).sum(1) < 0
        T[um] = T[um][:, ::-1]
        rand = 0.004
        U = np.stack(
            [
                (feld % 2 + rand + (a.ravel() + 0.5) * (1 - 2 * rand)) / 2,
                (feld // 2 + 1 - rand - (b.ravel() + 0.5) * (1 - 2 * rand)) / 2,
            ],
            1,
        )
        V[int(teil(s))].append((P, N, T, U))
        print("Zeichen", s, "Abstand", round(float(np.median(t)), 2), len(T))
    for name, X in zip(TEILE, V):
        if X:
            o = np.cumsum([0] + [len(x[0]) for x in X])
            P, N, U = (np.concatenate([x[j] for x in X]) for j in (0, 1, 3))
            T = np.concatenate([x[2] + a for x, a in zip(X, o)])
            C = np.tile([1.0, 0, 0.5, 0], (len(P), 1))
            write(M + f"gang_zeichen_{name}.skraw", [Part("gang_zeichen", P, N, T, U, C)])


def zeichen():
    textur()
    netze()
