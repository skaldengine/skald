"""Umhang, Stola und Ärmel"""

import numpy as np

from held_form import Form, nz
from sdf import V, st
from ..form import PROF, R, o_
from .koerper import koerper, netzkasten, raster
from .simulation import sim


def umhang():
    """Seidener Umhang, lang, oben gerafft"""
    n, m = 190, 180
    u, v = raster(n, m, False)
    L = 1.44
    b = 0.34 + 0.42 * v
    S = np.stack([u * b, 0 * u, v * L + 0.08 * u * u * v], 1)
    th = u * 1.42 + 0.06
    w = np.pi * (8 * u + 1.1 * np.sin(u * 2.3 + 1.7) + 0.45 * np.sin(u * 7.1 + 1))
    hub = 0.55 + 0.45 * np.sin(u * 5.3 + 2) * np.sin(u * 10.7)
    oben = np.sin(w) * 0.018 * hub
    r = np.stack(
        [np.sin(th) * 0.176, 1.478 - 0.020 * u * u - 0.010 * np.sin(w * 0.5) ** 2, 0.046 + np.cos(th) * 0.122], 1
    )
    d = np.stack([np.sin(th), 0 * u, np.cos(th)], 1)
    P = r + d * (oben + 0.03 * st(0, 0.15, v) + v * (0.20 + 0.05 * np.abs(u) + 0.05 * np.sin(u * 3 + 1)))[:, None]
    P[:, 1] -= v * L * 0.95
    P += (
        d
        * (
            np.sin(w * 0.72 + 1.3 * np.sin(u * 9) + v * 1.5) * 0.034 * st(0.0, 0.4, v) * hub
            + 0.016 * nz(np.stack([u * 3, v * 3, 0 * u], 1), 1, 2, s=3)
        )[:, None]
    )
    K = koerper(beine=False)
    K.kurve(
        [(0, 1.0, 0.02), (0, 0.6, 0.05), (0, 0.1, 0.12)], [0.17, 0.24, 0.32], 0.05, flach=0.86, sp=False, up=(0, 0, 1)
    )
    return sim(
        "umhang", P, S, (v < 1e-6) * 1.0, (n, m), (K, *netzkasten(0.42, 1.58), 0.012), 150, 10, 0.18, 90, 1.4, nach=14
    )


def stola():
    """Bemalte Bahn vor dem Leib"""
    n, m = 64, 180
    u, v = raster(n, m, False)
    L = 0.90
    b = 0.078 + 0.020 * v
    S = np.stack([u * b, -v * L, 0 * u], 1)
    P = np.stack(
        [
            u * b * 0.97,
            1.030 - v * L * 0.985,
            -0.150
            - 0.150 * v
            + 0.03 * u * u
            + (0.007 * np.sin(u * 6 + v * 3) + 0.004 * np.sin(u * 11 - v * 4 + 1)) * (0.25 + v),
        ],
        1,
    )
    K = Form()
    K.rumpf(PROF, 0.020)
    K.kurve(
        [(0, 1.03, 0), (0, 0.80, 0), (0, 0.45, 0), (0, 0.02, 0)],
        [0.145, 0.185, 0.235, 0.285],
        0.04,
        flach=0.92,
        sp=False,
        up=(0, 0, 1),
    )
    return sim(
        "stola", P, S, (v < 1e-6) * 1.0, (n, m), (K, *netzkasten(0.4, 1.2), 0.010), 40, 9, 0.20, 120, 9, selbst=False
    )


def aermel():
    """Weiter hängender Ärmel (rechts gebaut, wird gespiegelt), endet am halben Unterarm"""
    n, m = 150, 130
    u, v = raster(n, m, True)
    w = u * 2 * np.pi
    A, E, H = R.A - R.d * 0.005, R.E, R.E + (R.W - R.E) * 0.50
    l1 = np.linalg.norm(E - A)
    l2 = np.linalg.norm(H - E)
    s = v * (l1 + l2)
    c_ = np.where(s[:, None] < l1, A + R.d * s[:, None], E + R.d * (s - l1)[:, None])
    r = np.interp(v, [0, 0.1, 0.4, 0.7, 1], [0.062, 0.070, 0.082, 0.115, 0.165])
    D = np.cos(w)[:, None] * o_ + np.sin(w)[:, None] * V(0, 0, -1)
    f = np.cos(w * 9 + 1.3 * np.sin(w * 2) + v * 2)
    P = c_ + D * (r * (1 - 0.10 * (np.cos(w) > 0.3)) + f * (0.004 + 0.016 * v))[:, None]
    wt = r * 1.22
    S = np.stack([np.cos(w) * wt, v * (l1 + l2) * 1.16, np.sin(w) * wt], 1)
    K = Form(False)
    K.kurve([R.A - R.d * 0.05, R.A + R.d * 0.12, R.E, R.W], [0.054, 0.046, 0.043, 0.034], glatt=False)
    return sim(
        "aermel",
        P,
        S,
        (v < 0.001) * 1.0,
        (n, m),
        (K, (0.10, 0.85, -0.08), (0.62, 1.56, 0.12), 0.008),
        110,
        10,
        0.16,
        70,
        0.8,
        zu=True,
    )
