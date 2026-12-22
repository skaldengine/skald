"""Vereinfachter Körper mit Rüstung, an dem der Stoff anliegt"""

from held_form import Form
from held_ruestung import PROF, R
from sdf import V


def huelle(schulter=True, schoss=0.0, beine=True, kragen=True):
    """Vereinfachter Körper mit Rüstung, an dem der Stoff anliegt"""
    S = Form()
    S.rumpf([q for q in PROF if q[0] < 1.47], 0.040)
    if schoss:
        S.kurve(
            [(0, 0.99, 0.0), (0, 0.80, 0.0), (0, 0.60, 0.0)],
            [0.175, 0.205, 0.235],
            0.04,
            flach=0.86,
            sp=False,
            up=(0, 0, 1),
        )
    if schulter:
        S.ell(R.A + V(0.02, 0.0, 0), (0.088, 0.085, 0.092), 0.05)
        S.kurve([R.A, R.E], [0.085, 0.070], 0.04)
    if kragen:
        S.ring((0, 1.468, 0.036), (0, 1, 0.16), 0.125, 0.046, 0.05, sp=False, sq=(1.12, 1.0))
    if beine:
        S.kurve([R.H + V(0.005, -0.02, 0), R.N], [0.108, 0.080], 0.05)
        S.kurve([R.N, R.F], [0.082, 0.068], 0.03)
    return S
