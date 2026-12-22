"""Grauer Entwurf: alles als einfache Massen, nur für Umriss und Verhältnisse"""

import numpy as np

from held_form import Form
from sdf import V, rot
from .masse import MG, MS, PROF, R, SB, o_
from .satz import Satz
from .sprossen import GEWEIH_L, GEWEIH_R, pfeifen


def massen_leib(S):
    """Körper, Arme, Hände"""
    S.rumpf(PROF, 0.012, tag=2)
    for s in (-1, 1):
        x = V(s, 1, 1)
        S.kurve([R.A * x, R.E * x, R.W * x], [0.046, 0.037, 0.022], 0.01, tag=3, glatt=False)
        S.ell((R.W + R.d * 0.06) * x, (0.032, 0.05, 0.045), 0.01, tag=3)
        [
            S.kurve(
                [(R.W + R.d * 0.085 + V(0, 0, z)) * x, (R.W + R.d * 0.15 + V(0, 0, z * 1.1) - o_ * 0.02) * x],
                [0.009, 0.006],
                0.004,
                tag=3,
            )
            for z in (-0.03, -0.01, 0.01, 0.03)
        ]
        S.kurve([R.H * x, R.N * x, R.F * x], [0.075, 0.050, 0.032], 0.01, tag=3, glatt=False)
        S.kurve([R.F * x, R.T * x + V(0, 0, -0.06)], [0.03, 0.02], 0.02, tag=3)
    S.kurve([(0, 1.45, 0.05), (0, 1.55, 0.02), (0, 1.62, -0.03)], [0.075, 0.050, 0.046], 0.03, tag=3)


def massen_kopf(S):
    """Kopf, Maske, Schädel"""
    G = Satz(S, MG)
    G.E(0, 0.6, -0.5, 7.0, 10.0, 8.6, tag=1)
    G.E(0, -4.6, 2.2, 5.0, 5.4, 6.0, 2.0, tag=1)
    D = rot("x", -9)
    H = Satz(S, MS, D)
    H.E(0, 1.5, -2, 6.4, 4.6, 7.4, 1, tag=5)
    H.K([(0, 2, 3), (0, 1.6, 12), (0, 0.6, 21), (0, -0.4, 24)], [5.2, 3.6, 2.7, 2.2], 1.5, tag=5)
    H.K([(3.6, -0.5, 6), (6.8, -0.8, 0), (6, -0.5, -6)], [1.2, 1.1, 0.9], 0.6, tag=5)
    H.K([(-3.6, -0.5, 6), (-6.8, -0.8, 0), (-6, -0.5, -6)], [1.2, 1.1, 0.9], 0.6, tag=5)
    for L in (GEWEIH_L, GEWEIH_R):
        for p, r in L:
            Satz(S, MS).K(p, r, 0.8, tag=5)
    for a, b, r, v in pfeifen():
        Satz(S, MS).K([a, b], [r, r * 0.85], 0.1, tag=6, glatt=False)


def massen_haar(S):
    """Haar und Bart"""
    S.kurve(
        [(0, 1.60, -0.12), (0, 1.50, -0.165), (0, 1.34, -0.175), (0, 1.12, -0.165), (0.01, 0.96, -0.17)],
        [0.045, 0.058, 0.055, 0.038, 0.008],
        0.02,
        tag=4,
        flach=0.55,
        up=(0, 0, -1),
    )
    S.kurve(
        [(0, 1.72, 0.07), (0, 1.55, 0.15), (0, 1.35, 0.19), (0, 1.05, 0.20), (-0.02, 0.85, 0.21)],
        [0.07, 0.09, 0.10, 0.075, 0.02],
        0.02,
        tag=4,
        flach=0.45,
        up=(0, 0, 1),
    )


