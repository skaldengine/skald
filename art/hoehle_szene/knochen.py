"""Drachengerippe und die Ketten, an denen es hängt"""

import numpy as np
from scipy.interpolate import CubicSpline

from .buch import gier, strahl


def gerippe(r, ding):
    """Drachengerippe: Wirbel auf einer Bahn von der Öffnung um die rechte Säule bis über den Thron"""
    B = np.array(
        [
            (27, 60, -27),
            (19, 47, -29),
            (15.5, 39, -25),
            (19, 34.5, -16.5),
            (27, 31.5, -15),
            (33, 29.5, -21),
            (32, 28.5, -29),
            (25, 28.5, -34),
            (16, 29.5, -37.5),
            (6, 30, -41),
            (-4, 27.5, -42.5),
            (-13, 24.5, -41),
            (-18.5, 22, -36),
            (-17, 20.8, -30),
            (-11.5, 20.6, -28.5),
            (-5.5, 20.9, -31.5),
            (-1.8, 22.5, -38.5),
            (0, 21.5, -40),
            (0, 19.6, -38.5),
        ],
        float,
    )
    u = np.r_[0, np.cumsum(np.linalg.norm(np.diff(B, axis=0), axis=1))]
    C = CubicSpline(u, B)
    f = np.linspace(0, u[-1], 4000)
    P = C(f)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    kopf = P[-1]
    s = L[-1] - 1.8
    k = 0
    while s > 0:
        t = 1 - s / L[-1]
        g = 1.7 + 2.1 * np.sin(np.pi * np.clip(t * 1.12 + 0.06, 0, 1)) ** 0.8 * (1 - 0.75 * t**3)
        q = np.array([np.interp(s, L, P[:, i]) for i in range(3)])
        v = np.array([np.interp(min(s + 0.3, L[-1]), L, P[:, i]) - np.interp(s - 0.3, L, P[:, i]) for i in range(3)])
        v /= np.linalg.norm(v)
        yaw = gier(v)
        nick = np.degrees(np.arcsin(v[1]))
        if r.random() > 0.035:
            ding(
                "hoehle_wirbel",
                q + r.normal(0, 0.04, 3),
                yaw + r.normal(0, 3),
                g,
                nick + r.normal(0, 3),
                r.normal(0, 5),
                tags=["gerippe"],
            )
        if 0.06 < t < 0.62 and k % 1 == 0:
            m = "hoehle_rippe0" if 0.12 < t < 0.5 else "hoehle_rippe1"
            for sd in (0, 180):
                if r.random() > 0.10:
                    w = np.radians(yaw + sd)
                    seite = np.array([np.cos(w), 0, -np.sin(w)])
                    ding(
                        m,
                        q + seite * 0.22 * g - np.array([0, 0.16 * g, 0]),
                        yaw + sd + r.normal(0, 4),
                        g * 0.42 * r.uniform(0.9, 1.05),
                        (nick if sd == 0 else -nick) + r.normal(0, 3),
                        r.normal(0, 4),
                        tags=["gerippe"],
                    )
        s -= g * 0.83
        k += 1
    ding("hoehle_schaedel", kopf, 176, 1.75, -13, 4, name="schaedel", tags=["gerippe"])
    print("Wirbel", k, "Länge", L[-1].round())


def ketten(r, ding):
    """Ketten halten Schädel und Bögen"""
    for x, y, z, m in (
        (-3.4, 21.5, -35.5, 1.3),
        (3.4, 21.5, -35.5, 1.3),
        (0, 18.5, -26.5, 1),
        (0, 30, -40.5, 1),
        (-16.5, 23.5, -38.5, 1),
        (17, 28.5, -29.5, 1),
        (-9, 22, -29, 0.9),
    ):
        p, n, t = strahl((x, y, z), (0, 1, 0))
        y1 = p[0, 1]
        while y1 > y + 1:
            ding("hoehle_kette_dick", (x, y1, z), r.uniform(0, 90), (m, min(1.0, (y1 - y) / 9) * 1.0, m))
            y1 -= 8.7
