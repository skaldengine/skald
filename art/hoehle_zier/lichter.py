"""Butterlampen, Ampel, Lotoslicht und Glocke"""

import numpy as np

from orte import ROOT
from skraw import write
from .koerper import drehkoerper, glied, kugel, ring, rohr, tuch, zusammen

M = ROOT + "/games/hoehle/models/"


def lampen(r, name, n, b, t, kerzen):
    """Butterlampen: Schälchen aus Bronze und Kerzenstümpfe mit Flamme"""
    P, K = [], []
    for i in range(n):
        for _ in range(60):
            x, z = r.uniform(-b, b), r.uniform(-t, t)
            if all(np.hypot(x - a, z - c) > 0.10 for a, c in K):
                break
        K.append((x, z))
        s = r.uniform(0.8, 1.35)
        if r.random() < kerzen:
            H = r.uniform(0.06, 0.30)
            R = r.uniform(0.026, 0.048)
            P.append(
                drehkoerper(
                    [
                        (R * 1.7, 0),
                        (R * 1.2, 0.012),
                        (R, 0.03),
                        (R * r.uniform(0.9, 1), H * 0.6),
                        (R * 0.95, H),
                        (R * 0.6, H - 0.006),
                        (0, H - 0.012),
                    ],
                    12,
                    "hoehle_wachs",
                    (x, 0, z),
                    [0.10, 0.10, 0.12, 0.16 + 0.10 * (H < 0.12), 0.62, 0.95, 1],
                )
            )
            yf = H
            for _ in range(r.integers(1, 5)):
                w = r.uniform(0, 6.28)
                l = H * r.uniform(0.25, 0.8)
                e = R * np.array([np.cos(w), 0, np.sin(w)])
                P.append(
                    rohr(
                        [
                            np.array([x, H - 0.003, z]) + e * 0.9,
                            np.array([x, H - 0.02, z]) + e * 1.0,
                            np.array([x, H - l, z]) + e * 1.03,
                            np.array([x, H - l - 0.008, z]) + e * 1.0,
                        ],
                        [0.004, 0.0055, 0.0075, 0.002],
                        6,
                        "hoehle_wachs",
                        (1, 0, 0.30, 0),
                    )
                )
        else:
            R = 0.055 * s
            P.append(
                drehkoerper(
                    [
                        (R * 0.55, 0),
                        (R * 0.35, 0.02 * s),
                        (R * 0.7, 0.03 * s),
                        (R, 0.055 * s),
                        (R * 1.04, 0.062 * s),
                        (R * 0.9, 0.058 * s),
                        (R * 0.4, 0.045 * s),
                        (0, 0.044 * s),
                    ],
                    10,
                    "hoehle_bronze",
                    (x, 0, z),
                    0.5,
                    r.uniform(0, 0.6),
                )
            )
            yf = 0.05 * s
        if r.random() < 0.88:
            h = r.uniform(0.045, 0.075) * s
            P.append(
                drehkoerper(
                    [
                        (0.002, yf),
                        (0.0095 * s, yf + h * 0.22),
                        (0.0105 * s, yf + h * 0.38),
                        (0.006 * s, yf + h * 0.68),
                        (0.0005, yf + h),
                    ],
                    6,
                    "hoehle_flamme",
                    (x, 0, z),
                    0.5,
                )
            )
    write(M + name + ".skraw", zusammen(P))


flamme = lambda y, h, w: drehkoerper(
    [(0.002, y), (w * 0.9, y + h * 0.22), (w, y + h * 0.38), (w * 0.55, y + h * 0.68), (0.0005, y + h)],
    7,
    "hoehle_flamme",
)


