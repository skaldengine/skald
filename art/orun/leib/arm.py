"""Arm und rechte Hand am Schaft"""

import numpy as np

from held_form import Form
from sdf import V
from ..form import R, o_
from ..kopf import Umbau
from .haut import MH, Ph, ader, auf, haut, nagel


def _arm(S, unten=0.0, dick=1.0):
    """Oberarm bis Handgelenk: Haut über Knochen und Sehnen"""
    A, E, W = R.A, R.E, R.W
    q = lambda h: E + (W - E) * h
    v = V(0, 0, -1)
    X = lambda h, w, r: q(h) + (o_ * np.cos(np.radians(w)) + v * np.sin(np.radians(w))) * r
    S.kurve(
        [A + R.d * 0.03, A + R.d * 0.12, A + R.d * 0.22, E],
        np.array([0.040, 0.036, 0.030, 0.027]) * dick,
        0.01,
        glatt=False,
    )
    S.kurve(
        [A + R.d * 0.08 + v * 0.014, A + R.d * 0.16 + v * 0.021, A + R.d * 0.27 + v * 0.012],
        np.array([0.014, 0.021, 0.010]) * dick,
        0.018,
    )
    S.kurve(
        [A + R.d * 0.06 - v * 0.012, A + R.d * 0.17 - v * 0.016, E - v * 0.010 + o_ * 0.008],
        np.array([0.016, 0.018, 0.009]) * dick,
        0.016,
    )
    S.ell(E + o_ * 0.012 - v * 0.006, (0.019, 0.021, 0.019), 0.016)
    S.ell(E - o_ * 0.012 - v * 0.016, (0.012,) * 3, 0.014)  # Ellbogenhöcker
    S.kurve([q(0), q(0.18), q(0.42), q(0.72), q(1)], np.array([0.027, 0.031, 0.026, 0.0195, 0.0185]) * dick, 0.012)
    for w, r0, r1, a, b, rr in (
        (20, 0.020, 0.016, 0.02, 0.62, 0.0125),
        (68, 0.021, 0.014, 0.0, 0.55, 0.0135),
        (115, 0.019, 0.013, 0.05, 0.60, 0.0115),
        (-35, 0.020, 0.014, 0.05, 0.66, 0.0110),
        (-95, 0.018, 0.013, 0.04, 0.7, 0.0105),
        (180, 0.017, 0.012, 0.05, 0.75, 0.0095),
    ):
        S.kurve(
            [
                X(a, w, r0 * 0.8),
                X(a + 0.14, w, r0),
                X((a + b) / 2, w - 4, (r0 + r1) / 2),
                X(b, w - 8, r1 * 0.85),
                X(0.96, w - 10, 0.0125),
            ],
            [rr * 0.6, rr, rr * 0.85, rr * 0.42, 0.0026],
            0.0075,
        )
    for w, r in ((168, 0.0190), (192, 0.0192), (178, 0.0180)):
        S.kurve(
            [X(0.55, w, 0.017), X(0.8, w, r - 0.002), X(1.02, w * 0.98, r - 0.002)], [0.003, 0.0030, 0.0026], 0.003
        )  # Beugesehnen
    S.ell(X(0.975, -70, 0.0145), (0.0105,) * 3, 0.010)
    S.ell(X(0.96, 80, 0.014), (0.0095,) * 3, 0.010)
    g = np.random.RandomState(5)  # Adern
    for w0, dw, a, b in (
        (40, 70, 0.12, 0.98),
        (100, -55, 0.3, 0.97),
        (-10, 60, 0.4, 0.97),
        (150, 25, 0.2, 0.9),
        (70, -30, 0.05, 0.7),
    ):
        t = np.linspace(a, b, 14)
        w = w0 + dw * (t - a) / (b - a) + 14 * np.sin(t * 17 + w0)
        P_ = np.array([X(h, x, 0.06) for h, x in zip(t, w)])
        Z_ = np.array([q(h) for h in t])
        D = Z_ - P_
        D /= np.linalg.norm(D, axis=1)[:, None]
        ader(S, P_, D, 0.00185 * g.uniform(0.8, 1.2), 0.058)


