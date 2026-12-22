"""Kragen, Schaft und Beschläge"""

import numpy as np

from held_form import Form, nz
from orun.kopf import Umbau
from sdf import V, st
from .klinge import HINTEN


def kragen():
    """Bronzekragen mit Lotusblättern, Bändern um Kiefer und Klinge, Jadeaugen. Marken 2 Bronze, 1 Gold, 5 Jade"""
    S = Form(False)
    X = (1, 0, 0)
    S.kurve(
        [(0.455, 0, 0), (0.475, 0, 0), (0.50, 0, 0), (0.535, 0, 0), (0.560, 0, 0)],
        [0.0170, 0.0205, 0.0195, 0.0245, 0.0190],
        tag=2,
    )
    for x, r, t, m in (
        (0.457, 0.0185, 0.0030, 1),
        (0.470, 0.0215, 0.0024, 2),
        (0.498, 0.0205, 0.0032, 1),
        (0.515, 0.0215, 0.0020, 2),
    ):
        S.ring((x, 0, 0), X, r, t, 0.0006, tag=m)
    for k in range(9):
        for lag, (l, r, w0) in enumerate(((0.052, 0.0245, 0), (0.036, 0.0225, 0.5))):
            a = (k + w0) * 2 * np.pi / 9
            d = V(0, np.cos(a), np.sin(a))
            S.kurve(
                [
                    V(0.510, 0, 0) + d * (r - 0.004),
                    V(0.510 + l * 0.5, 0, 0) + d * (r + 0.0035),
                    V(0.510 + l, 0, 0) + d * (r + 0.0055 + 0.003 * lag),
                ],
                [0.0062, 0.0078, 0.0008],
                0.0006,
                tag=2,
                flach=0.34,
                up=d,
                form=1.7,
            )
    for x, b, n0, n1 in (
        (0.612, 0.0065, 0.044, -0.040),
        (0.795, 0.0055, 0.012, -0.052),
        (0.965, 0.0045, 0.008, -0.054),
    ):  # Bänder: umschließen Kiefer und Klingenrücken
        for s in (-1, 1):
            S.kurve(
                [
                    (x, s * 0.006, n0 + 0.004),
                    (x, s * 0.0145, n0 - 0.012),
                    (x + 0.002, s * 0.0285 if x < 0.7 else s * 0.0275, n0 * 0.2 - 0.014),
                    (x + 0.002, s * 0.026, n1 - 0.002),
                    (x, s * 0.010, n1 - 0.012),
                    (x, 0, n1 - 0.013),
                ],
                b,
                0.0006,
                tag=2,
                flach=0.36,
                up=(0, s, 0.02),
                form=4.0,
            )
            S.ell((x, s * 0.0155 if x < 0.7 else s * 0.0135, n0 - 0.006), (0.0042, 0.0042, 0.0042), 0.0006, tag=1)
            S.ell((x + 0.002, s * 0.0305, -0.018), (0.0040, 0.0035, 0.0040), 0.0006, tag=1)
    for s in (-1, 1):
        S.ell((0.578, s * 0.0315, 0.008), (0.0088, 0.0052, 0.0088), 0.0002, tag=5)
        S.ring((0.578, s * 0.0305, 0.008), (0, 1, 0), 0.0098, 0.0020, 0.0008, tag=1)
    return Umbau(S, lambda p: 0.0005 * nz(p, 70, 3, s=2) + 0.0009 * np.minimum(0, nz(p, 26, 3, s=7) + 0.22), 0.01)


