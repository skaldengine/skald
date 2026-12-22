"""Verschiebungen auf einer Form: Risse und Poren im Knochen"""

import numpy as np

from held_form import nz
from sdf import F, st


class Umbau:
    """Verschiebungsfeld auf einer Form, nur nahe der Fläche; m(p, marke) ändert Marken"""

    def __init__(s, S, f, nah=0.012, m=None):
        s.S = S
        s.f = f
        s.nah = nah
        s.m = m

    def __call__(s, p):
        p = np.asarray(p, F)
        d = s.S(p)
        n = np.nonzero(np.abs(d) < s.nah)[0]
        d[n] += s.f(p[n]) if len(n) else 0
        return d

    def marke(s, p):
        m = s.S.marke(p)
        return m if s.m is None else s.m(p, m)


def knochenrisse(seed=0, tief=0.0011, f=34.0, breit=0.055):
    return lambda p: (
        tief
        * (np.exp(-((nz(p, (f, f, f * 0.45), 3, 0.5, seed) / breit) ** 2)) * st(-0.15, 0.35, nz(p, 12, 2, s=seed + 4)))
        + 0.0004 * nz(p, 95, 3, s=seed + 1)
        + 0.0011 * nz(p, 22, 3, s=seed + 2)
    )
