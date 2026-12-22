"""Zweite Stufe: Oberkörper mit aufgerissener Brust"""

import numpy as np

from held_form import Form, nz
from sdf import V, st
from ..form import PROF, R
from ..kopf import Umbau
from .riss import Riss


def rippen(S, tag=0, r=(0.0050, 0.0062, 0.0058, 0.0050), k=0.006, off=0.0, offen=None):
    """Rippenbögen auf der Rumpffläche: hinten hoch, vorn tief. offen(th, y) → 0..1 lässt sie weg"""
    p = np.array(PROF)

    def f(th, y, o):
        a, b, z = [np.interp(y, p[:, 0], p[:, q]) + (o if q < 3 else 0) for q in (1, 2, 3)]
        s, c_ = np.sin(th), np.cos(th)
        kk = (np.abs(s) ** 2.3 + np.abs(c_) ** 2.3) ** (-1 / 2.3)
        return np.stack([s * kk * a, y, -c_ * kk * b + z], -1)

    for i in range(9):
        for s in (-1, 1):
            t = np.linspace(0, 1, 26)
            y0 = 1.445 - 0.0265 * i
            th = np.pi * (1 - t * 0.93) * 1.0
            y = (
                y0
                - 0.055 * np.sin(np.clip(t * 1.15, 0, 1) * np.pi * 0.5)
                - 0.012 * i * t
                + 0.030 * st(0.72, 1, t) * (i > 3)
            )
            th = np.maximum(th, 0.10 + 0.05 * max(i - 4, 0))
            q = f(th * s, y, off)
            if offen is not None:
                yield i, s, q, th * s, y
                continue
            S.kurve(q, np.interp(t, np.linspace(0, 1, 4), r), k, tag=tag)


RISS_M = V(0.030, 1.315, -0.075)  # Mitte der aufgerissenen Brust


def ausgezehrt(S, g):
    """Schlüsselbeine, Sehnen, Wirbel und Rippen unter der Haut"""
    for s in (-1, 1):
        x = V(s, 1, 1)
        S.kurve([R.A * x - V(0.03 * s, 0, 0), R.A * x + R.d * x * 0.05], [0.060, 0.046], 0.05, glatt=False)
        S.kurve(
            [
                V(0.014 * s, 1.462, -0.030),
                V(0.07 * s, 1.476, -0.036),
                V(0.13 * s, 1.497, -0.004),
                V(0.172 * s, 1.502, 0.030),
            ],
            [0.0085, 0.0068, 0.0066, 0.0085],
            0.012,
        )
        S.kurve(
            [V(0.05 * s, 1.46, 0.13), V(0.085 * s, 1.40, 0.155), V(0.075 * s, 1.31, 0.150)],
            [0.012, 0.016, 0.008],
            0.018,
        )
        S.kurve(
            [V(0.05 * s, 1.445, 0.135), V(0.12 * s, 1.475, 0.110), V(0.172 * s, 1.497, 0.055)],
            [0.008, 0.009, 0.010],
            0.014,
        )
        S.kurve(
            [V(0.045 * s, 1.435, -0.058), V(0.10 * s, 1.42, -0.056), V(0.160 * s, 1.45, -0.012)],
            [0.008, 0.012, 0.014],
            0.034,
        )
        S.kurve(
            [V(0.03 * s, 1.02, 0.085), V(0.035 * s, 1.14, 0.080), V(0.045 * s, 1.28, 0.135)],
            [0.018, 0.016, 0.010],
            0.02,
        )
        S.kurve([V(0.10 * s, 1.02, -0.030), V(0.055 * s, 0.95, -0.075)], [0.010, 0.008], 0.016)
    for i in range(17):
        y = 1.50 - 0.032 * i
        z = np.interp(y, [q[0] for q in PROF], [q[2] + q[3] for q in PROF])
        S.ell((0, y, z - 0.004), (0.0095, 0.0095, 0.013), 0.012)
    [
        S.kurve(q, np.array([0.0040, 0.0058, 0.0054, 0.0036]) * g.uniform(0.85, 1.12), 0.010)
        for i, s, q, th, y in rippen(S, off=-0.0088, offen=1)
    ]
    S.kurve([(0, 1.45, -0.048), (0, 1.36, -0.066), (0, 1.27, -0.066)], [0.010, 0.012, 0.006], 0.018)
    [
        S.kurve([V(s * 0.028, y, -0.09), V(s * 0.031, y - 0.05, -0.09)], 0.002, amp=-0.0025, breit=0.010)
        for s in (-1, 1)
        for y in (1.17, 1.11, 1.05)
    ]
    S.ell((0, 1.10, -0.075), (0.05, 0.06, 0.02), 0.03, mode=1)


