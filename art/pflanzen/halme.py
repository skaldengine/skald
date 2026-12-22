"""Trockenes Gras, Stroh und Nadelstreu"""

import numpy as np

from .netz import Netz, V, blatt, rohr, weg


def gras(seed, n=150, R=0.42, H=0.62):
    """Büschel aus hohem, trockenem Gras, vom Schnee niedergedrückt"""
    r = np.random.RandomState(seed)
    B = Netz("drygrass")
    w0 = r.uniform(0, 6.28)
    for k in range(n):
        a = r.uniform(0, 6.28)
        q = r.uniform(0, 1) ** 0.7 * R
        h = H * r.uniform(0.45, 1.15) * (1 - 0.4 * q / R)
        b = a * 0.3 + w0 * 0.7 + r.normal(0, 0.6)
        blatt(
            B,
            (np.cos(a) * q, -0.04, np.sin(a) * q),
            (np.cos(b) * 0.45, 1, np.sin(b) * 0.45),
            (np.cos(b), 0.3, np.sin(b)),
            h,
            r.uniform(0.0022, 0.0042),
            6,
            r.uniform(0.15, 0.95),
            (0.55, 0, r.rand(), 0.8),
            form=lambda u: (1 - u) ** 0.55,
        )
    return [B.part()]


def stroh(seed):
    r = np.random.RandomState(seed)
    B = Netz("stroh")
    Z = Netz("twig")
    for k in range(620):
        a = r.uniform(0, 6.28)
        q = abs(r.normal()) * 0.42
        b = r.uniform(0, 6.28)
        d = V(np.cos(b), r.normal(0, 0.12), np.sin(b))
        L = r.uniform(0.04, 0.15)
        p = V(np.cos(a) * q, 0.006 + 0.045 * np.exp(-q * q * 6) * r.rand() + 0.004, np.sin(a) * q)
        rohr(B, [p, p + d * L * 0.5 + V(0, 0.004, 0), p + d * L], [0.0011, 0.0011, 0.0008], 3, (0.85, 0, r.rand(), 0))
    for k in range(14):
        a = r.uniform(0, 6.28)
        p = V(np.cos(a), 0.006, np.sin(a)) * V(r.rand(), 1, r.rand())
        rohr(
            Z,
            weg(r, p, r.normal(size=3) * V(1, 0.05, 1), r.uniform(0.08, 0.3), 6, 0.3),
            np.linspace(0.004, 0.0015, 6),
            4,
        )
    return [B.part(), Z.part()]


def nadeln(seed):
    """Was unter Bäumen auf dem Schnee liegt: Nadeln, Zweigstücke, Zapfenschuppen"""
    r = np.random.RandomState(seed)
    N, Z = Netz("nadelstreu"), Netz("twig")
    for k in range(620):
        a = r.uniform(0, 6.28)
        q = abs(r.normal()) * 0.85
        b = r.uniform(0, 6.28)
        L = r.uniform(0.012, 0.026)
        p = V(np.cos(a) * q, 0.003 + r.rand() * 0.004, np.sin(a) * q)
        d = V(np.cos(b), r.normal(0, 0.1), np.sin(b))
        rohr(N, [p, p + d * L], [0.0011, 0.0006], 3, (1, 0, r.rand(), 0))
    for k in range(34):
        a = r.uniform(0, 6.28)
        q = abs(r.normal()) * 0.85
        p = V(np.cos(a) * q, 0.006, np.sin(a) * q)
        rohr(
            Z,
            weg(r, p, r.normal(size=3) * V(1, 0.04, 1), r.uniform(0.05, 0.30), 7, 0.4),
            np.linspace(0.004, 0.0012, 7),
            5,
            (1, 0.1, 0.5, 0),
        )
    return [N.part(), Z.part()]
