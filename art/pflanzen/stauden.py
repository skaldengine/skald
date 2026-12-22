"""Beerenstrauch, Schilf und Farn"""

import numpy as np

from .netz import Netz, V, blatt, kugel, nrm, rohr, weg


def strauch(seed, H, beeren):
    r = np.random.RandomState(seed)
    Z, B, L_ = Netz("twig"), Netz("beere"), Netz("laub")
    for k in range(17):
        a = k * 2.4 + r.normal(0, 0.3)
        L = H * r.uniform(0.65, 1.1)
        q = weg(
            r,
            (np.cos(a) * 0.06, -0.08, np.sin(a) * 0.06),
            (np.cos(a) * 0.62, 1, np.sin(a) * 0.62),
            L,
            14,
            0.35,
            (0, -0.35, 0),
        )
        w = np.linspace(0, 1, 14)
        rohr(Z, q, 0.0075 * H * (1 - w) + 0.003, 6, (1, 0, 0.5, 0), 0.05 * w)
        for m in range(13):
            e = q[r.randint(4, 14)]
            q2 = weg(
                r,
                e,
                r.normal(size=3) + V(np.cos(a) * 0.6, 0.7, np.sin(a) * 0.6),
                r.uniform(0.18, 0.55) * H,
                8,
                0.4,
                (0, -0.4, 0),
            )
            rohr(Z, q2, np.linspace(0.0036, 0.0013, 8), 4, (1, 0, r.rand(), 0), 0.10 + 0.1 * np.linspace(0, 1, 8))
            for g in range(4):
                e2 = q2[r.randint(2, 8)]
                d = nrm(r.normal(size=3) + V(0, 0.3, 0))
                l = r.uniform(0.05, 0.16) * H
                rohr(
                    Z,
                    [e2, e2 + d * l * 0.5, e2 + d * l + V(0, -0.01, 0)],
                    [0.0016, 0.0013, 0.0008],
                    3,
                    (1, 0.1, r.rand(), 0),
                    [0.2, 0.22, 0.25],
                )
                if beeren and r.rand() < 0.55:
                    for _ in range(r.randint(2, 6)):
                        kugel(
                            B, e2 + d * l + r.normal(size=3) * 0.016, r.uniform(0.0065, 0.0095), (1, 0, r.rand(), 0.25)
                        )
                elif r.rand() < 0.20:
                    blatt(
                        L_,
                        e2 + d * l,
                        d + V(0, -0.4, 0),
                        r.normal(size=3),
                        r.uniform(0.03, 0.06),
                        0.012,
                        3,
                        0.5,
                        (1, 0, r.rand(), 0.4),
                    )
    return [x for x in (Z.part(), B.part(), L_.part()) if x]


def schilf(seed):
    """Schilf und Rohrkolben, trocken, 1–1.9 m"""
    r = np.random.RandomState(seed)
    H, B, K = Netz("schilf"), Netz("schilf"), Netz("kolben")
    for k in range(64):
        a = r.uniform(0, 6.28)
        q0 = r.uniform(0, 1) ** 0.6 * 0.62
        p = V(np.cos(a) * q0, -0.25, np.sin(a) * q0)
        h = r.uniform(0.9, 1.95)
        kn = r.rand() < 0.13
        q = weg(r, p, (r.normal() * 0.13, 1, r.normal() * 0.13), h * (0.6 if kn else 1) + 0.25, 9, 0.12)
        w = np.linspace(0, 1, 9)
        if kn:
            d = nrm(r.normal(size=3) * V(1, 0.15, 1) + V(0, -0.35, 0))
            q = np.concatenate([q, q[-1] + d * np.linspace(0.05, h * 0.4, 5)[:, None]])
            w = np.linspace(0, 1, len(q))
        c = r.rand()
        rohr(H, q, 0.0050 * (1 - 0.5 * w), 5, (0.6 + 0.4 * w[-1], 0, c, 0), 0.55 * w * w)
        if not kn and r.rand() < 0.42:
            e, d = q[-1], nrm(q[-1] - q[-3])
            s = np.linspace(0, 1, 9)
            rohr(
                K,
                e - d * 0.20 + d * (s * 0.17)[:, None],
                0.0125 * np.sin(np.pi * np.clip(s * 0.9 + 0.05, 0, 1)) ** 0.35,
                8,
                (1, 0.0, r.rand(), 0),
                np.full(9, 0.55),
            )
        elif not kn:
            for m in range(9):
                blatt(
                    B,
                    q[-1] - V(0, 0.02 * m, 0),
                    r.normal(size=3) * V(1, 0, 1) * 0.4 + V(0.35, 0.7, 0.1),
                    r.normal(size=3),
                    r.uniform(0.08, 0.17),
                    0.0045,
                    3,
                    0.5,
                    (1, 0.1, c, 0.7),
                )
        for m in range(r.randint(1, 5)):
            e = q[r.randint(1, 6)]
            b = r.uniform(0, 6.28)
            blatt(
                B,
                e,
                (np.cos(b) * 0.5, 1, np.sin(b) * 0.5),
                (np.cos(b), 0.4, np.sin(b)),
                r.uniform(0.4, 0.95),
                r.uniform(0.006, 0.012),
                7,
                r.uniform(0.3, 1.1),
                (0.85, 0, r.rand(), 0.6),
                form=lambda u: (1 - u) ** 0.6 * np.minimum(1, u * 8 + 0.4),
            )
    return [H.part(), B.part(), K.part()]


def farn(seed):
    r = np.random.RandomState(seed)
    Z, B = Netz("twig"), Netz("farn")
    for k in range(13):
        a = k * 2.4 + r.normal(0, 0.25)
        L = r.uniform(0.45, 0.8)
        q = weg(r, (0, -0.03, 0), (np.cos(a) * 0.7, 1, np.sin(a) * 0.7), L, 22, 0.10, (0, -1.15, 0))
        w = np.linspace(0, 1, 22)
        rohr(Z, q, 0.0032 * (1 - w) + 0.0008, 4, (1, 0, 0.5, 0), 0.25 * w)
        s = nrm(np.cross(q[10] - q[8], V(0, 1, 0)))
        for j in range(3, 22):
            for m in (-1, 1):
                l = 0.17 * np.sin(np.pi * min(1, (j / 22) ** 0.8 * 0.9 + 0.14)) * r.uniform(0.8, 1.1)
                t = nrm(q[j] - q[j - 1])
                blatt(
                    B,
                    q[j],
                    s * m + t * 0.45 + V(0, r.normal(0, 0.12) - 0.12, 0),
                    np.cross(s, t) * m,
                    l,
                    0.013,
                    5,
                    0.25,
                    (1, 0, 0.4 * r.rand() + 0.3 * (k % 3) / 2, 0.5),
                    form=lambda u: (1 - u) ** 0.8 * (0.62 + 0.38 * np.abs(np.sin(u * 22))),
                )
    return [Z.part(), B.part()]
