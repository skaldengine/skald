"""Rechter Stiefel"""

import numpy as np

from held_form import Form, spirale
from sdf import F, V
from .schulter import umziehen
from .zierrat import R


def stiefel():
    """Rechter Stiefel: genähtes Leder mit aufgebogener Spitze, geschichtete Sohle, Riemen am Knöchel, geschobene Bleche
    über Spann und Zehen. Marken: 5 Leder, 0 Eisen, 1 Bronze, 7 Sohle"""
    S = Form(False)
    x0 = R.F[0]
    Z = lambda x, y, z: V(x0 + x - (z + 0.02) * -0.10, y, z)
    S.kurve([Z(0, 0.165, 0.022), Z(0, 0.12, 0.024), Z(0, 0.085, 0.026)], [0.050, 0.047, 0.047], tag=5)
    S.ell(Z(0, 0.052, 0.044), (0.038, 0.050, 0.048), 0.03, tag=5)
    S.ell(Z(-0.002, 0.044, -0.050), (0.042, 0.040, 0.085), 0.045, tag=5)
    S.ell(Z(-0.004, 0.032, -0.125), (0.0435, 0.0245, 0.060), 0.035, tag=5)
    S.kurve(
        [Z(-0.006, 0.029, -0.165), Z(-0.008, 0.033, -0.194), Z(-0.009, 0.046, -0.214)],
        [0.025, 0.0175, 0.0075],
        0.022,
        tag=5,
    )
    S.ebene((0, 0.016, 0), (0, -1, 0), 0.006)
    B = S.stand()

    def rund(z, y, neig, off, w0=100, n=31, f=B):
        w = np.radians(np.linspace(-w0, w0, n))
        D = np.stack([np.sin(w), np.cos(w) * np.cos(neig), np.cos(w) * np.sin(neig)], 1)
        return f.treffer((Z(0, y, z) + D * 0.16).astype(F), (-D).astype(F), 0.2) + D * off

    def quer(y, neig, off, w0=180, n=49):
        w = np.radians(np.linspace(-w0, w0, n))
        D = np.stack([np.sin(w), np.cos(w) * np.sin(neig), -np.cos(w)], 1)
        D /= np.linalg.norm(D, axis=1)[:, None]
        return B.treffer((Z(0, y, 0.022) + D * 0.18).astype(F), (-D).astype(F), 0.2) + D * off

    for y, a in ((0.150, 0.0024), (0.137, 0.0030), (0.124, 0.0024)):
        S.kurve(quer(y, -0.12, 0), 0.1, amp=a, breit=0.0045)
    # Sohle: zwei Lagen, Rahmennaht
    hw = lambda z: np.interp(
        z, [-0.160, -0.10, -0.04, 0.02, 0.06, 0.088], [0.0385, 0.0465, 0.043, 0.0375, 0.036, 0.026]
    )
    for y, r, g in ((0.0045, 0.0058, 1.12), (0.0135, 0.0046, 1.08)):
        S.auf()
        zz = np.linspace(-0.150, 0.060, 9)
        S.kurve([Z(0, y, q) for q in zz], [hw(q) * g for q in zz], 0, tag=7, glatt=False)
        S.kurve(
            [Z(-0.004, y, -0.15), Z(-0.007, y + 0.003, -0.188), Z(-0.009, y + 0.014, -0.212)],
            [0.038, 0.019, 0.006],
            0.02,
            tag=7,
        )
        S.quader((x0, y, -0.05), (0.12, r, 0.28), 0.003, 0.003, mode=2)
        S.zu(0.0012)
    # Spannbleche: von der Zehenkappe zum Rist, jedes unter das nächste geschoben
    G = ((-0.30, -0.135), (-0.146, -0.105), (-0.116, -0.075), (-0.086, -0.046), (-0.057, -0.020))
    for j, (z0, z1) in enumerate(G):
        off = 0.0042 + 0.0021 * j
        ne = -0.10 - 0.16 * j
        umziehen(
            S,
            B,
            off,
            off - 0.0030,
            lambda S: (
                S.ebene(Z(0, 0.03, z0), (0, np.sin(ne), -np.cos(ne)), 0.001),
                S.ebene(Z(0, 0.03, z1), (0, -np.sin(ne), np.cos(ne)), 0.001),
                S.ebene((0, 0.021 + 0.004 * j, 0), (0, -1, 0), 0.0015),
            ),
        )
    for j in range(1, 5):
        z0 = G[j][0]
        ne = -0.10 - 0.16 * j
        q = rund(z0 + 0.0026, 0.03, ne, 0.0042 + 0.0021 * j, 82)
        q = q[q[:, 1] > 0.0225 + 0.004 * j]
        S.kurve(q, 0.0017, 0.0004, tag=1)
    for s in (-1, 1):
        for j in range(5):
            q = rund(
                (G[j][0] + G[j][1]) / 2 + 0.006 if j else -0.152, 0.03, -0.10 - 0.16 * j, 0.0046 + 0.0021 * j, 80, 33
            )[4 if s < 0 else -5]
            S.ell(q, (0.0030,) * 3, 0.0004, tag=1)
    q = np.array([Z(a, 0.15, -0.158 + b) for a, b in spirale((0, 0), 0.012, 0.002, 90, 1.6, 26)], F)
    S.kurve(
        B.treffer(q, np.tile((0, -1.0, 0), (26, 1)).astype(F), 0.2) + V(0, 0.0044, 0),
        np.linspace(0.0022, 0.0012, 26),
        0.0004,
        tag=1,
        up=(0, 1, 0),
        form=1.6,
    )
    # Riemen: über Kreuz um Knöchel und Ferse, dazu Schnalle außen
    for y, ne, off in ((0.098, 0.30, 0.0012), (0.098, -0.42, 0.0030), (0.112, 0.02, 0.0040)):
        S.kurve(quer(y, ne, off), 0.0082, 0.0003, tag=5, flach=0.30, form=3.0)
    q = quer(0.112, 0.02, 0.0062)[36]
    n = q - Z(0, 0.112, 0.022)
    n /= np.linalg.norm(n)
    x = np.cross(V(0, 1, 0), n)
    M = np.stack([x, V(0, 1, 0), n], 1)
    S.auf()
    S.quader(q, (0.0095, 0.0125, 0.0020), 0.0018, 0, M, tag=1)
    S.quader(q, (0.0055, 0.0085, 0.02), 0.001, 0.0005, M, mode=1, tag=1)
    S.zu(0.0002)
    S.kurve([q - x * 0.008 + n * 0.001, q + x * 0.009 + n * 0.0025], 0.0015, 0.0003, tag=1)
    # Fersennaht
    S.kurve(
        B.treffer(
            np.array([Z(0, y, 0.16) for y in np.linspace(0.03, 0.16, 14)], F),
            np.tile((0, 0, -1.0), (14, 1)).astype(F),
            0.2,
        ),
        0.0028,
        0.002,
        tag=5,
    )
    S.rauh(0.0006, 50, 3, 12)
    S.ebene((0, 0, 0), (0, -1, 0), 0.001)
    S.ebene((0, 0.165, 0), (0, 1, 0), 0.001)
    return S
