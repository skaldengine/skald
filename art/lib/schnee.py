"""Schneeschicht auf der Oberseite eines Netzes"""

import numpy as np

from .netze import smooth_v, vnormals
from .rauschen import fbm, sstep


def snow_cap(v, n, thick, seed=0, lo=0.35, hi=0.85, fq=9, minz=-9, mask=1.0):
    """snow layer sitting on the upward facing part of a mesh; dives inside of the object where there is no snow"""
    nz = n[:, 2] + 0.28 * fbm(v * fq + seed, 4) + 0.12 * fbm(v * fq * 5 + seed, 3)
    m = sstep(lo, hi, nz) * sstep(minz, minz + 0.05, v[:, 2]) * mask
    h = (
        thick * (m**0.55) * (1 + 0.35 * fbm(v * fq * 1.7 + seed + 5, 4))
        + 0.05 * thick * fbm(v * fq * 14, 3)
        - thick * 0.30 * (1 - m)
        - 0.002
    )
    return v + np.stack([n[:, 0] * 0.35, n[:, 1] * 0.35, 0.65 + 0.35 * np.abs(n[:, 2])], 1) * h[:, None]


def capped(v, f, thick, seed=0, it=40, **kw):
    """smooth, soft snow cap for a rough object"""
    q = smooth_v(v, f, it)
    return snow_cap(q, vnormals(q, f), thick, seed, **kw)
