"""Leib, Arm und Bein als Abstandsfunktion"""

import numpy as np
from scipy.interpolate import PchipInterpolator

import sdf as S
from .skelett import BAL, ELL, F, FER, HAND, HUE, KNI, PI, SCH, V, ZEHEN, gl, ss

ZS = [-0.6, 0, 1.2, 2.5, 3.5, 4.4, 5.3, 6.3, 7.2, 8.0, 9.0, 10.5, 12.5, 14.3, 15.5, 16.2]
BR, OB, UN = (
    PchipInterpolator(ZS, a)
    for a in (
        [0.36, 0.38, 0.37, 0.46, 0.70, 0.98, 1.06, 0.92, 0.80, 0.70, 0.53, 0.39, 0.245, 0.13, 0.05, 0.01],
        [0.36, 0.40, 0.42, 0.52, 0.70, 0.86, 0.92, 0.82, 0.76, 0.68, 0.54, 0.40, 0.25, 0.135, 0.05, 0.01],
        [0.34, 0.36, 0.44, 0.62, 0.92, 1.22, 1.32, 1.08, 0.82, 0.66, 0.50, 0.37, 0.235, 0.125, 0.05, 0.01],
    )
)


def radius(z, phi):
    w, o, u = BR(z), OB(z), UN(z)
    s, c = np.sin(phi), np.cos(phi)
    k = np.where(c > 0, o, u)
    n = 2.2
    r = (np.abs(s / w) ** n + np.abs(c / k) ** n) ** (-1 / n)
    a = np.abs(phi)
    # Flugmuskel mit Kiel, Schulterblatt, Flanke eingezogen, Keule, Rückgrat, Rippenbogen, Halssehnen
    r = r * (
        1
        + 0.12 * gl(z, 5.0, 1.0) * gl(a, 2.35, 0.45)
        - 0.07 * gl(z, 5.0, 1.2) * gl(a, PI, 0.16)
        + 0.13 * gl(z, 4.7, 0.75) * gl(a, 0.75, 0.35)
        - 0.09 * gl(z, 6.7, 0.45) * gl(a, 1.9, 0.5)
        + 0.14 * gl(z, 7.7, 0.55) * gl(a, 1.5, 0.5)
        + 0.07 * gl(a, 0, 0.15)
        - 0.05 * gl(a, 0.42, 0.18)
    )
    return r * (
        1
        + 0.022 * np.sin((z + 0.5 * a) * 2 * PI / 0.44) * ss(4.9, 5.4, z) * ss(6.8, 6.3, z) * gl(a, 1.6, 0.5)
        + 0.05 * gl(np.abs(a - 1.9), 0, 0.16) * ss(3.6, 2.6, z) * ss(0.2, 1.0, z)
        - 0.04 * gl(np.abs(a - 1.45), 0, 0.14) * ss(3.6, 2.6, z)
    )


def d_leib(p):
    r = np.sqrt(p[:, 0] ** 2 + p[:, 1] ** 2)
    phi = np.arctan2(p[:, 0], p[:, 1])
    z = np.clip(p[:, 2], -0.55, 15.9)
    d = (r - radius(z, phi)) * 0.82
    return np.maximum(d, np.maximum(-0.5 - p[:, 2], p[:, 2] - 15.8)).astype(F)


def d_arm(q):
    a = S.limb(
        q,
        SCH + V(-0.35, -0.1, 0),
        ELL,
        [(0, 0.50), (0.18, 0.46), (0.42, 0.36), (0.75, 0.235), (1, 0.22)],
        ((0, 1, 0), 0.82),
    )
    b = S.limb(q, ELL, HAND, [(0, 0.215), (0.16, 0.245), (0.45, 0.19), (0.8, 0.135), (1, 0.155)], ((0, 1, 0), 0.85))
    d = S.smin(a, b, 0.16)
    d = S.smin(d, S.ball(q, ELL + V(0, -0.02, 0.10), 0.15), 0.10)
    return S.smin(d, S.ell(q, HAND, (0.17, 0.13, 0.22)), 0.08)


def d_bein(q):
    a = S.limb(q, HUE, KNI, [(0, 0.62), (0.3, 0.56), (0.65, 0.36), (1, 0.23)], ((1, 0, 0), 0.72))
    b = S.limb(q, KNI, FER, [(0, 0.23), (0.25, 0.27), (0.6, 0.17), (1, 0.125)])
    c = S.limb(q, FER, BAL, [(0, 0.14), (0.5, 0.12), (1, 0.15)])
    d = S.smin(S.smin(a, b, 0.14), c, 0.08)
    for zx, zz, l in ZEHEN:
        e = BAL + V(zx, -0.16, zz) * V(l, 1, l)
        m = (BAL + e) / 2 + V(0, 0.09, 0)
        d = S.smin(d, S.poly(q, [BAL, m, e], [0.13, 0.105, 0.085]), 0.06)
    return d


def koerper(p):
    q = p * V(1, 1, 1)
    q[:, 0] = np.abs(q[:, 0])
    d = d_leib(p)
    d = S.smin(d, d_bein(q), 0.22)
    d = S.smin(d, d_arm(q), 0.26)
    # Falten an der Kehle
    fa = S.noise(p * V(0.6, 0.6, 2.6), 1.6, 3, 0.55, 3)
    return d + 0.022 * fa * ss(4.2, 3.0, p[:, 2]) * ss(0.2, -0.3, p[:, 1]) - 0.02 * S.noise(p, 1.5, 3, 0.5, 9)
