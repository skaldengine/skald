"""Vereinfachter Körper mit Rüstung und Boden, an dem der Stoff anliegt"""

import numpy as np

from held_form import Form
from sdf import V
from ..form import PROF, R, SB


def koerper(schulter=True, beine=True, weit=0.022):
    """Vereinfachter Körper mit Rüstung und Boden, an dem der Stoff anliegt"""
    S = Form()
    S.rumpf([q for q in PROF if q[0] < 1.48], weit)
    S.ell((0, 1.36, 0.115), (0.105, 0.11, 0.075), 0.05, sp=False)
    if schulter:
        S.ell(SB, (0.080, 0.078, 0.088), 0.05)
        S.kurve([R.A, R.E], [0.070, 0.052], 0.04)
    if beine:
        S.kurve([R.H + V(0.005, -0.02, 0), R.N], [0.090, 0.066], 0.05)
        S.kurve([R.N, R.F], [0.066, 0.050], 0.03)
        S.ell(R.F + V(0, -0.03, -0.05), (0.05, 0.05, 0.12), 0.03)
    S.ebene((0, 0.003, 0), (0, 1, 0), 0.0, 0)
    return S


def netzkasten(w=0.36, y=1.56):
    return (-w, -0.012, -0.40), (w, y, 0.62)


def raster(n, m, zu):
    u, v = np.meshgrid(np.arange(n) / n if zu else np.linspace(-1, 1, n), np.linspace(0, 1, m), indexing="ij")
    return u.ravel(), v.ravel()
