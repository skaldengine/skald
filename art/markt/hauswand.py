"""Was an Häusern lehnt und hängt: Besen, Haufen am Eck, Eiszapfen"""

import numpy as np

from dorf import X, ab, fuge, tl, varia
from sdf import F, V, cone, noise, rot, smin, st
from .waren import korb
from .werkzeug import bretter, stange, strick, viele


def besen():
    """Reisigbesen, Schaufel und Leiter, lehnen an einer Wand (−z)"""
    r = np.random.RandomState(2)
    R = [
        (
            (-0.55 + r.normal() * 0.018, 0.52, 0.36 + r.normal() * 0.012),
            (-0.55 + r.normal() * 0.085, 0.02 + r.uniform(0, 0.06), 0.44 + r.normal() * 0.05),
        )
        for _ in range(46)
    ]

    def f(p):
        d = np.minimum(
            stange(p, (-0.55, 0.40, 0.38), (-0.62, 1.75, 0.06), 0.016, 3, 0.012),
            stange(p, (0.02, 0.45, 0.33), (0.10, 1.70, 0.05), 0.018, 5, 0.01),
        )
        q = (p - V(0.0, 0.22, 0.385)) @ rot("x", -14)
        d = np.minimum(
            d, np.maximum(np.maximum(ab(q[:, 0]) - 0.14, ab(q[:, 1]) - 0.23), ab(q[:, 2] - 0.6 * q[:, 0] ** 2) - 0.012)
        )
        for sx in (0.50, 0.92):
            d = np.minimum(d, stange(p, (sx, 0, 0.62), (sx + 0.03, 3.1, 0.05), 0.032, int(sx * 10), 0.02))
        for i in range(8):
            y = 0.28 + 0.36 * i
            d = np.minimum(
                d,
                stange(
                    p,
                    (0.46, y + 0.01 * np.sin(i * 3), 0.62 - 0.184 * y),
                    (0.99, y + 0.012 * np.sin(i * 5), 0.62 - 0.184 * y),
                    0.019,
                    i,
                    0.004,
                ),
            )
        return d

    reis = lambda p: viele(
        p,
        [
            (
                (np.add(a, b) / 2).astype(F),
                0.3,
                lambda q, a=a, b=b: cone(q, np.subtract(a, b) / 2, np.subtract(b, a) / 2, 0.0045, 0.002),
            )
            for a, b in R
        ],
        0.05,
    )
    band = lambda p: np.minimum(
        strick(p, (-0.553, 0.47, 0.375), (0, 0.97, -0.23), 0.028, 5, 0.006),
        strick(p, (-0.553, 0.36, 0.39), (0, 0.97, -0.23), 0.040, 4, 0.006),
    )
    return [
        tl(f, (-0.85, 0, 0), (1.1, 3.15, 0.7), 0.0062, "altes_holz", varia()),
        tl(reis, (-0.9, 0, 0.2), (-0.2, 0.56, 0.7), 0.0036, "twig"),
        tl(band, (-0.65, 0.3, 0.3), (-0.45, 0.55, 0.5), 0.0034, "grip"),
    ]