def ampel_lotos():
    """Ampel: Bronzeschale an drei Ketten. Lotoslicht: schwimmende Blüte mit Kerze"""
    P = [
        drehkoerper(
            [
                (0, -0.95),
                (0.05, -0.94),
                (0.10, -0.86),
                (0.24, -0.76),
                (0.30, -0.62),
                (0.33, -0.58),
                (0.30, -0.57),
                (0.22, -0.70),
                (0, -0.74),
            ],
            22,
            "hoehle_bronze",
            var=0.5,
            maske=0.4,
        ),
        ring((0, -0.62, 0), 0.315, 0.02, 26, 6, "hoehle_bronze"),
        flamme(-0.72, 0.30, 0.052),
    ]
    for i in range(3):
        a = i * 2.094
        e = np.array([np.cos(a) * 0.31, -0.6, np.sin(a) * 0.31])
        P += [
            glied(e * (1 - t) + np.array([0, t * 0.02, 0]), 0.11, 0.008, (j % 2) * 90)
            for j, t in enumerate(np.linspace(0, 1, 9))
        ]
    P.append(rohr([(0, 0.0, 0), (0, 5, 0), (0, 10, 0)], 0.014, 5))
    write(M + "hoehle_ampel.skraw", zusammen(P))
    P = [
        flamme(0.13, 0.11, 0.017),
        drehkoerper([(0.05, 0), (0.05, 0.13), (0.03, 0.135), (0, 0.13)], 12, "hoehle_wachs", var=0.7),
    ]
    for j, (m, rr, hh) in enumerate(((9, 0.24, 0.07), (7, 0.16, 0.12))):
        for i in range(m):
            a = i * 2 * np.pi / m + j * 0.3
            u, v = np.meshgrid(np.linspace(-1, 1, 7), np.linspace(0, 1, 7), indexing="ij")
            w = 0.085 * np.sin(np.pi * np.clip(v * 0.86 + 0.14, 0, 1))
            q = 0.04 + rr * v
            X = np.stack(
                [
                    q * np.cos(a) - u * w * np.sin(a),
                    -0.01 + hh * v**1.6 + 0.03 * u * u,
                    q * np.sin(a) + u * w * np.cos(a),
                ],
                -1,
            )
            P.append(tuch(X, np.stack([0.5 + 0.5 * v, 0 * u, 0.55 + 0 * u, 0 * u], -1), "hoehle_tuch_weiss"))
    write(M + "hoehle_lotos.skraw", zusammen(P))


def glocke(r):
    """Glocke mit Buckeln und zwei Ketten, hängen am Ursprung"""
    # Glocke mit Buckeln, hängt am Ursprung
    G = [
        drehkoerper(
            [
                (0, -0.20),
                (0.45, -0.40),
                (0.55, -1.2),
                (0.70, -1.70),
                (0.80, -1.80),
                (0.84, -1.78),
                (0.78, -1.72),
                (0.66, -1.45),
                (0.60, -1.1),
                (0.56, -0.6),
                (0.52, -0.28),
                (0.42, -0.12),
                (0.18, -0.03),
                (0, -0.02),
            ],
            40,
            "hoehle_bronze",
            var=0.5,
            maske=0.55,
        )
    ]
    for h, R in ((-0.42, 0.555), (-0.52, 0.565), (-0.62, 0.575)):
        G += [kugel((R * np.cos(a), h, R * np.sin(a)), 0.032, "hoehle_bronze", 0.2) for a in np.arange(16) * np.pi / 8]
    G += [ring((0, h, 0), R, 0.016, 40, 8, "hoehle_bronze", 0.3) for h, R in ((-0.72, 0.578), (-1.32, 0.635))] + [
        ring((0, 0.07, 0), 0.10, 0.03, 16, 8, "hoehle_bronze", 0, "z")
    ]
    write(M + "hoehle_glocke.skraw", zusammen(G))
    for name, L, gl, d in (("hoehle_kette", 6.0, 0.34, 0.034), ("hoehle_kette_dick", 9.0, 1.05, 0.13)):
        write(
            M + name + ".skraw",
            zusammen(
                [
                    glied((0, -i * gl * 0.74 - gl / 2, 0), gl, d, (i % 2) * 90 + r.normal(0, 6))
                    for i in range(int(L / (gl * 0.74)))
                ]
            ),
        )