def schaft():
    """Holz mit Längsrissen und Ästen, leicht krumm. Marken 0 Holz"""
    S = Form(False)
    x = np.linspace(HINTEN + 0.03, 0.47, 14)
    S.kurve(np.c_[x, 0.0016 * np.sin(x * 7), 0.0020 * np.sin(x * 5 + 1)], 0.0145 + 0.0010 * np.sin(x * 11), glatt=True)
    for q, a in ((-0.23, 0.5), (0.235, 2.4), (0.33, 5.0), (0.40, 1.2)):
        S.ell((q, np.cos(a) * 0.0125, np.sin(a) * 0.0125), (0.010, 0.0055, 0.0055), 0.006)
    return Umbau(
        S,
        lambda p: (
            -0.0011 * np.exp(-((nz(p, (7, 90, 90), 3, 0.5, 4) / 0.07) ** 2)) * st(-0.1, 0.3, nz(p, 9, 2, s=2))
            + 0.0005 * nz(p, (16, 170, 170), 3, s=5)
        ),
        0.01,
    )


def beschlag():
    """Schuh, Ringe, Hülsen am Schaft. Marken 2 Bronze, 1 Gold, 5 Jade, 6 Grünspan"""
    S = Form(False)
    X = (1, 0, 0)
    a = HINTEN
    S.kurve(
        [
            (a - 0.045, 0, 0),
            (a - 0.030, 0, 0),
            (a - 0.012, 0, 0),
            (a + 0.010, 0, 0),
            (a + 0.030, 0, 0),
            (a + 0.055, 0, 0),
        ],
        [0.0015, 0.0085, 0.0150, 0.0205, 0.0180, 0.0168],
        tag=2,
    )
    for k in range(6):
        w = k * np.pi / 3
        d = V(0, np.cos(w), np.sin(w))
        S.kurve(
            [V(a - 0.012, 0, 0) + d * 0.0145, V(a + 0.012, 0, 0) + d * 0.0235, V(a + 0.032, 0, 0) + d * 0.0190],
            [0.0008, 0.0058, 0.0008],
            0.0006,
            tag=2,
            flach=0.45,
            up=d,
        )
    S.ell((a - 0.024, 0, 0), (0.012, 0.0118, 0.0118), 0.0004, tag=5)
    for x, r, t, m in (
        (a + 0.036, 0.0185, 0.0026, 1),
        (a + 0.052, 0.0180, 0.0020, 2),
        (-0.290, 0.0165, 0.0030, 2),
        (-0.282, 0.0165, 0.0018, 1),
        (-0.150, 0.0163, 0.0024, 2),
        (0.132, 0.0163, 0.0030, 2),
        (0.142, 0.0165, 0.0018, 1),
        (0.300, 0.0158, 0.0020, 2),
        (0.312, 0.0165, 0.0036, 2),
        (0.324, 0.0158, 0.0020, 1),
    ):
        S.ring((x, 0, 0), X, r, t, 0.0007, tag=m)
    for x0, x1 in ((0.150, 0.200), (-0.275, -0.235)):  # Hülsen mit durchbrochenem Wolkenmuster
        S.auf()
        S.kurve([(x0, 0, 0), (x1, 0, 0)], 0.0172, tag=2, glatt=False)
        [
            S.zyl(
                ((x0 + x1) / 2 + dx, np.cos(w) * 0.017, np.sin(w) * 0.017),
                (0, np.cos(w), np.sin(w)),
                0.0052,
                0.006,
                0.001,
                0.0008,
                mode=1,
            )
            for w, dx in ((k * np.pi / 3, 0.010 * (-1) ** k) for k in range(6))
        ]
        S.zu()
    # Öse mit zwei losen Ringen
    S.ring((0.312, 0.0, -0.0245), (0, 1, 0), 0.0062, 0.0020, 0.001, tag=2)
    S.ring((0.314, 0.003, -0.0455), (0.9, 0.4, 0.1), 0.0165, 0.0021, 0, tag=2)
    S.ring((0.318, -0.004, -0.0480), (0.5, 0.85, -0.1), 0.0190, 0.0018, 0, tag=1)
    return Umbau(
        S,
        lambda p: 0.0004 * nz(p, 80, 3, s=2) + 0.0008 * np.minimum(0, nz(p, 30, 3, s=7) + 0.2),
        0.01,
        lambda p, m: np.where((m == 2) & (nz(p, 24, 4, 0.6, 5) > 0.10), 6, m),
    )