def zeug():
    """Haufen am Hauseck: Eimer, Körbe, Seilrolle, Bretter, Krug, alles halb eingeschneit"""

    def eimer(q):
        x, y, z = X(q)
        r_ = np.hypot(x, z)
        R_ = 0.13 + 0.035 * y / 0.27
        w = np.arctan2(z, x)
        d = np.maximum(
            ab(r_ - R_) - 0.011, np.maximum(-y, y - 0.27 - 0.006 * np.sin(np.floor(w * 3.2) * 5))
        ) + 0.004 * fuge(w * 0.14, 0.044, 0.003)
        return np.minimum(
            np.minimum(d, np.maximum(r_ - R_, ab(y - 0.02) - 0.012)),
            np.minimum.reduce(
                [np.maximum(ab(r_ - 0.13 - 0.035 * h / 0.27 - 0.013) - 0.004, ab(y - h) - 0.013) for h in (0.06, 0.21)]
            ),
        )

    def holz(p):
        d = viele(
            p,
            [
                ((-0.38, 0.02, 0.15), 0.3, eimer),
                ((0.15, 0.05, 0.42), 0.35, lambda q: eimer((q - V(0, 0.10, 0)) @ rot("z", 78))),
            ],
            0.2,
        )
        return np.minimum(
            d,
            bretter(
                (p - V(0.35, 0.10, -0.1)) @ rot("z", 6) @ rot("y", 9),
                -0.75,
                0.75,
                [
                    (-0.12, 0.08, 0, 0.02, 0.0, 0.1),
                    (0.06, 0.075, 0.012, -0.03, 0.1, 0),
                    (-0.05, 0.085, 0.045, 0.02, -0.1, 0.15),
                ],
                0.014,
                4,
            ),
        )

    seil = lambda p: np.minimum.reduce(
        [
            (
                lambda q: (
                    np.hypot(np.hypot(q[:, 0], q[:, 2]) - 0.12 - 0.010 * np.sin(i * 2.1), q[:, 1])
                    - 0.012
                    - 0.0016 * np.sin(np.arctan2(q[:, 2], q[:, 0]) * 60 + q[:, 1] * 200)
                )
            )((p - V(-0.05 + 0.008 * np.sin(i), 0.16 + 0.021 * i, -0.10)) @ rot("x", 3 * np.sin(i)))
            for i in range(5)
        ]
    )
    s = lambda p: (
        np.maximum(
            p[:, 1]
            - 0.06
            - 0.10
            * np.exp(-((p[:, 0] / 0.7) ** 2 + ((p[:, 2] - 0.1) / 0.42) ** 2) * 1.2)
            * (1 + 0.5 * noise(p, 2.4, 3)),
            -0.1 - p[:, 1],
        )
        * 0.8
    )
    ko = lambda p: viele(
        p, [((-0.72, 0.02, -0.12), 0.3, korb(0.20, 0.20)), ((-0.70, 0.20, -0.10), 0.3, korb(0.17, 0.16))], 0.1
    )
    return [
        tl(holz, (-0.7, -0.02, -0.5), (1.3, 0.5, 0.8), 0.0062, "altes_holz", varia()),
        tl(seil, (-0.3, 0.1, -0.3), (0.2, 0.32, 0.1), 0.0042, "grip"),
        tl(ko, (-1.0, 0, -0.4), (-0.4, 0.42, 0.2), 0.0045, "korb", varia()),
        tl(s, (-1.2, -0.1, -0.7), (1.4, 0.4, 0.9), 0.016, "schneedecke"),
    ]


def zapfenreihe(s, L=2.4):
    """Eiszapfen an der Traufe, entlang x, hängen von y = 0"""
    r = np.random.RandomState(s)
    Z = []
    x = -L / 2 + 0.03
    while x < L / 2:
        l = 0.05 + 0.52 * r.beta(1.2, 3.2) * (1.3 + np.sin(x * 3 + s))
        Z.append((x, r.uniform(-0.02, 0.02), l, 0.010 + 0.026 * l**0.6))
        x += r.uniform(0.022, 0.085)
    f = lambda p: (
        smin(
            viele(
                p,
                [
                    (
                        (a, 0, b),
                        0.06,
                        lambda q, l=l, w=w: (
                            cone(q, (0, 0.01, 0), (0.012 * np.sin(l * 50), -l, 0.010), w, 0.0022) * 0.95
                        ),
                    )
                    if l < 0.06
                    else (
                        (a, -l / 2, b),
                        max(l / 2 + 0.05, 0.1),
                        lambda q, l=l, w=w: (
                            lambda q2: cone(q2, (0, 0.01, 0), (0.012 * np.sin(l * 50), -l, 0.010), w, 0.0022)
                        )(q - V(0, l / 2, 0)),
                    )
                    for a, b, l, w in Z
                ],
                0.08,
                0.5,
            ),
            np.maximum(
                np.hypot(p[:, 1] - 0.012, p[:, 2]) - 0.026 - 0.010 * np.sin(p[:, 0] * 9 + s), ab(p[:, 0]) - L / 2
            ),
            0.04,
        )
        + 0.0028 * np.sin(p[:, 1] * 85 + noise(p, 7) * 3) * st(0, -0.1, p[:, 1])
        + 0.0012 * noise(p, 40, 2)
    )
    return [tl(f, (-L / 2 - 0.05, -0.95, -0.09), (L / 2 + 0.05, 0.07, 0.09), 0.0048, "zapfeneis")]
