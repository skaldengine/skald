"""Steinbrücke über den Fluss"""

import numpy as np
from dorf import X, ab, fuge, tl
from plan import BRUECKE, bruecke_y
from sdf import cone, noise, smin, st
from werkstoff import hsh, quader, rau


# ---------------- Brücke: Bogen über dem Eis, Länge entlang x, y = 0 auf Straßenhöhe
def bruecke():
    Lh = BRUECKE[2] + 1.6
    deckh = lambda x: bruecke_y(x + BRUECKE[0])

    def f(p):
        x, y, z = X(p)
        deck = deckh(x)
        hx = ab(x) - Lh
        r = np.hypot(x, (y + 2.75) * 1.62)
        bog = r - 5.35
        d = np.maximum(np.maximum(hx, ab(z) - 2.25), -4.2 - y)
        d, _ = quader(d, np.where(ab(z) > 2.2, x, z + 3), y, 5, 0.60, 0.33, 0.032)
        d = np.maximum(np.maximum(d, y - deck), -bog)
        w = np.arctan2((y + 2.75) * 1.62, x) * 180 / np.pi / 7.2
        i = np.floor(w)
        fr = np.minimum(w - i, 1 - w + i) * 0.65
        ring = (
            np.maximum(ab(bog - 0.24) - 0.24, ab(z) - 2.33)
            + 0.032 * np.exp(-((fr / 0.014) ** 2))
            + (hsh(i, np.sign(z)) - 0.5) * 0.03
        )
        d = np.minimum(d, np.maximum(ring, -3.9 - y))
        for sx in (-1, 1):
            d = smin(
                d, np.maximum((ab(x - sx * 6.6) + ab(z) * 0.62) - 2.75, np.maximum(y + 0.65, -4.2 - y)) * 0.8, 0.03
            )  # Eisbrecher
        q = ab(z) - 2.06
        br = np.maximum(np.maximum(ab(q) - 0.19, hx), np.maximum(deck - 0.2 - y, y - deck - 0.72))
        br, _ = quader(br, x, y - deck, 9, 0.72, 0.36, 0.028)
        kap = np.maximum(np.maximum(ab(q) - 0.265, hx - 0.05), ab(y - deck - 0.77) - 0.075) + 0.022 * fuge(
            x, 0.95, 0.012
        )
        d = np.minimum(d, np.minimum(br, kap))
        u = ab(x) - Lh + 0.1
        d = np.minimum(d, np.maximum(np.maximum(ab(u), ab(q)) - 0.34, np.maximum(y - 1.25, -1 - y)))
        d = np.minimum(d, np.maximum(np.maximum(ab(u), ab(q)) * 0.72 + (y - 1.25) * 0.69 - 0.30, 1.2 - y))
        return rau(d, p, 61, 0.017)

    def pflaster(p):
        x, y, z = X(p)
        j = np.floor(x / 0.31)
        u = z / 0.36 + 0.5 * (j % 2)
        i = np.floor(u)
        e = np.minimum(np.minimum(x / 0.31 - j, 1 - x / 0.31 + j) * 0.31, np.minimum(u - i, 1 - u + i) * 0.36)
        return np.maximum(
            np.maximum(
                ab(y - deckh(x) - 0.02) - 0.05 + 0.05 * np.exp(-((e / 0.03) ** 2)) + 0.02 * (hsh(i, j) - 0.5),
                ab(z) - 1.86,
            ),
            ab(x) - Lh,
        ) + 0.004 * noise(p, 9, 3)

    r = np.random.RandomState(3)
    Z = []
    for k in range(46):
        sg = r.choice([-1, 1])
        a = r.uniform(0.5, 2.64)
        Z.append(
            (
                5.2 * np.cos(a),
                -2.75 + 5.2 * np.sin(a) / 1.62,
                r.uniform(0.25, 1.0) * np.sin(a),
                sg * r.uniform(1.5, 2.3),
                r.uniform(0.03, 0.06),
            )
        )
    zapf = lambda p: (
        np.minimum.reduce([cone(p, (a, b + 0.1, z), (a, b - l, z), q, 0.004) for a, b, l, z, q in Z])
        + 0.004 * np.sin(p[:, 1] * 50 + noise(p, 5) * 3)
    )
    sn = lambda P, N, C: C.__setitem__((slice(None), 1), st(0.45, 0.85, N[:, 1] + noise(P, 2, 3, seed=9) * 0.3) * 0.95)
    return [
        tl(f, (-Lh - 0.4, -4.2, -2.9), (Lh + 0.4, 2.4, 2.9), 0.0170, "ruin", sn),
        tl(
            pflaster,
            (-Lh, -0.3, -1.95),
            (Lh, 1.3, 1.95),
            0.0120,
            "stein",
            lambda P, N, C: C.__setitem__(
                (slice(None), 1), 0.8 * st(-0.1, 0.35, noise(P, 1.1, 4, seed=2) + 0.45 * st(0.6, 1.7, ab(P[:, 2])))
            ),
        ),
        tl(zapf, (-5.6, -2.7, -2.5), (5.6, 0.9, 2.5), 0.0080, "ice"),
    ]
