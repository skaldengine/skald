"""Runde Mauern mit Fugen und das Spitzdach darauf"""

import numpy as np
from dorf import ab
from sdf import st
from werkstoff import quader


def rundturm(p, c, R, y0, y1, s, cu=0.62, cy=0.40):
    x, y, z = p[:, 0] - c[0], p[:, 1], p[:, 2] - c[1]
    r = np.hypot(x, z)
    w = np.arctan2(z, x)
    d = np.maximum(r - R * (1 + 0.10 * st(y0 + 4, y0, y)), np.maximum(y0 - y, y - y1))
    d, _ = quader(d, w * R, y, s, cu, cy, 0.035)
    kr = np.maximum(ab(r - R - 0.10) - 0.42, ab(y - y1 + 0.15) - 0.35) + 0.16 * st(
        -0.1, 0.3, np.cos(w * round(R * 5))
    ) * (y < y1 - 0.1)
    n = max(6, round(R * 2.2))
    ring = np.maximum(ab(r - R - 0.18) - 0.28, np.maximum(y1 - y, y - y1 - 1.5))
    return np.minimum(
        np.minimum(d, kr),
        np.maximum(
            ring, -np.maximum(ab(np.mod(w / (2 * np.pi) * n, 1) - 0.5) * 2 * np.pi * R / n - 0.42, y1 + 0.75 - y)
        ),
    )


def spitzdach(p, c, R, y0, h):
    x, y, z = p[:, 0] - c[0], p[:, 1] - y0, p[:, 2] - c[1]
    k = np.clip(1 - y / h, 0, 1)
    return np.maximum((np.hypot(x, z) - R * k**0.92) * 0.9, np.maximum(-y, y - h))