def aufriss(S):
    """Riss: von der linken Brust quer über das Brustbein zur rechten Flanke, Lappen stehen auf"""
    U = [
        (-0.030, 1.415, -0.10),
        (0.004, 1.375, -0.11),
        (0.034, 1.325, -0.11),
        (0.062, 1.275, -0.10),
        (0.092, 1.225, -0.085),
    ]
    S.kurve(U, [0.012, 0.040, 0.056, 0.050, 0.012], 0.012, amp=0.006, breit=0.022)
    S.auf()
    S.kurve(U, [0.004, 0.034, 0.050, 0.043, 0.004], 0.01, tag=2)
    [
        S.kurve(
            [
                RISS_M + V(np.cos(a) * 0.03, np.sin(a) * 0.03, -0.02),
                RISS_M + V(np.cos(a) * l, np.sin(a) * l * 1.1, -0.02 + 0.02 * np.cos(a) ** 2),
            ],
            [0.018, 0.001],
            0.006,
            tag=2,
        )
        for a, l in ((0.2, 0.085), (1.1, 0.105), (2.4, 0.115), (2.9, 0.07), (3.9, 0.085), (4.6, 0.115), (5.5, 0.10))
    ]
    S.ell(RISS_M + V(0, 0, 0.035), (0.052, 0.066, 0.060), 0.012, tag=2)
    [
        S.ell(
            RISS_M + V(np.cos(a) * 0.050, np.sin(a) * 0.066, 0.018 + 0.012 * np.cos(a) ** 2),
            (r, r * q, 0.05),
            0.004,
            tag=2,
        )
        for a, r, q in (
            (0.1, 0.017, 1.6),
            (0.8, 0.024, 0.8),
            (1.5, 0.013, 1.7),
            (2.2, 0.022, 1.0),
            (2.9, 0.014, 1.8),
            (3.6, 0.024, 0.7),
            (4.4, 0.016, 1.6),
            (5.1, 0.021, 0.9),
            (5.7, 0.012, 1.5),
        )
    ]
    S.zu(0.0025, 1)


def freie_rippen(S):
    """Rippen in der Wunde, zwei gebrochen"""
    # Rippen darin, zwei gebrochen
    for i, s, q, th, y in rippen(S, off=-0.012, offen=1):
        if i in (0, 8):
            continue
        if s > 0 and i in (3, 5):
            m = np.abs(th) > (0.75 if i == 3 else 1.0)
            q = q[m]
            r_ = [0.0048, 0.0062, 0.0058, 0.0030]
        else:
            r_ = [0.0045, 0.0060, 0.0056, 0.0056]
        S.kurve(q, r_, 0.001, tag=1, flach=0.8, up=(0, 0, -1))
    S.kurve([(0, 1.43, -0.052), (0.002, 1.37, -0.060)], [0.011, 0.0095], 0.002, tag=1, glatt=False)


def kern(S, g):
    """Kern: verwachsener Jadeklumpen mit Strängen"""
    for i in range(16):
        d = g.normal(0, 1, 3) * V(1, 1.5, 0.7)
        S.ell(RISS_M + V(0, 0, 0.042) + d * 0.011, tuple(g.uniform(0.006, 0.014, 3)), 0.007, tag=3)
    for i in range(30):
        a = i / 30 * 6.28 * 1.0 + g.uniform(-0.15, 0.15)
        p = RISS_M + V(0, 0, 0.042) + g.normal(0, 0.009, 3)
        e = RISS_M + V(np.cos(a) * 0.074, np.sin(a) * 0.096, 0.040 + g.uniform(-0.012, 0.025))
        t = np.linspace(0, 1, 9)[:, None]
        w = (
            p * (1 - t)
            + e * t
            + np.stack([nz(np.c_[t * 3, 0 * t + i, 0 * t], 1, 3, s=k) for k in range(3)], 1) * 0.034 * np.sin(np.pi * t)
        )
        S.kurve(
            w,
            np.interp(np.linspace(0, 1, 9), [0, 0.5, 1], [0.0052, 0.0022, 0.0036]) * g.uniform(0.6, 1.25),
            0.0035,
            tag=3,
        )


def rumpf_z():
    """Zweite Stufe: hagerer Oberkörper, Brust aufgerissen, darin glimmt es. Marken: 0 Haut, 1 Rippe, 2 Fleisch,
    3 Glut, 4 Riss"""
    S = Form(False)
    S.rumpf(PROF, -0.007)
    g = np.random.RandomState(3)
    ausgezehrt(S, g)
    aufriss(S)
    freie_rippen(S)
    kern(S, g)
    S.ebene((0, 0.92, 0), (0, -1, 0))
    S.ebene((0, 1.52, 0), (0, 1, 0))
    S.auf()
    S.ell((0, 1.24, 0.05), (0.4, 0.285, 0.4))
    S.zu(0, 2)
    U_ = Umbau(S, lambda p: 0.0007 * np.abs(nz(p, (55, 110, 55), 3, 0.55, 2)) + 0.0003 * nz(p, 210, 2, s=3) - 0.0002)
    return Riss(U_, RISS_M, 0.16, seed=2)
