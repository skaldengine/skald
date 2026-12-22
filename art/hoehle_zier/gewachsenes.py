"""Kristalle, Wurzeln, Pilze und die Scheibe über der Öffnung"""

import numpy as np

from skraw import Part, write
from .koerper import drehkoerper, prisma, richtig, rohr, zusammen
from .lichter import M


def kristalle(r):
    """Jadekristalle: sechseckige Säulen in Drusen"""
    for k, (n, L) in enumerate(((11, 1.5), (18, 1.1), (17, 2.4))):
        P = []
        for i in range(n):
            a = r.uniform(0, 6.28)
            q = r.uniform(0, 0.32) * L
            n_ = q / L * 2.1 + 0.06
            P.append(
                prisma(
                    (np.cos(a) * q, -0.12 * L, np.sin(a) * q),
                    (np.cos(a) * n_, 1, np.sin(a) * n_),
                    L * (0.28 + 0.80 * r.uniform(0, 1) ** 2.2) * (1.1 - q / L),
                    L * r.uniform(0.035, 0.095),
                    r,
                )
            )
        write(M + f"hoehle_kristall{k}.skraw", zusammen(P))


def wurzeln(r):
    """Hängende Wurzeln: dicke Stränge, die sich winden und in Haarwurzeln auslaufen"""
    for k, (n, L, R0) in enumerate(((5, 7.0, 0.16), (9, 4.5, 0.07), (4, 9.5, 0.22))):
        P = []

        def strang(p, d, L, R0, tiefe):
            m = int(L / 0.16) + 4
            pts = [np.array(p, float)]
            d = np.array(d, float)
            w = r.uniform(0, 6, 2)
            q = r.uniform(0.8, 1.6, 2)
            for i in range(m):
                d = (
                    d
                    + r.normal(0, 0.10, 3)
                    + np.array([0.05 * np.sin(i * 0.16 * q[0] + w[0]), -0.10, 0.05 * np.cos(i * 0.16 * q[1] + w[1])])
                )
                d /= np.linalg.norm(d)
                pts.append(pts[-1] + d * L / m)
            t = np.linspace(0, 1, len(pts))
            P.append(
                rohr(
                    pts,
                    R0 * ((1 - t) ** 0.7 * 0.95 + 0.05) * (1 + 0.14 * np.sin(t * L * 4 + w[0])),
                    9 if R0 > 0.05 else 5,
                    "hoehle_wurzel",
                    (0.85, 0, 0.5, 0),
                )
            )
            for _ in range(int(L * (1.1 if tiefe < 2 else 0.5)) if tiefe < 3 else 0):
                i = r.integers(1, max(int(m * 0.8), 2))
                strang(
                    pts[i],
                    [r.normal(0, 0.7), -0.5, r.normal(0, 0.7)],
                    L * r.uniform(0.15, 0.42),
                    R0 * (1 - t[i]) * r.uniform(0.25, 0.5) + 0.004,
                    tiefe + 1,
                )

        for i in range(n):
            a = r.uniform(0, 6.28)
            q = r.uniform(0, 0.6)
            strang(
                (np.cos(a) * q, 0.5, np.sin(a) * q),
                (np.cos(a) * 0.3, -1, np.sin(a) * 0.3),
                L * r.uniform(0.45, 1),
                R0 * r.uniform(0.5, 1.1),
                0,
            )
        write(M + f"hoehle_wurzel{k}.skraw", zusammen(P))


def pilze(r):
    """Leuchtpilze"""
    for k in range(2):  # Leuchtpilze
        P = []
        for i in range(9 + 4 * k):
            x, z = r.normal(0, 0.16, 2)
            H = r.uniform(0.05, 0.22)
            R = H * r.uniform(0.28, 0.5)
            a, b = r.normal(0, 0.04, 2)
            P += [
                rohr(
                    [(x, -0.03, z), (x + a * 0.4, H * 0.5, z + b * 0.4), (x + a, H, z + b)],
                    [R * 0.24, R * 0.17, R * 0.15],
                    6,
                    "hoehle_pilz",
                    (0.8, 0, 0.28, 0),
                ),
                drehkoerper(
                    [
                        (R * 0.2, H + R * 0.1),
                        (R * 0.9, H - R * 0.07),
                        (R, H - R * 0.05),
                        (R * 0.85, H + R * 0.22),
                        (R * 0.45, H + R * 0.52),
                        (0, H + R * 0.62),
                    ],
                    12,
                    "hoehle_pilz",
                    (x + a, 0, z + b),
                    0.95,
                ),
            ]
        write(M + f"hoehle_pilze{k}.skraw", zusammen(P))


def himmel():
    """Runde Scheibe über der Öffnung"""
    a = np.arange(40) * 2 * np.pi / 40
    i = np.arange(40)
    P = np.vstack([[0, 0, 0], np.stack([np.cos(a), 0 * a, np.sin(a)], 1)])
    N = np.tile([0, -1.0, 0], (41, 1))
    write(
        M + "hoehle_himmel.skraw",
        [Part("hoehle_himmel", P, N, richtig(P, N, np.stack([0 * i, i + 1, (i + 1) % 40 + 1], 1)))],
    )
