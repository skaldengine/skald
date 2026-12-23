"""Das Tal der Stadt: Gelände und Höhenkarte, dazu die Ferne.  python art/labor/simulation/land.py"""

import os, struct
import numpy as np
from form import P, ZIEL, fbm, rausche
from skraw import Part, write

RAND = 900  # halbe Kante des genauen Geländes in Metern
SCHRITT = 3.0
FERNE, GROB = 7200, 60.0
BREIT = 21.0  # halbe Breite des Flusses


def fluss(x):
    """Mitte des Flusses, der von West nach Ost fließt"""
    return 205 + 46 * np.sin(x / 212 + 0.4) + 15 * np.sin(x / 87)


def hoehe(x, z):
    """Meter über dem Wasser"""
    d = np.abs(z - fluss(x)) * 0.94
    b = BREIT + 3 * rausche(x / 40, z / 40, 5)
    # Aue, dann sanft ansteigend, außen Hügel
    r = np.hypot(x * 0.92, (z - 20) * 1.02)
    land = 2.1 + 0.012 * np.maximum(d - 60, 0) + 0.5 * fbm(x / 90, z / 90, 3, 1) * np.clip(d / 80, 0, 1)
    huegel = (
        np.clip((r - 560) / 900, 0, 1) ** 1.5 * (150 + 90 * fbm(x / 640, z / 640, 4, 2)) * np.clip((d - 90) / 380, 0, 1)
    )
    berg = np.clip((r - 2300) / 4200, 0, 1) ** 1.3 * (420 + 380 * fbm(x / 1500, z / 1500, 5, 3))
    ufer = np.clip((d - b) / 11, 0, 1)
    ufer = ufer * ufer * (3 - 2 * ufer)
    tief = -3.2 + 0.4 * rausche(x / 15, z / 15, 9)
    return tief + (land + np.maximum(huegel, 0) + np.maximum(berg, 0) - tief) * ufer


def netz(mat, x, z, farbe, loch=None):
    """Gitter an den Achsen x und z. loch: Hälfte des ausgesparten Quadrats"""
    X, Z = np.meshgrid(x, z)
    Y = hoehe(X, Z)
    dx, dz = np.gradient(Y, x, axis=1), np.gradient(Y, z, axis=0)
    n = np.stack([-dx, np.ones_like(Y), -dz], -1)
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    k = len(x)
    i = np.arange(k * len(z)).reshape(len(z), k)
    a, b, c, d = i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]
    t = np.stack([a, c, b, a, d, c], -1).reshape(-1, 6)
    if loch:
        m = (np.abs((X[:-1, :-1] + X[1:, 1:]) / 2) < loch) & (np.abs((Z[:-1, :-1] + Z[1:, 1:]) / 2) < loch)
        t = t[~m.reshape(-1)]
        # Ein Stück tiefer, damit an der Naht nichts durchscheint
        innen = (np.abs(X) <= loch + 1) & (np.abs(Z) <= loch + 1)
        Y = np.where(innen, Y - 4, Y)
    return Part(mat, np.stack([X, Y, Z], -1).reshape(-1, 3), n.reshape(-1, 3), t.reshape(-1, 3), col=farbe(X, Z, Y, n))


def boden(X, Z, Y, n):
    c = np.zeros((*X.shape, 4))
    c[..., 0] = 1
    # Kies am Ufer und im Flussbett
    c[..., 1] = np.clip((1.5 - Y) / 1.0 + 0.35 * rausche(X / 7, Z / 7, 4), 0, 1)
    c[..., 2] = np.clip(0.25 + 0.5 * fbm(X / 50, Z / 50, 3, 6), 0, 1) * (Y > 1.5)
    return c.reshape(-1, 4)


def felder(X, Z, Y, n):
    """Ferne: Flicken von Feldern im Tal, Wald an den Hängen"""
    rng = np.random.default_rng(8)
    q = rng.uniform(-FERNE, FERNE, (1400, 2))
    from scipy.spatial import cKDTree

    w = np.stack([X + 130 * rausche(X / 300, Z / 300, 1), Z + 130 * rausche(X / 300, Z / 300, 2)], -1).reshape(-1, 2)
    i = cKDTree(q).query(w)[1]
    hell = rng.random(len(q))[i]
    wald = np.clip((Y.reshape(-1) - 60) / 30 + 0.9 * fbm(X / 420, Z / 420, 3, 7).reshape(-1), 0, 1)
    c = np.zeros((X.size, 4))
    c[:, 0] = 1 - 0.35 * wald
    c[:, 2] = hell * (1 - wald) + 0.25 * wald
    c[:, 3] = np.where(hell > 0.45, 1, 0) * (1 - wald)
    return c


if __name__ == "__main__":
    x = np.arange(-RAND, RAND + SCHRITT / 2, SCHRITT)
    write(os.path.join(ZIEL, "models", P + "land.skraw"), [netz(P + "land", x, x, boden)])
    X, Z = np.meshgrid(x, x)
    with open(os.path.join(ZIEL, P + "land.hgt"), "wb") as f:
        f.write(struct.pack("<4sIff", b"SKHF", len(x), -RAND, SCHRITT) + hoehe(X, Z).T.astype("<f4").tobytes())
    x = np.arange(-FERNE, FERNE + 1, GROB)
    write(os.path.join(ZIEL, "models", P + "ferne.skraw"), [netz(P + "ferne", x, x, felder, RAND)])
