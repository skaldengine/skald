"""Banner und Gebetsfahnen"""

import numpy as np

from sdf import noise
from skraw import write
from .koerper import rohr, tuch, zusammen
from .lichter import M


def banner():
    """Banner: langes Tuch, ausgefranst, mit Löchern"""
    for k, mat in enumerate(("hoehle_tuch_rot", "hoehle_tuch_blau")):
        b, L = 1.1, 8.5 - 1.5 * k
        u, v = np.meshgrid(np.linspace(-1, 1, 72), np.linspace(0, 1, 300), indexing="ij")
        x = u * b * (1 - 0.05 * v)
        f = (
            0.16 * np.sin(u * 5 + v * 3) * (0.3 + v)
            + 0.10 * np.sin(u * 11 + 1 + v * 2) * (0.4 + 0.6 * v)
            + 0.35 * np.sin(v * 4) * v * 0.4
        )
        rn = lambda a, c, q, s: noise(np.stack([a, c, 0 * a], -1).reshape(-1, 3), q, 4, 0.6, s).reshape(a.shape)
        da = (v < 0.90 + 0.10 * rn(u * b * 3, 0 * u, 1.3, k) - 0.05 * np.abs(np.sin(u * 9))) & (
            rn(x, v * L, 1.6, k + 4) > -0.52 + 0.30 * v
        )
        r_ = np.hypot(u * b, (v - 0.30) * L)
        w_ = np.arctan2(u * b, (v - 0.30) * L)
        zei = (
            (np.abs(r_ - 0.78) < 0.055)
            | ((np.abs(np.sin(w_ * 1.5 + r_ * 4.2)) < 0.30) & (r_ < 0.70) & (r_ > 0.12))
            | (r_ < 0.09)
        )
        borte = (
            (np.abs(np.abs(u) - 0.90) < 0.045)
            | (np.abs(v - 0.035) < 0.008)
            | (np.abs(v - 0.60) < 0.006)
            | (
                (np.abs(((v * L * 1.6 + np.abs(u) * 0.8) % 1) - 0.5) < 0.12)
                & (np.abs(v - 0.70) < 0.06)
                & (np.abs(u) < 0.86)
            )
        )
        X = np.stack([x, -v * L, f], -1)
        col = np.stack([0.75 + 0.25 * np.cos(f * 9), 0 * u, 0.5 + 0 * u, 0.35 * v**1.4], -1)
        gold = zei | borte
        write(
            M + f"hoehle_banner{k}.skraw",
            zusammen(
                [
                    tuch(X, col, mat, da),
                    *[tuch(X + [0, 0, e], col, "hoehle_tuch_gelb", da & gold) for e in (0.012, -0.012)],
                    rohr([(-1.25, 0.03, 0), (-0.4, 0.04, 0), (0.4, 0.04, 0), (1.25, 0.03, 0)], 0.045, 8),
                ]
            ),
        )


def fahnen(r):
    """Gebetsfahnen an durchhängender Schnur, entlang x von 0 bis L"""
    F5 = ["hoehle_tuch_blau", "hoehle_tuch_weiss", "hoehle_tuch_rot", "hoehle_tuch_gruen", "hoehle_tuch_gelb"]
    for k, (L, tief) in enumerate(((14.0, 1.9), (24.0, 3.6), (54.0, 7.5))):
        s = np.linspace(0, 1, 60)
        y = lambda t: -4 * tief * t * (1 - t)
        P = [rohr(np.stack([s * L, y(s), 0 * s], 1), 0.014, 5, "hoehle_seil", (1, 0, 0.5, 0))]
        t = 0.015
        j = 0
        while t < 0.985:
            w, h = r.uniform(0.30, 0.42), r.uniform(0.38, 0.55)
            if r.random() > 0.08:
                u, v = np.meshgrid(np.linspace(0, 1, 5), np.linspace(0, 1, 6), indexing="ij")
                X = t * L + u * w
                da = r.random(u.shape) > 0.04
                P.append(
                    tuch(
                        np.stack(
                            [
                                X,
                                y(X / L) - v * h * (1 - 0.12 * r.random() * u),
                                0.05 * np.sin(u * 4 + j) * v + r.normal(0, 0.06) * v,
                            ],
                            -1,
                        ),
                        np.stack([0.9 + 0 * u, 0 * u, np.full(u.shape, r.random()), 0.10 * v], -1),
                        F5[j % 5],
                        da if r.random() < 0.3 else None,
                    )
                )
            t += (w + r.uniform(0.02, 0.09)) / L
            j += 1
        write(M + f"hoehle_fahnen{k}.skraw", zusammen(P))
