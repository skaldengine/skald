"""Texturen der Tiere: Farbtafeln fürs Fell (u Wurzel bis Spitze, v Haarart), Augen, Leder, Reitzeug.
LAUT=1 python art/labor/vierbeiner/stoffe.py      schreibt games/labor/textures/vierbeiner_*"""

import os

import grund as G
import numpy as np
import textures as X
import textures.speichern as sp

sp.OUT = os.path.join(G.ZIEL, "textures")
F, st, lerp, rng = X.F, X.st, X.lerp, X.rng01
L = lambda c: np.array(c, F) ** 2.2

# v der Tafel: davon bestreiten 0 bis .80 das Fell, darüber nackte Haut
BLOSS, MAUL = 0.88, 0.96


def tafel(name, arten, bloss, maul, rauh=0.55):
    """`arten`: Farben [(Wurzel, Mitte, Band, Spitze)…] von v = 0 bis 0.8"""
    T = X.Tile(256, 7)
    u, v = T.u, T.v / 0.80
    n = len(arten)
    K = np.array([0.0, 0.42, 0.72, 1.0], F)
    reihen = np.stack([np.stack([np.interp(T.u[0], K, L(a)[:, c]) for c in range(3)], -1) for a in arten]).astype(F)
    x = np.clip(v, 0, 1) * (n - 1)
    i = np.clip(np.floor(x).astype(int), 0, n - 2)
    w = (x - i)[..., None]
    spalte = np.broadcast_to(np.arange(256), (256, 256))
    col = reihen[i, spalte] * (1 - w) + reihen[i + 1, spalte] * w
    col = np.where((T.v > 0.84)[..., None], L(bloss) * (0.8 + 0.4 * u[..., None]), col)
    col = np.where((T.v > 0.92)[..., None], L(maul) * (0.6 + 0.8 * u[..., None]), col)
    X.save(name, T, col, 0.5, np.where(T.v > 0.92, 0.32, np.where(T.v > 0.84, 0.5, rauh)), size=1, depth=0.0, ao=0)


def auge(name, innen, aussen, weiss, quer=1.0):
    """Kugel mit v = Winkel zur Blickrichtung (0 vorne), u rundherum. `quer` > 1: liegende Pupille"""
    T = X.Tile(512, 11)
    th, al = T.v * np.pi, 2 * np.pi * T.u
    x, y = th * np.cos(al), th * np.sin(al)
    fas = T.fbm((52, 2), 4, 0.6, 2, "ridge")
    q = th / 0.80
    pup = st(0.02, -0.02, np.hypot(x / quer, y * (1.25 if quer > 1 else 1)) - 0.25)
    iris = st(1.03, 0.95, q)
    c = lerp(L(weiss), L(weiss) * 0.4, st(1.1, 2.2, q))
    ic = lerp(L(innen), L(aussen), np.clip(q * 1.05 + 0.30 * fas - 0.1, 0, 1))
    ic = ic * (0.75 + 0.5 * rng(fas))[..., None]
    ic = lerp(ic, (0.004, 0.003, 0.002), st(0.80, 0.98, q))
    c = lerp(lerp(c, ic, iris), (0.0015, 0.0015, 0.0015), pup)
    X.save(name, T, c, 0.5, 0.05, size=0.1, depth=0.0, ao=0)


def leder():
    """Nasenspiegel und Ballen: Felderung wie Kopfsteine"""
    T = X.Tile(512, 12)
    u, v = T.warp(6, 0.02)
    a, b, z = T.worley(26, 26, 1, 0.85, u, v)
    h = rng(st(0.03, 0.4, b - a) * 0.8 + 0.2 * z)
    col = lerp((0.006, 0.005, 0.005), (0.032, 0.027, 0.026), h)
    X.save("vierbeiner_leder", T, col, h, 0.30 + 0.25 * (1 - h), size=0.04, depth=0.0012)


def decke():
    """Kurzes, glattes Pferdehaar: feine Strähnen in Richtung u. Hell, die Farbe gibt das Material"""
    T = X.Tile(1024, 13)
    u, v = T.warp(5, 0.02)
    a = T.fbm((18, 190), 4, 0.6, 1, "ridge", u, v)
    b = T.fbm((9, 70), 4, 0.55, 2, None, u, v)
    g = T.fbm(5, 5, 0.55, 3)
    h = rng(0.6 * a + 0.5 * b)
    col = lerp((0.62, 0.58, 0.55), (0.98, 0.98, 0.98), h) * (0.92 + 0.10 * g)[..., None]
    X.save("vierbeiner_decke", T, col, h, 0.50 + 0.16 * (1 - h), size=0.12, depth=0.0009, ao=0.5)


def sattel():
    T = X.Tile(1024, 14)
    a, b, z = T.worley(60, 60, 1, 0.9)
    f = T.fbm((7, 9), 6, 0.6, 3, "ridge")
    g = T.fbm(4, 6, 0.6, 4)
    h = rng(0.5 * st(0.02, 0.35, b - a) + 0.35 * g + 0.25 * f)
    col = lerp((0.030, 0.013, 0.006), (0.125, 0.056, 0.024), rng(h + 0.8 * g))
    X.save("vierbeiner_sattel", T, col, h, 0.42 + 0.30 * (1 - h) - 0.1 * st(0.2, 0.6, g), size=0.35, depth=0.0025)


if __name__ == "__main__":
    # Wolf: Creme, Ocker, grau gebändert, dunkel mit schwarzer Spitze
    tafel(
        "vierbeiner_wolf",
        [
            [(0.50, 0.47, 0.43), (0.70, 0.66, 0.60), (0.78, 0.74, 0.68), (0.80, 0.77, 0.72)],
            [(0.42, 0.37, 0.32), (0.60, 0.52, 0.42), (0.66, 0.56, 0.43), (0.55, 0.45, 0.34)],
            [(0.34, 0.31, 0.28), (0.55, 0.50, 0.44), (0.68, 0.64, 0.57), (0.26, 0.24, 0.22)],
            [(0.28, 0.26, 0.24), (0.42, 0.39, 0.35), (0.58, 0.54, 0.48), (0.10, 0.10, 0.10)],
            [(0.20, 0.19, 0.18), (0.26, 0.24, 0.22), (0.30, 0.28, 0.26), (0.05, 0.05, 0.05)],
        ],
        (0.085, 0.075, 0.075),
        (0.46, 0.20, 0.19),
    )
    # Pferd: Langhaar schwarzbraun, Fesselhaar
    tafel(
        "vierbeiner_pferd",
        [
            [(0.10, 0.08, 0.07), (0.13, 0.10, 0.09), (0.16, 0.12, 0.10), (0.22, 0.16, 0.12)],
            [(0.16, 0.11, 0.08), (0.26, 0.17, 0.11), (0.33, 0.22, 0.14), (0.40, 0.28, 0.18)],
            [(0.62, 0.60, 0.57), (0.75, 0.73, 0.70), (0.80, 0.78, 0.75), (0.82, 0.80, 0.77)],
        ],
        (0.12, 0.10, 0.10),
        (0.42, 0.22, 0.20),
        0.42,
    )
    auge("vierbeiner_auge_wolf", (0.86, 0.66, 0.22), (0.52, 0.30, 0.06), (0.42, 0.34, 0.28))
    auge("vierbeiner_auge_pferd", (0.24, 0.13, 0.07), (0.10, 0.05, 0.03), (0.30, 0.22, 0.18), 2.2)
    leder()
    decke()
    sattel()
