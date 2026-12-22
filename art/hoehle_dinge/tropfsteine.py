"""Zapfen, Säulen und Stümpfe aus Tropfstein"""

import numpy as np

from sdf import noise, smin
from .werkstatt import fest


def stein():
    sint = lambda P, N: 0.55 + 0.6 * noise(P, (0.6, 0.1, 0.6), 3, 0.5, 7)

    def zapfen(name, L, r, s, h, viele):
        q = np.random.default_rng(s)
        K = [(0, 0, L, r)] + [
            (q.normal(0, r * 1.1), q.normal(0, r * 1.1), L * q.uniform(0.25, 0.75), r * q.uniform(0.3, 0.65))
            for _ in range(viele - 1)
        ]

        def f(p):
            d = None
            y = -p[:, 1]
            for i, (x, z, l, R) in enumerate(K):
                t = np.clip(y / l, 0, 1)
                rr = (
                    R
                    * ((1 - t) ** 0.8 * (0.62 + 0.5 * np.exp(-t * 7)) + 0.02)
                    * (1 + 0.07 * np.sin(y * 5.1 / (0.35 + R) + 2.5 * noise(p, 0.5, 2, 0.5, i)))
                )
                e = np.sqrt((p[:, 0] - x - 0.12 * R * np.sin(y * 0.9 / R)) ** 2 + (p[:, 2] - z) ** 2) - rr
                a = np.arctan2(p[:, 2] - z, p[:, 0] - x)
                e = np.maximum((e + 0.07 * R * np.sin(a * 7 + 6 * noise(p, 0.8, 2)) * (1 - t)) * 0.8, y - l)
                d = e if d is None else smin(d, e, 0.5 * r)
            return np.maximum(d + 0.10 * r * noise(p, (0.9 / r, 0.35 / r, 0.9 / r), 4, 0.5, s), p[:, 1] - 0.6 * r)

        fest(
            name,
            f,
            (-r * 3.4, -L - 0.3, -r * 3.4),
            (r * 3.4, r * 0.7, r * 3.4),
            h,
            "hoehle_sinter",
            sint,
            R=(0.1, 0.3, 0.9),
            grow=2.4,
        )

    for a in (
        ("hoehle_zapfen0", 5.0, 0.75, 1, 0.055, 4),
        ("hoehle_zapfen1", 7.5, 0.8, 2, 0.06, 6),
        ("hoehle_zapfen2", 3.0, 0.55, 3, 0.045, 8),
        ("hoehle_zapfen3", 6.0, 1.3, 4, 0.07, 9),
        ("hoehle_zapfen4", 9.0, 1.15, 5, 0.075, 3),
    ):
        zapfen(*a)

    def vorhang(p):
        """Sinterfahne: dünne gewellte Platte"""
        x, y, z = p.T
        z = z - 0.55 * np.sin(x * 1.25) - 0.22 * np.sin(x * 3.3 + 1)
        u = -y
        l = 3.4 + 1.3 * noise(np.stack([x, 0 * u, 0 * u], 1), 0.8, 3) - 0.35 * np.abs(x)
        d = (
            np.abs(z)
            - 0.10
            - 0.18 * np.exp(-np.maximum(u, 0) * 1.2)
            - 0.06 * np.abs(np.sin(x * 6 + 2 * noise(p, 0.6, 2)))
        ) * 0.6
        return np.maximum(np.maximum(np.maximum(d, (u - l) * 0.7), y - 0.4), np.abs(x) - 3.4) + 0.03 * noise(
            p, (2.5, 0.7, 2.5), 3
        )

    fest(
        "hoehle_vorhang",
        vorhang,
        (-3.6, -5.4, -1.4),
        (3.6, 0.6, 1.4),
        0.05,
        "hoehle_sinter",
        sint,
        R=(0.1, 0.3, 0.9),
        grow=2.6,
    )

    def stumpf(name, H, r, s, h):
        q = np.random.default_rng(s)
        K = [(0, 0, H, r)] + [
            (q.normal(0, r * 1.3), q.normal(0, r * 1.3), H * q.uniform(0.2, 0.6), r * q.uniform(0.35, 0.7))
            for _ in range(4)
        ]

        def f(p):
            d = None
            y = p[:, 1]
            for i, (x, z, l, R) in enumerate(K):
                t = np.clip(y / l, 0, 1)
                rr = (
                    R
                    * (0.55 * (1 - t) ** 0.35 + 0.55 * np.exp(-t * 5) + 0.05)
                    * (1 + 0.10 * np.sin(y * 7 / (0.4 + R) + i))
                )
                e = np.maximum((np.hypot(p[:, 0] - x, p[:, 2] - z) - rr) * 0.75, y - l)
                d = e if d is None else smin(d, e, 0.4 * r)
            return np.maximum(d + 0.08 * r * noise(p, 1.3 / r, 4, 0.5, s), -y - 0.5 * r)

        fest(
            name,
            f,
            (-r * 4, -0.5 * r, -r * 4),
            (r * 4, H + 0.2, r * 4),
            h,
            "hoehle_sinter",
            sint,
            R=(0.1, 0.3, 0.9),
            grow=2.4,
        )

    stumpf("hoehle_stumpf0", 2.6, 0.8, 11, 0.05)
    stumpf("hoehle_stumpf1", 4.6, 1.0, 12, 0.06)
