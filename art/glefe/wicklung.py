"""Wicklung, Haarschweif und Quaste"""

import numpy as np

from held_form import nz
from orun.werk import fest, schnuere
from sdf import F


def wicklung(x0, x1, gang, r, seed, r0=0.0150):
    """Enge Lage Schnur, darüber ein Kreuzband; einzelne Gänge sitzen locker"""
    n = int((x1 - x0) / gang)
    u = np.linspace(0, n * 2 * np.pi, n * 20)
    x = x0 + (x1 - x0) * u / u[-1] + gang * 0.35 * nz(np.c_[u * 0.05, 0 * u, 0 * u + seed], 1, 2)
    h = r0 + r * 0.55 + 0.0011 * np.clip(nz(np.c_[u * 0.10, 0 * u + 3, 0 * u + seed], 1, 3), 0, 1)
    W = np.stack([x, np.cos(u) * h, np.sin(u) * h], 1)[None]
    out = [schnuere(W, r, fest(W[0].astype(F), chest=1.0), up=(1, 0, 0), seiten=6, flach=0.8, seed=seed, uvs=0.016)]
    m = max(int((x1 - x0) / 0.034), 2)
    for s_ in (-1, 1):
        u = np.linspace(0, m * 2 * np.pi, m * 40)
        h = r0 + r * 1.7 + 0.0010 * (1 + s_ * np.sin(2 * u))
        W = np.stack([x0 + (x1 - x0) * u / u[-1], np.cos(s_ * u + 1) * h, np.sin(s_ * u + 1) * h], 1)[None]
        out.append(
            schnuere(
                W,
                0.0026,
                fest(W[0].astype(F), chest=1.0),
                up=(1, 0, 0),
                seiten=7,
                flach=0.55,
                mat="o_leder",
                seed=seed + 3,
                uvs=0.016,
            )
        )
    return out


def schweif():
    """Nasser Haarschweif am Kragen und eine Quaste: liegen am Schaft nach hinten an"""
    g = np.random.RandomState(8)
    n = 1500
    k = 9
    t = np.linspace(0, 1, k)
    a = g.uniform(0, 2 * np.pi, n)
    b = np.round(a / (2 * np.pi) * 15 + g.normal(0, 0.22, n)) / 15 * 2 * np.pi
    L = g.uniform(0.06, 0.17, n) * (1 - 0.25 * (np.cos(b) > 0.4))
    w = a[:, None] * (1 - t**0.6) + (b[:, None] + 0.5 * np.sin(b * 3)[:, None] * t) * t**0.6
    r = (
        0.0175
        + (0.0065 * np.sin(np.pi * np.minimum(t * 1.15, 1)) + 0.004 * t)[None] * g.uniform(0.3, 1.5, (n, 1))
        + 0.014 * (np.sin(b * 5) * 0.5 + 0.5)[:, None] * t**2
    )
    P = np.stack([0.448 - L[:, None] * t, np.cos(w) * r, np.sin(w) * r], -1)
    return schnuere(
        P,
        0.00075 * g.uniform(0.6, 1.2, (n, 1)) * (1 - t**3 * 0.8)[None],
        fest(P[:, 0].astype(F), chest=1.0),
        up=(0.1, 0.2, 1),
        seiten=3,
        mat="o_quaste",
        seed=2,
    )
