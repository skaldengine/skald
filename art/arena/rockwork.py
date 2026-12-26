import numpy as np
from figure import solid
from sdf import noise
from stuffs import IDENT, hsh, cuboid, rough, snow  # noqa: F401


def stone(f, lo, hi, h, mat="granite", col=None):
    return solid(f, lo, hi, h, IDENT, col=col or snow(), mat=mat)


def breakage(p, s, a=0.10):
    return a * (noise(p, 2.2, 4, 0.6, seed=s) + 0.5 * np.abs(noise(p, 6, 2, seed=s + 1)))
