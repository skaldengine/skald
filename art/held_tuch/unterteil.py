"""Hose, Wollrock und Schurz"""

import numpy as np

from held_form import Form, nz
from held_ruestung import PROF, R
from sdf import V, st
from .simulation import sim


def hose():
    n, m = 120, 130
    w, v = np.meshgrid(np.arange(n) / n * 2 * np.pi, np.linspace(0, 1, m), indexing="ij")
    w = w.ravel()
    v = v.ravel()
    a, b = R.H + V(-0.004, 0.0, 0), V(R.N[0], 0.455, 0)
    c_ = a + (b - a) * v[:, None]
    r = np.interp(v, [0, 0.2, 0.6, 0.85, 1], [0.100, 0.108, 0.100, 0.090, 0.064])
    P = c_ + np.stack([np.cos(w) * r, 0 * w, np.sin(w) * r], 1)
    q = np.stack([np.cos(w) * 1.2, np.sin(w) * 1.2, v * 4], 1)
    f = np.sin(v * 2 * np.pi * 7 + 1.5 * np.sin(w * 1 + 1.1) + 1.8 * nz(q, 1, 2, s=2))
    hub = 0.013 * st(0, 0.08, v) * st(1, 0.95, v) * (0.35 + 0.95 * st(0.45, 0.9, v) + 0.35 * nz(q, 1.3, 2, s=6))
    P += np.stack([np.cos(w), 0 * w, np.sin(w)], 1) * (f * hub)[:, None]
    S = np.stack([np.cos(w) * r * 1.18, -v * 0.475 * 1.34, np.sin(w) * r * 1.18], 1)
    K = Form(False)
    K.kurve([R.H + V(0, 0.02, 0), R.N, R.F], [0.090, 0.064, 0.050], glatt=False)
    K.ebene((0.006, 0, 0), (-1, 0, 0))
    return sim(
        "hose",
        P,
        S,
        ((v < 0.001) | (v > 0.999)) * 1.0,
        (n, m),
        (K, (0.0, 0.3, -0.12), (0.22, 1.0, 0.12), 0.008),
        110,
        10,
        0.20,
        70,
        0.8,
        zu=True,
    )


def rock():
    """Wollrock unter den Beintaschen: rundum in tiefe Falten gelegt"""
    n, m = 300, 90
    u, v = np.meshgrid(np.arange(n) / n, np.linspace(0, 1, m), indexing="ij")
    u = u.ravel()
    v = v.ravel()
    th = u * 2 * np.pi
    L = 0.56
    k = 23
    f = np.cos(th * k + 1.2 * np.sin(th * 3))
    r = 0.150 + 0.055 * v
    am = 0.016 + 0.018 * v
    P = np.stack([np.sin(th) * (r + am * f) * 1.04, 0.985 - L * 0.97 * v, -np.cos(th) * (r + am * f) * 0.86 + 0.004], 1)
    weit = (1.75 + 1.25 * v) / (2 * np.pi)
    S = np.stack([np.sin(th) * weit, -L * v, np.cos(th) * weit], 1)
    K = Form()
    K.rumpf(PROF, 0.004)
    K.kurve([R.H + V(0.005, -0.02, 0), R.N], [0.112, 0.098], 0.05)
    K.kurve([R.N, R.F], [0.096, 0.072], 0.03)
    return sim(
        "rock",
        P,
        S,
        (v < 1e-6) * 1.0,
        (n, m),
        (K, (-0.26, 0.05, -0.20), (0.26, 1.2, 0.20), 0.010),
        110,
        10,
        0.25,
        80,
        1.2,
        zu=True,
    )


def schurz():
    """Brokatbahn vorn"""
    n, m = 60, 150
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(0, 1, m), indexing="ij")
    u = u.ravel()
    v = v.ravel()
    L = 0.60
    b = 0.076 + 0.034 * v
    S = np.stack([u * b * 0.96, -v * L, 0 * u], 1)
    P = np.stack(
        [
            u * b * 0.96,
            0.985 - v * L * 0.985,
            -0.185
            - 0.055 * v
            + 0.028 * u * u
            + (0.007 * np.sin(u * 6 + v * 3) + 0.004 * np.sin(u * 11 - v * 4 + 1)) * (0.25 + v),
        ],
        1,
    )
    K = Form()
    K.rumpf(PROF, 0.034)
    K.kurve(
        [(0, 0.99, 0), (0, 0.80, 0), (0, 0.55, 0), (0, 0.38, 0)],
        [0.165, 0.195, 0.215, 0.215],
        0.04,
        flach=0.86,
        sp=False,
        up=(0, 0, 1),
    )
    return sim(
        "schurz",
        P,
        S,
        (v < 1e-6) * 1.0,
        (n, m),
        (K, (-0.3, 0.3, -0.28), (0.3, 1.2, 0.2), 0.010),
        4,
        9,
        0.20,
        120,
        14,
        selbst=False,
    )