def massen_schultern(S):
    """linke Schulter: aufgebogene Dachtraufen; rechts: Wurzelstock mit abgebrochenen Ästen"""
    B = SB * V(-1, 1, 1)
    S.ell(B + V(0, 0.005, 0), (0.10, 0.10, 0.098), 0.01, tag=6)
    for p, r in (
        (
            [
                (-0.07, 1.565, 0.035),
                (-0.17, 1.605, 0.035),
                (-0.27, 1.620, 0.03),
                (-0.345, 1.665, 0.02),
                (-0.378, 1.735, 0.01),
            ],
            [0.07, 0.098, 0.092, 0.058, 0.004],
        ),
        (
            [
                (-0.12, 1.535, 0.035),
                (-0.23, 1.560, 0.035),
                (-0.33, 1.555, 0.03),
                (-0.41, 1.590, 0.02),
                (-0.448, 1.650, 0.01),
            ],
            [0.07, 0.108, 0.098, 0.060, 0.004],
        ),
        (
            [
                (-0.15, 1.49, 0.035),
                (-0.26, 1.500, 0.035),
                (-0.35, 1.475, 0.03),
                (-0.43, 1.490, 0.02),
                (-0.476, 1.540, 0.01),
            ],
            [0.07, 0.108, 0.096, 0.056, 0.004],
        ),
    ):
        S.kurve(p, r, 0.003, tag=6, flach=0.13, up=(-0.3, 1, 0), form=2.0)
    S.ell(SB + V(0.02, 0.035, 0.0), (0.115, 0.098, 0.115), 0.03, tag=7)
    S.ell(V(0.08, 1.545, 0.06), (0.09, 0.06, 0.10), 0.03, tag=7)
    for p, r in (
        (
            [(0.17, 1.52, 0.03), (0.24, 1.62, 0.05), (0.27, 1.73, 0.03), (0.335, 1.80, 0.02)],
            [0.050, 0.036, 0.026, 0.012],
        ),
        (
            [(0.24, 1.52, 0.0), (0.34, 1.60, -0.02), (0.40, 1.69, 0.0), (0.415, 1.77, 0.03)],
            [0.042, 0.030, 0.020, 0.010],
        ),
        ([(0.27, 1.62, 0.04), (0.23, 1.72, 0.10), (0.22, 1.80, 0.13)], [0.024, 0.018, 0.010]),
        ([(0.26, 1.47, 0.0), (0.37, 1.49, 0.02), (0.46, 1.55, 0.0), (0.52, 1.55, 0.02)], [0.040, 0.030, 0.018, 0.006]),
        ([(0.12, 1.54, 0.10), (0.16, 1.66, 0.16), (0.13, 1.74, 0.19)], [0.034, 0.024, 0.012]),
        (
            list(
                (
                    R.A + R.d * t + o_ * (0.045 + 0.01 * np.sin(t * 40)) + V(0, 0, 0.02 * np.cos(t * 30))
                    for t in (0, 0.1, 0.2, 0.3, 0.42, 0.55)
                )
            ),
            [0.05, 0.045, 0.038, 0.034, 0.026, 0.010],
        ),
    ):
        S.kurve(p, r, 0.02, tag=7)


def massen_roben(S):
    """Brust und Gürtel, Untergewand, Obergewand mit Schleppe, Umhangbahnen"""
    # Brust, Gürtel, Tasche
    S.rumpf([q for q in PROF if 1.17 < q[0] < 1.46], 0.030, tag=6, k=0.01)
    S.rumpf([q for q in PROF if 0.93 < q[0] < 1.12], 0.034, tag=6, k=0.01)
    # Roben: Untergewand, Obergewand mit Schleppe, Umhangbahnen
    S.kurve(
        [(0, 1.0, 0.0), (0, 0.75, 0.01), (0, 0.40, 0.035), (0, 0.06, 0.07)],
        [0.145, 0.20, 0.27, 0.33],
        0.02,
        tag=0,
        flach=0.86,
        up=(0, 0, 1),
        glatt=False,
    )
    S.kurve([(0, 0.6, 0.16), (0, 0.3, 0.27), (0, 0.05, 0.42)], [0.18, 0.25, 0.30], 0.06, tag=0, flach=0.5, up=(0, 0, 1))
    for i, x in enumerate(np.linspace(-0.30, 0.30, 6)):
        S.kurve(
            [
                (x * 0.7, 1.47, 0.13),
                (x * 0.95, 1.2, 0.20),
                (x * 1.15, 0.8, 0.27 + 0.02 * (i % 2)),
                (x * 1.35, 0.22 + 0.12 * ((i * 7) % 3), 0.38),
            ],
            [0.045, 0.055, 0.058, 0.012],
            0.01,
            tag=0,
            flach=0.18,
            up=(x, 0, 1),
        )
    for s in (-1, 1):
        x = V(s, 1, 1)
        q = (R.E + R.d * 0.06) * x
        S.kurve(
            [q, q + V(s * 0.0, -0.16, 0.03), q + V(-s * 0.02, -0.38, 0.05)],
            [0.06, 0.085, 0.02],
            0.01,
            tag=0,
            flach=0.35,
            up=(0, 0, 1),
        )


def entwurf():
    """Alles als einfache Massen, nur für Umriss und Verhältnisse. Marken = Farben der Vorschau"""
    S = Form(False)
    massen_leib(S)
    massen_kopf(S)
    massen_haar(S)
    massen_schultern(S)
    massen_roben(S)
    S.ebene((0, 0.004, 0), (0, -1, 0))
    return S
