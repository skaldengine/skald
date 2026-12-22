"""Linke Schulter: drei geschobene Tempeldächer"""

import numpy as np

from held_form import Form, nz
from sdf import V
from ..form import SB
from ..kopf import Umbau

# ---------------------------------------------------------------- linke Schulter (rechts gebaut, wird gespiegelt)
TR = [
    (0.066, 1.562, 0.165, 0.072, 0.100),
    (0.098, 1.534, 0.200, 0.088, 0.122),
    (0.132, 1.498, 0.215, 0.100, 0.140),
]  # Ansatz x, y, Länge, halbe Breite innen und außen


def dach(j, a, t):
    """Punkt auf der Dachfläche j: a quer −1..1, t vom First 0 bis zur Traufe 1. Die Traufe schwingt auf, die
    Ecken höher"""
    x0, y0, L, w0, w1 = TR[j]
    a, t = np.broadcast_arrays(np.asarray(a, float), np.maximum(np.asarray(t, float), 0))
    up = np.clip((t - 0.45) / 0.55, 0, 1) ** 2
    return np.stack(
        [
            x0 + L * t * (1 + 0.06 * np.abs(a) ** 3),
            y0 - 0.020 * t - 0.095 * t * t + 0.066 * up + 0.034 * np.abs(a) ** 3 * t**1.6 - 0.046 * a * a * (1 - t),
            0.038 + a * (w0 + (w1 - w0) * t),
        ],
        -1,
    )


def dach_n(j, a, t):
    e = 1e-3
    n = np.cross(dach(j, a + e, t) - dach(j, a - e, t), dach(j, a, t + e) - dach(j, a, t - e))
    n /= np.linalg.norm(n, axis=-1)[..., None]
    return n * np.sign(n[..., 1:2] + 1e-9)


def traufen():
    """Drei geschobene Tempeldächer mit Ziegelreihen. Marken: 2 Bronze, 1 Gold, 5 Jade"""
    S = Form(False)
    g = np.random.RandomState(6)
    t = np.linspace(0, 1, 9)
    for j in range(3):
        n = 11 + j * 2
        A = np.linspace(-0.94, 0.94, n)
        br = (TR[j][3] + TR[j][4]) / n
        for a in np.linspace(-0.97, 0.97, n + 4):
            P = dach(j, a, t) - dach_n(j, a, t) * 0.0030
            S.kurve(
                P,
                br * np.linspace(0.56, 0.82, 9),
                0.002,
                up=dach_n(j, a, 0.5),
                flach=0.17,
                form=2.4,
                tag=2,
                glatt=False,
            )
        for a in A:
            tt = np.linspace(0.03, 1.0, 9)
            P = dach(j, a, tt) + dach_n(j, a, tt) * (0.0022 + g.normal(0, 0.0004))
            r = br * 0.25
            S.kurve(P, [r * 0.9] + [r] * 8, 0.0008, tag=2)
            for q in np.arange(0.14, 0.97, 0.125):
                p, m = dach(j, a, q), dach_n(j, a, q)
                d = dach(j, a, q + 0.01) - p
                S.ring(p + m * 0.0022, d, r * 0.98, 0.0011, 0.0006, tag=2)
            p = dach(j, a, 1.005)
            d = dach(j, a, 1.0) - dach(j, a, 0.97)
            d /= np.linalg.norm(d)
            p = p + dach_n(j, a, 1.0) * 0.0022
            S.zyl(p, d, r * 1.35, 0.0030, 0.0010, 0.0004, tag=1)
            S.ell(p + d * 0.0030, (r * 0.6,) * 3, 0.0008, tag=1)
        for a in (A[1:] + A[:-1]) / 2:
            p = dach(j, a, 0.995)
            m = dach_n(j, a, 1.0)
            S.ell(p - m * 0.0065, (0.0030, 0.0085, br * 0.27), 0.0015, tag=1)
        # First und Gratbalken mit aufgebogenen Enden
        a = np.linspace(-1, 1, 15)
        S.kurve(dach(j, a, 0.02) + dach_n(j, a, 0.02) * 0.004, 0.0085, 0.002, tag=2, form=2.8)
        S.kurve(dach(j, a, 0.02) + dach_n(j, a, 0.02) * 0.0125, 0.0038, 0.001, tag=1)
        for s in (-1, 1):
            q = dach(j, s * 1.0, np.linspace(0, 1, 9)) + V(0, 0.0035, 0)
            d = q[-1] - q[-2]
            d /= np.linalg.norm(d)
            z = q[-1]
            Q = np.r_[
                q,
                [
                    z + d * 0.010 + V(0, 0.004, s * 0.002),
                    z + d * 0.018 + V(0, 0.013, s * 0.003),
                    z + d * 0.017 + V(0, 0.023, s * 0.003),
                    z + d * 0.009 + V(0, 0.028, s * 0.002),
                ],
            ]
            S.kurve(Q, np.r_[np.full(9, 0.0068), 0.0064, 0.0056, 0.0040, 0.0010], 0.0015, tag=1, form=2.6, n=60)
            S.ell(z + d * 0.010 + V(0, 0.010, s * 0.010), (0.0065,) * 3, 0.001, tag=5)
            S.ring(z + d * 0.006 - V(0, 0.010, 0), (0, 0, 1), 0.0062, 0.0014, 0.0008, tag=1)
        S.ell(dach(j, 0, 0.06) + V(-0.005, 0.020, 0), (0.012, 0.013, 0.012), 0.002, tag=5) if j == 0 else None
    # Tragende Schale darunter
    S.auf()
    S.ell(SB + V(-0.004, -0.012, 0.0), (0.094, 0.068, 0.096), tag=2)
    S.auf()
    S.ell(SB + V(-0.004, -0.008, 0), (0.089, 0.063, 0.091))
    S.zu(0, 1)
    S.ebene(SB - V(0, 0.045, 0), (0.2, -1, 0), 0.003)
    S.zu(0.002)
    c = SB + V(-0.004, -0.012, 0)  # Kuppel: Reifen, Rippen, Jadeknauf
    for q, d, m in ((0.50, 0.0030, 1), (0.72, 0.0022, 2), (0.90, 0.0028, 1)):
        S.ring(c + V(0, 0.068 * q, 0), (0, 1, 0), 0.095 * np.sqrt(1 - q * q), d, 0.0012, tag=m)
    for a in np.linspace(0, 2 * np.pi, 15)[:-1]:
        q = np.radians(np.linspace(28, 66, 6))
        S.kurve(
            c + np.stack([0.095 * np.cos(q) * np.cos(a), 0.069 * np.sin(q), 0.096 * np.cos(q) * np.sin(a)], 1),
            [0.0030, 0.0034, 0.0032, 0.0030, 0.0026, 0.0020],
            0.0012,
            tag=2,
        )
    S.ell(c + V(0, 0.070, 0), (0.017, 0.010, 0.017), 0.002, tag=5)
    S.ring(c + V(0, 0.068, 0), (0, 1, 0), 0.0185, 0.0026, 0.001, tag=1)
    S.rauh(0.0007, 26, 3, 3)
    S.rauh(0.0003, 90, 2, 4)
    return Umbau(
        S,
        lambda p: 0.0006 * np.clip(nz(p, 70, 3, s=9) - 0.2, 0, 1),
        m=lambda p, m: np.where((m == 2) & (nz(p, 18, 4, 0.6, 3) > 0.30), 6, m),
    )
