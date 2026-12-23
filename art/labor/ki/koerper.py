"""Der Festkörper der ganzen Festung als ein grobes Netz: darauf wird gegangen, daran prallt und dahinter versteckt man
sich. -> games/labor/models/ki_koerper.skraw"""

import os
import sys

import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path[:0] = [ROOT + "/art", HIER]
from lageplan import STUECKE
from skraw import Part, write

G = 3.6
SEITEN = np.array(
    [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]]
)  # je vier Ecken eines Quaders, Ecke = 4x + 2y + z


def q(x0, y0, z0, x1, y1, z1):
    return np.array([[x, y, z] for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)], float)


def zinnen(u0, u1, v, laengs="x"):
    """Brustwehr mit Lücken wie im Modell"""
    B = [(u0, G - 0.3, v - 0.225, u1, G + 0.97, v + 0.225)]
    k = np.floor((u0 + 1) / 2) * 2 - 1
    while k < u1:
        a, b = max(k - 0.64 + 0.0, u0), min(k + 0.64, u1)
        if b - a > 0.05:
            B.append((a, G + 0.9, v - 0.225, b, G + 1.68, v + 0.225))
        k += 2
    if laengs == "z":
        B = [(z0, y0, x0, z1, y1, x1) for x0, y0, z0, x1, y1, z1 in B]
    return [q(*b) for b in B]


def mauer():
    return [q(-3, -1.6, -1.1, 3, G, 1.1)] + zinnen(-3, 3, 0.875)


def bresche():
    B = [q(-3, -1.6, -1.3, 3, 0.03, 1.3)]
    for i in range(4):
        y = i * 0.9
        r = 1.35 + 0.34 * (y + 0.45)
        for a in (-1, 1):
            B.append(q(min(a * r, a * 3), max(y, 0), -1.1, max(a * r, a * 3), y + 0.9, 1.1))
    return B + zinnen(-3, -2.72, 0.875) + zinnen(2.72, 3, 0.875)


def ecke():
    B = [q(-2.7, -3.9, -2.7, 2.7, G, 2.7)] + zinnen(-2.72, 2.72, 2.5) + zinnen(-2.72, 2.72, 2.5, "z")
    return B + [q(-2.7, G, -2.7, -1.4, G + 0.9, -2.3), q(-2.7, G, -2.7, -2.3, G + 0.9, -1.4)]


def dach():
    return [q(a * 2 - 0.11, G, b * 2 - 0.11, a * 2 + 0.11, 6.5, b * 2 + 0.11) for a in (-1, 1) for b in (-1, 1)] + [
        q(-2.6, 6.6, -2.6, 2.6, 7.2, 2.6)
    ]


def torbau():
    B = [q(a, -3.9, -2.4, b, G, 2.4) for a, b in ((-3.5, -1.6), (1.6, 3.5))] + [q(-1.6, -3.9, -2.4, 1.6, 0, 2.4)]
    x = np.linspace(-1.6, 1.6, 17)
    for a, b in zip(x, x[1:]):
        h = 1.55 + np.sqrt(max(1.6**2 - max(abs(a), abs(b)) ** 2, 0))
        B.append(q(a, h, -2.4, b, G, 2.4))
    B += zinnen(-3.5, 3.5, 2.2) + [q(-3.5, G, -2.38, 3.5, G + 0.8, -2.02)]
    return B + [q(a - 0.225, G, 0.1, a + 0.225, G + 0.95, 2.4) for a in (-3.28, 3.28)]


def treppe():
    B = [q(-3.4 + 0.3 * k, -0.8, -0.72, -3.1 + 0.3 * k, 0.2 * (k + 1), 0.72) for k in range(18)]
    return B + [q(2.0, -0.8, -0.72, 3.4, G, 0.72)]


def steg():
    B = [q(-1.65, -0.35, -6.05, 1.65, 0, 6.05)]
    for a in (-1, 1):
        B.append(q(a * 1.56 - 0.06, 0, -6, a * 1.56 + 0.06, 1.0, 6))
        B += [q(a * 1.5 - 0.17, -4, z - 0.17, a * 1.5 + 0.17, -0.3, z + 0.17) for z in (-3, 0.2, 3.2)]
    return B


def haus(x, z, wand, first):
    dachstuhl = q(-x - 0.4, wand, -z - 0.5, x + 0.4, first, z + 0.5)
    dachstuhl[[2, 3, 6, 7], 2] = 0
    return [q(-x, -1, -z, x, wand, z), dachstuhl]


FORM = dict(
    mauer0=mauer,
    mauer1=mauer,
    bresche=bresche,
    ecke=ecke,
    dach=dach,
    torbau=torbau,
    treppe=treppe,
    steg=steg,
    haus0=lambda: haus(3.9, 2.85, 2.9, 6.6),
    haus1=lambda: haus(2.5, 2.4, 2.9, 6.1),
    pult=lambda: [q(-0.46, -0.1, -0.46, 0.46, 1.0, 0.46)],
)


def bauen():
    P, N, T = [], [], []
    for n, x, y, z, w, s in STUECKE:
        a = np.radians(w)
        R = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
        for b in FORM[n]():
            e = (b * [s, 1, 1]) @ R.T + [x, y, z]
            for f in SEITEN:
                v = e[f]
                n3 = np.cross(v[1] - v[0], v[2] - v[0])
                if np.linalg.norm(n3) < 1e-9:
                    n3 = np.cross(v[2] - v[0], v[3] - v[0])
                n3 = n3 / max(np.linalg.norm(n3), 1e-9)
                if n3 @ (v.mean(0) - e.mean(0)) < 0:
                    v, n3 = v[::-1], -n3
                o = len(P) * 4
                P.append(v)
                N.append(np.tile(n3, (4, 1)))
                T += [[o, o + 1, o + 2], [o, o + 2, o + 3]]
    write(ROOT + "/games/labor/models/ki_koerper.skraw", [Part("ki_stein", np.vstack(P), np.vstack(N), np.array(T))])


if __name__ == "__main__":
    bauen()
