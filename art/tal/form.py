"""Höhe des Geländes und die Masken darauf: Wege, Burg, Tempel, Fluss"""

import numpy as np
from scipy.spatial import cKDTree

from plan import BRUECKE, BURG, EIS_Y, FLUSS_B, GASSE, HAEUSER, PLATZ, STEG, TEMPEL, TURM, WEG, fluss_x, pfade, spline
from terrain import fbm, ss

W = [spline(p, 0.25) for p in (WEG, GASSE, STEG)]
TREE = [cKDTree(w) for w in W]
TAN = np.gradient(W[0], axis=0)
TAN /= np.linalg.norm(TAN, axis=1)[:, None]
PF = np.vstack([spline(p, 0.25) for p in pfade()])
PT = cKDTree(PF)


def wege(x, z):
    q = np.stack([x.ravel(), z.ravel()], 1)
    d0, i = TREE[0].query(q)
    side = ((q - W[0][i]) * np.stack([-TAN[i, 1], TAN[i, 0]], 1)).sum(1)
    d = np.minimum(d0, np.minimum(TREE[1].query(q)[0] + 0.5, TREE[2].query(q)[0] + 0.9))
    return d.reshape(x.shape), d0.reshape(x.shape), side.reshape(x.shape)


def grob(x, z):
    """Große Formen ohne Kleinkram"""
    f = x - fluss_x(z)
    west = ss(-42, -150, x + 8 * fbm(x * 0.02, z * 0.02, 3))
    ost = ss(58, 165, x + 8 * fbm(x * 0.02 + 5, z * 0.02, 3))
    nord = ss(-52, -88, z + 0.0 * x)
    y = (
        1.6 * fbm(x * 0.018, z * 0.018, 4) * ss(10, 60, np.hypot(x + 4, z - 8))
        + west * (46 + 22 * fbm(x * 0.016 + 3, z * 0.016, 5))
        + ost * (40 + 24 * fbm(x * 0.017 + 9, z * 0.017, 5))
    )
    y = y * (1 - 0.55 * nord) + nord * (TEMPEL[2] + 5 * ss(30, 90, np.abs(x)) * (1 + fbm(x * 0.03, z * 0.03, 4)))
    y = y + ss(-125, -200, z) * (16 + 14 * fbm(x * 0.02, z * 0.02 + 3, 5))
    t = np.hypot(x - TEMPEL[0], z - TEMPEL[1])
    y = y + (TEMPEL[2] - y) * ss(27, 15, t)
    b = np.hypot(x - BURG[0], (z - BURG[1]) * 1.05) + 4.5 * fbm(x * 0.05, z * 0.05, 4)
    k = ss(BURG[3] + 20, BURG[3] + 1, b) ** 0.8
    y = y + (BURG[2] + 0.8 * fbm(x * 0.1, z * 0.1, 3) - y) * k
    s = 4 * k * (1 - k)
    y = y + s * (
        6.5 * fbm(x * 0.085, z * 0.085, 6, 0.55, True) + 2.2 * np.sin(y * 0.75 + 2 * fbm(x * 0.06, z * 0.06, 3))
    )
    u = np.hypot(x - TURM[0], z - TURM[1]) + 2 * fbm(x * 0.09, z * 0.09, 3)
    y = y + (TURM[2] - y) * ss(TURM[3] + 13, TURM[3] - 3, u)
    return y, f


