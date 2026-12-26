from hero_form import Form
from hero_armour import PROF, R
from sdf import V


def hull(shoulder=True, lap=0.0, legs=True, collar=True):
    S = Form()
    S.trunk([q for q in PROF if q[0] < 1.47], 0.040)
    if lap:
        S.curve(
            [(0, 0.99, 0.0), (0, 0.80, 0.0), (0, 0.60, 0.0)],
            [0.175, 0.205, 0.235],
            0.04,
            flat=0.86,
            sp=False,
            up=(0, 0, 1),
        )
    if shoulder:
        S.elbow(R.A + V(0.02, 0.0, 0), (0.088, 0.085, 0.092), 0.05)
        S.curve([R.A, R.E], [0.085, 0.070], 0.04)
    if collar:
        S.ring((0, 1.468, 0.036), (0, 1, 0.16), 0.125, 0.046, 0.05, sp=False, sq=(1.12, 1.0))
    if legs:
        S.curve([R.H + V(0.005, -0.02, 0), R.N], [0.108, 0.080], 0.05)
        S.curve([R.N, R.F], [0.082, 0.068], 0.03)
    return S