def _handruecken(S, offen):
    FZ = (-0.0325, -0.0112, 0.0100, 0.0300)
    S.kurve([Ph(-0.02, 0, 0), Ph(0.012, 0.001, 0)], [0.0185, 0.0195], 0.012)
    S.quader(Ph(0.044, 0.0005, -0.001), (0.042, 0.0092, 0.0345), 0.0088, 0.014, MH)
    for i, z in enumerate(FZ):
        S.kurve(
            [Ph(0.004, 0.004, z * 0.42), Ph(0.04, 0.0085, z * 0.80), Ph(0.0805, 0.0105, z)],
            [0.0068, 0.0062, 0.0078],
            0.0075,
        )
        S.ell(Ph(0.0815, 0.0135, z), (0.0088, 0.0084, 0.0086), 0.0075)
    for i, z in enumerate(FZ):
        S.kurve(
            [
                Ph(-0.012, 0.0165, z * 0.20),
                Ph(0.022, 0.0185, z * 0.55),
                Ph(0.058, 0.0185, z * 0.90),
                Ph(0.079, 0.0215, z),
            ],
            [0.0021, 0.0023, 0.0021, 0.0014],
            0.0032,
        )
    S.ell(Ph(0.020, -0.007, 0.020), (0.024, 0.010, 0.014), 0.012)
    S.ell(Ph(0.024, -0.008, -0.020), (0.026, 0.0125, 0.016), 0.012, MH)
    for a, b in ((-0.026, 0.014), (0.004, -0.010), (0.022, 0.006)):
        t = np.linspace(0, 1, 9)
        w = np.array(
            [Ph(-0.01 + 0.082 * x, 0.08, a + b * np.sin(x * 4.5 + a * 90) + 0.004 * np.sin(x * 13)) for x in t]
        )
        ader(S, w, -o_, 0.0017)
    return FZ


def hand_r():
    """Rechte Hand, um den Schaft geschlossen. Marken: 0 Haut, 1 Nagel"""
    S = Form(False)
    _arm(S)
    FZ = _handruecken(S, False)
    G = 0.85
    S.auf()
    for i, z in enumerate(FZ):
        s = (0.98, 1.05, 1.0, 0.86)[i]
        r = 0.0074 * s
        a = 0.0238 + 0.0022 * (i in (1, 2))
        Q = [
            (0.0815, 0.0115, z),
            (0.088 + a * 1.10, -0.016 + a * 0.55, z * 1.04),
            (0.088 + a * 0.80, -0.020 - a * 0.92, z * 1.02),
            (0.088 - a * 0.45, -0.020 - a * 1.12, z * 0.98),
        ]
        Q = [np.array(Ph(*auf(q, G))) for q in Q]
        S.kurve(Q, [r * 1.12, r * 1.02, r * 0.92, r * 0.76], 0.0006, glatt=False)
        for q, f in zip(Q[1:3], (1.16, 1.08)):
            S.ell(q, (r * f,) * 3, 0.005)
        for q in Q[1:3]:
            m = (Q[0] + Q[3]) / 2
            d = q - m
            d /= np.linalg.norm(d)
            [
                S.kurve(
                    [
                        q + d * r * 1.05 - V(0, 0, r * 0.7) + np.cross(d, V(0, 0, 1)) * x,
                        q + d * r * 1.25 + np.cross(d, V(0, 0, 1)) * x,
                        q + d * r * 1.05 + V(0, 0, r * 0.7) + np.cross(d, V(0, 0, 1)) * x,
                    ],
                    0.0006,
                    amp=-0.0007 * -1,
                    breit=0.0007,
                )
                for x in (-0.0032, 0, 0.0032)
            ]
        nagel(S, Q[2], Q[3], (Q[3] - np.array(Ph(*auf((0.088, -0.020, z), G)))), r * 0.80, 0.024 * s, kr=-0.18)
    S.zu(0.0045)
    T = [Ph(0.006, -0.004, -0.024), Ph(0.040, -0.016, -0.046), Ph(0.068, -0.034, -0.048), Ph(0.092, -0.046, -0.033)]
    S.kurve(T, [0.0125, 0.0098, 0.0088, 0.0070], 0.009, glatt=False)
    S.ell(T[1], (0.0112,) * 3, 0.005)
    S.ell(T[2], (0.0102,) * 3, 0.004)
    nagel(S, T[2], T[3], -o_ - V(0, 0, 0.4), 0.0068, 0.022, kr=0.1)
    return Umbau(S, haut(1))
