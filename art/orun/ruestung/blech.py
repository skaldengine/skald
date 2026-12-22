"""Hülle der Brustplatte, ihr Zuschnitt und das aufgesprengte Loch"""

import numpy as np

from held_form import Form
from sdf import V
from ..form import PROF, R

MB = V(0, 1.335, 0)  # Mitte der Quellringe auf der Brust


def huelle(aussen=0.020):
    S = Form(False)
    S.rumpf(PROF, aussen)
    S.ell((0, 1.325, -0.030), (0.128, 0.112, 0.072 + aussen), 0.05)
    S.ell((0, 1.36, 0.115), (0.105, 0.11, 0.055 + aussen), 0.05)
    return S


def rand(S, m, nach=0.0):
    """Zuschnitt der Platte: Hals, Arme, geschweifte Unterkante. m rückt den Schnitt nach innen"""
    S.auf()
    S.ell((0, 1.545, -0.045), (0.092 + m, 0.118 + m, 0.20 + m))
    S.zu(0.004, 1)
    [
        S.kurve(
            [V(s, 1, 1) * (R.A - V(0.020, 0.030, 0)), V(s, 1, 1) * (R.A + R.d * 0.3)],
            [0.068 + m, 0.125 + m],
            0.004,
            mode=1,
            glatt=False,
        )
        for s in (-1, 1)
    ]
    S.ebene((0, 1.160 + m, 0), (0, -1, 0), 0.004)
    for x, y, r in ((0, 1.128, 0.052), (-0.105, 1.120, 0.055), (0.105, 1.120, 0.055)):
        S.ell((x, y, -0.1), (r + m, 0.055 + m, 0.16), 0, mode=1)
    S.ebene((0, 1.452 - m, 0), (0, 1, 0), 0.004)


def aufgerissen(S, d):
    """Von innen gesprengtes Loch quer über die Brust: gezackter Rand, Risse laufen ins Blech"""
    S.auf()
    S.kurve(
        [
            (-0.065, 1.440, -0.10),
            (-0.020, 1.390, -0.10),
            (0.040, 1.325, -0.10),
            (0.090, 1.255, -0.09),
            (0.125, 1.185, -0.07),
        ],
        np.array([0.022, 0.064, 0.086, 0.076, 0.040]) + d,
        0.01,
    )
    g = np.random.RandomState(5)
    for a in np.linspace(0, 6.0, 13) + g.uniform(-0.15, 0.15, 13):
        c = V(0.030, 1.330, -0.10)
        e = V(np.cos(a), np.sin(a) * 1.05, 0)
        l = g.uniform(0.105, 0.165)
        m = c + e * l * 0.72 + g.normal(0, 0.006, 3)
        S.kurve([c + e * 0.05, m, c + e * l + g.normal(0, 0.010, 3) * [1, 1, 0]], [0.024 + d, 0.009 + d, 0.0004], 0.003)
    S.auf()
    S.quader((0, 1.3, 0.10), (0.4, 0.4, 0.14))
    S.zu(0.0, 1)
    S.zu(0.0015, 1)