def fields(x, z):
    """Höhe und Masken (Erde, festgetreten, Glut)"""
    y, f = grob(x, z)
    d, d0, side = wege(x, z)
    wob = 0.7 * fbm(x * 0.35, z * 0.35, 4)
    nah = ss(13, 3, d)
    y = y * (1 - 0.0 * nah)
    # Vom Wind geformter Schnee: lange Wellen mit scharfer Kante, Buckel über Steinen und Büschen
    g = PT.query(np.stack([x.ravel(), z.ravel()], 1))[0].reshape(x.shape)
    a, b = 0.93 * x + 0.37 * z, -0.37 * x + 0.93 * z
    frei = (
        ss(1.4, 4.5, np.minimum(d, g + 0.6) + wob * 0.6)
        * ss(5.5, 9.0, np.min([np.hypot(x - h[1], z - h[2]) for h in HAEUSER], 0))
        * ss(19, 25, np.hypot(x - TEMPEL[0], z - TEMPEL[1]))
    )
    w = a * 0.36 + 1.3 * fbm(x * 0.09, z * 0.09, 4) + 0.25 * fbm(b * 0.5, a * 0.2, 3)
    w = w - np.floor(w)
    duene = np.where(w < 0.74, (w / 0.74) ** 1.7, 1 - ss(0, 1, (w - 0.74) / 0.26)) * ss(
        -0.35, 0.35, fbm(x * 0.055 + 4, z * 0.055, 4)
    )
    y = y + frei * (
        0.30 * duene
        + 0.46 * np.clip(fbm(x * 0.40 + 2, z * 0.40, 4, 0.5) - 0.08, 0, 1)
        + 0.10 * np.abs(fbm(a * 0.7, b * 2.2, 4))
    )
    rau = 1 - 0.85 * ss(7, 1.5, d + wob)
    y = (
        y
        + (1.15 * fbm(x * 0.075, z * 0.075, 5) + 0.38 * np.clip(fbm(x * 0.22 + 9, z * 0.22, 5, 0.55), -0.35, 1))
        * rau
        * ss(6, 20, np.hypot(x - TEMPEL[0], z - TEMPEL[1]) - 9)
        + 0.055 * fbm(x * 0.6, z * 0.6, 4)
    )
    for _, hx, hz, _ in HAEUSER:
        r = np.hypot(x - hx, z - hz)
        y = y + (grob(np.array([[float(hx)]]), np.array([[float(hz)]]))[0][0, 0] - y) * ss(8.8, 5.6, r)
    r = np.hypot(x - PLATZ[0], z - PLATZ[1])
    platz = ss(PLATZ[2] + 2.5, PLATZ[2] - 1.5, r + 1.5 * wob)
    y = y * (1 - 0.8 * platz) + 0.8 * platz * grob(x, z)[0]
    # Flussbett mit Böschung, dahinter leicht aufgeworfener Uferschnee
    u = np.abs(f) + 1.1 * fbm(x * 0.13, z * 0.13, 4)
    y = y + 0.35 * np.exp(-(((u - FLUSS_B - 3.4) / 1.3) ** 2))
    y = y + (EIS_Y - 1.0 - y) * ss(FLUSS_B + 3.0, FLUSS_B - 0.8, u) * (z > -400)
    # Brückenrampen
    bx = np.abs(x - BRUECKE[0])
    ramp = (
        ss(BRUECKE[2] + 9, BRUECKE[2] - 0.5, bx)
        * ss(BRUECKE[2] - 3.4, BRUECKE[2] - 1.6, bx)
        * ss(4.6, 2.3, np.abs(z - BRUECKE[1]))
    )
    y = y + (-0.12 - y) * ramp
    # Fahrspuren: zwei Rinnen, dazwischen Schnee
    spur = (
        np.exp(-(((np.abs(side + 0.25 * fbm(x * 0.12, z * 0.12, 3)) - 0.62) / 0.17) ** 2))
        * ss(3, 1.2, d0)
        * (d0 < 4)
        * (0.7 + 0.5 * fbm(x * 0.7, z * 0.7, 3))
    )
    y = y - 0.055 * spur - 0.05 * ss(2.1, 0.5, d + wob * 0.5)
    # Trampelpfade und unzählige alte Fußspuren
    tr = ss(0.95, 0.30, g + 0.35 * wob)
    y = y - 0.085 * tr
    tritt = np.maximum(tr, np.maximum(ss(2.7, 1.0, d + 0.6 * wob), 0.85 * platz))
    m = fbm(x * 2.1 + 7, z * 2.1, 3, 0.6)
    y = y - 0.034 * tritt * np.clip(m * 2.4, 0, 1) + 0.02 * tritt * np.clip(-m * 2, 0, 1)
    y = y + 0.016 * fbm(x * 2.7, z * 2.7, 4) + 0.0035 * fbm(x * 12, z * 12, 3)
    fl = fbm(x * 0.42 + 31, z * 0.42, 5)
    soil = np.maximum(
        0.75 * spur * ss(-0.25, 0.3, fl), 0.8 * ss(0.10, 0.48, fl) * np.maximum(ss(2.6, 0.5, d), 0.8 * platz)
    )
    soil = np.maximum(soil, 0.8 * ss(FLUSS_B + 0.8, FLUSS_B - 0.2, u))
    soil = np.maximum(soil, 0.85 * tr * ss(-0.05, 0.35, fbm(x * 0.9 + 3, z * 0.9, 4)))
    gras = frei * ss(0.42, 0.62, fbm(x * 0.16 + 40, z * 0.16, 5, 0.55) + 0.5 * (1 - duene) * 0)
    soil = np.maximum(soil, 0.75 * gras)
    feuer = np.hypot(x - PLATZ[0], z - PLATZ[1])
    melt = ss(1.6, 0.6, feuer + 0.45 * fbm(x * 1.6, z * 1.6, 5))
    soil = np.maximum(soil, melt)
    em = ss(0.48, 0.16, feuer + 0.12 * fbm(x * 6, z * 6, 3))
    y = y - 0.07 * melt
    pack = np.maximum(0.9 * ss(2.4, 0.7, d + 0.7 * fbm(x * 0.5, z * 0.5, 4)), 0.75 * platz)
    pack = np.maximum(pack, 0.45 * ss(20, 9, np.hypot(x - TEMPEL[0], z - TEMPEL[1]) + 3 * fbm(x * 0.2, z * 0.2, 4)))
    return y, soil, np.maximum(pack, 0.85 * tr), em
