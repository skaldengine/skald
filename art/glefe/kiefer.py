"""Unterkiefer eines Drachen, in dem die Klinge steckt"""

import numpy as np

from held_form import Form
from orun.kopf import Umbau, knochenrisse
from sdf import V


def kiefer():
    """Unterkiefer: zwei Äste links und rechts der Klinge, vorn verwachsen. Marken 0 Knochen, 1 Zahn,
    2 Zahnfleischrest"""
    S = Form(False)
    g = np.random.RandomState(3)
    for s in (-1, 1):
        y = lambda v: s * v
        S.kurve(
            [
                (0.545, y(0.018), 0.030),
                (0.580, y(0.021), 0.012),
                (0.640, y(0.0165), -0.018),
                (0.72, y(0.0145), -0.033),
                (0.82, y(0.0140), -0.040),
                (0.92, y(0.0135), -0.040),
                (1.0, y(0.0110), -0.034),
                (1.050, y(0.004), -0.024),
            ],
            [0.0110, 0.0185, 0.0190, 0.0165, 0.0155, 0.0165, 0.0190, 0.0130],
            0.004,
            form=1.7,
            up=(0, s, 0),
            flach=0.68,
        )
        S.kurve(
            [
                (0.575, y(0.021), 0.010),
                (0.560, y(0.0215), -0.016),
                (0.548, y(0.021), -0.042),
                (0.556, y(0.0195), -0.060),
            ],
            [0.0105, 0.0085, 0.0065, 0.0025],
            0.005,
            form=1.6,
        )
        S.ell((0.545, y(0.021), 0.031), (0.0105, 0.0095, 0.0105), 0.003)  # Kronenfortsatz, Gelenkkopf
        S.kurve(
            [(0.60, y(0.030), 0.003), (0.70, y(0.0265), -0.020), (0.84, y(0.0265), -0.028), (0.96, y(0.0235), -0.030)],
            [0.001, 0.0030, 0.0032, 0.001],
            0.004,
            form=1.5,
        )
        for i, x in enumerate(np.linspace(0.655, 1.005, 11)):
            if (s, i) in ((1, 3), (-1, 6)):
                S.ell((x, y(0.0135), -0.052), (0.006, 0.005, 0.006), 0.002, mode=1)
                continue  # Lücken
            L = (
                0.026
                + 0.018 * np.sin(np.pi * min(i / 7.0, 1)) ** 1.2
                + (0.030 if i in (4, 9) else 0)
                + 0.026 * (i == 10)
            ) * g.uniform(0.88, 1.12)
            r = 0.0056 + 0.0036 * (L / 0.05)
            q = V(x, y(0.0135), np.interp(x, [0.64, 0.82, 0.92, 1.0], [-0.034, -0.053, -0.053, -0.047]))
            S.kurve(
                [
                    q + V(0, 0, 0.010),
                    q + V(-0.002, s * 0.001, -0.002),
                    q + V(-0.0045 - 0.08 * L, s * 0.0035, -L * 0.55),
                    q + V(-0.004 - 0.50 * L, s * 0.001, -L * 0.93),
                ],
                [r * 0.92, r * 1.05, r * 0.66, 0.0004],
                0.0008,
                tag=1,
                form=1.8,
                flach=0.80,
                up=(0, 1, 0),
            )
            S.ring(q + V(-0.001, 0, -0.0035), (0.1, 0, 1), r * 1.02, 0.0014, 0.0018)
    return Umbau(S, knochenrisse(4, 0.0012, 60.0, 0.06), 0.012)
