"""Rechte Hand im Lederhandschuh"""

import numpy as np

from held_form import Form, spirale
from sdf import F, V
from .schienen import arm_xyz
from .schulter import umziehen
from .zierrat import R


def hand():
    """Rechte Hand im Lederhandschuh, locker um einen Stab geschlossen, mit Blechen auf Handrücken und Fingern. Marken:
    5 Leder, 0 Eisen, 1 Bronze"""
    S = Form(False)
    o = -R.inw
    P = lambda x, u, z: R.W + R.d * x + o * u + V(0, 0, z)
    M = np.stack([R.d, o, V(0, 0, 1)], 1)
    FZ = (-0.0335, -0.0112, 0.0111, 0.0325)
    weg = []
    S.kurve([P(-0.045, 0, 0), P(-0.01, 0, 0), P(0.02, 0.002, 0)], [0.035, 0.029, 0.029], tag=5)
    S.quader(P(0.047, 0.007, 0), (0.048, 0.0135, 0.0385), 0.0125, 0.022, M, tag=5)
    S.auf()
    for i, z in enumerate(FZ):
        s = (1.0, 1.05, 1.0, 0.88)[i]
        a = 0.0275 + 0.0014 * (i % 2) - 0.002 * (i == 3)
        r = 0.0104 * s
        Q = [
            P(0.078, 0.011, z),
            P(0.088 + a * 0.95, -0.018 + a * 0.62, z * 1.05),
            P(0.088 + a * 0.86, -0.020 - a * 0.80, z * 1.02),
            P(0.088 - a * 0.32, -0.020 - a * 1.06, z * 0.97),
        ]
        weg.append((Q, r))
        S.kurve(Q, [r * 1.10, r * 1.02, r * 0.97, r * 0.80], 0.0006, tag=5, glatt=False)
        for q, f in zip(Q[:3], (1.22, 1.13, 1.08)):
            S.ell(q, (r * f,) * 3, 0.004, tag=5)
        for q, f in zip(Q[1:3], (1.15, 1.1)):
            m = (Q[0] + Q[3]) / 2
            d = q - m
            d /= np.linalg.norm(d)
            S.ring(q - d * 0.003, d, r * f, 0.0011, 0.0012, mode=1, tag=5)
    S.zu(0.007)
    S.kurve(
        [P(0.008, -0.002, -0.030), P(0.042, -0.013, -0.051), P(0.070, -0.033, -0.0515), P(0.094, -0.046, -0.034)],
        [0.0185, 0.0150, 0.0128, 0.0098],
        0.011,
        tag=5,
        glatt=False,
    )
    S.ell(P(0.070, -0.033, -0.0515), (0.0142,) * 3, 0.005, tag=5)
    B = S.stand()
    for i in range(4):
        S.kurve(
            [
                arm_xyz(0.995 + 0.034 * i, w, 0.0325 - 0.0010 * i + 0.0012 * np.sin(w / 50 + i * 2))
                for w in range(0, 361, 20)
            ],
            0.0046,
            0.004,
            tag=5,
        )

    # Handrücken: drei Schienen, zum Knöchel hin übereinander, Kanten in Bronze
    def kante(x, off, r_, b=0.0405):
        q = np.array([P(x + 0.0035 * np.cos(z * 70), 0.09, z) for z in np.linspace(-b, b, 21)], F)
        t = B.treffer(q, np.tile(-o, (21, 1)).astype(F), 0.12)
        return t[((q - t) @ o) < 0.098] + o * off

    for j, (x0, x1) in enumerate(((-0.004, 0.030), (0.022, 0.054), (0.046, 0.0765))):
        off = 0.0050 + 0.0022 * j
        umziehen(
            S,
            B,
            off,
            off - 0.0028,
            lambda S: (
                S.ebene(P(x0, 0, 0), -R.d, 0.001),
                S.ebene(P(x1, 0, 0), R.d, 0.001),
                S.ebene(P(0, 0.0045, 0), -o, 0.001),
                S.quader(P(0.036, 0.02, 0), (0.0415, 0.06, 0.0445 - 0.002 * (j == 0)), 0.011, 0.0008, M, mode=2),
            ),
        )
        S.kurve(kante(x1 - 0.0018, off + 0.0002, 0), 0.0019, 0.0004, tag=1)
        S.kurve(kante(x1 - 0.0062, off + 0.0001, 0), 0.0008, 0.0003, tag=1)
    for s in (-1, 1):
        q = np.array(
            [P(0.012 - 0.0 + a, 0.09, s * (0.018 + b)) for a, b in spirale((0, 0), 0.0085, 0.002, 60, 1.6, 26)], F
        )
        S.kurve(
            B.treffer(q, np.tile(-o, (26, 1)).astype(F), 0.12) + o * 0.0055,
            np.linspace(0.0018, 0.0010, 26),
            0.0004,
            tag=1,
            up=o,
            form=1.6,
        )
    # Knöchelbuckel und Fingerbleche
    for (Q, r), z in zip(weg, FZ):
        S.ell(Q[0] + o * (r * 0.95) + R.d * 0.0035, (0.0108, 0.0088, 0.0104), 0.0012, M, tag=1)
        S.ell(Q[0] + o * (r * 0.95 + 0.0085) + R.d * 0.0035, (0.0040, 0.0044, 0.0040), 0.0015, M, tag=1)
        for k_, (l0, l1) in ((0, (0.40, 0.94)), (1, (0.10, 0.52)), (1, (0.46, 0.90))):
            A_, E_ = Q[k_], Q[k_ + 1]
            ax = E_ - A_
            L = np.linalg.norm(ax)
            ax = ax / L
            n = np.cross(ax, V(0, 0, 1))
            n = n * np.sign(n @ ((A_ + E_) / 2 - P(0.088, -0.020, 0)))
            a, b = A_ + ax * L * l0, A_ + ax * L * l1
            r0 = r * 1.10 + (0.0008 if l0 == 0.10 else 0)
            S.auf()
            S.kurve([a, b], [r0 + 0.0030, r0 + 0.0040], glatt=False)
            S.kurve([a - ax * 0.02, b + ax * 0.02], [r0 + 0.0010, r0 + 0.0022], 0, mode=1, glatt=False)
            S.ebene(a - n * 0.0005, -n, 0.001)
            S.ebene(a, -ax, 0.0012)
            S.ebene(b, ax, 0.0012)
            S.zu(0.0003)
            m_ = np.array(
                [
                    b - ax * 0.0012 + (n * np.cos(w) + V(0, 0, 1) * np.sin(w)) * (r0 + 0.0042)
                    for w in np.linspace(-1.5, 1.5, 11)
                ]
            )
            S.kurve(m_, 0.0010, 0.0002, tag=1)
    S.ebene(P(-0.055, 0, 0), -R.d, 0.003)
    S.rauh(0.0005, 60, 3, 8)
    return S
