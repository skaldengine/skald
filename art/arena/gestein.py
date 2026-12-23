"""Oberfläche von Fels und Mauerwerk: Verwitterung, Fugen, Bruchkanten, Schnee"""

import numpy as np
from figure import solid
from sdf import noise
from werkstoff import IDENT, hsh, quader, rau, schnee  # noqa: F401


def stein(f, lo, hi, h, mat="granit", col=None):
    return solid(f, lo, hi, h, IDENT, col=col or schnee(), mat=mat)


def bruch(p, s, a=0.10):
    return a * (noise(p, 2.2, 4, 0.6, seed=s) + 0.5 * np.abs(noise(p, 6, 2, seed=s + 1)))
