"""Höhe, auf der Füße stehen"""

import numpy as np

from gang.form import bodenhoehe
from hoehle_form import STUFEN, TREPPE, boden


def treppe_y(z):
    return np.clip(np.ceil((z - TREPPE[1]) / (TREPPE[0] - TREPPE[1]) * STUFEN), 0, STUFEN) * 3 / STUFEN


def gehhoehe(x, z):
    """Worauf Füße stehen"""
    r = np.hypot(x, z)
    y = boden(x, z)
    m = z > 26.6
    y[m] = bodenhoehe(x[m], z[m])[0]
    y = np.where(
        (z > TREPPE[1] - 0.4) & (z <= 26.6) & (np.abs(x) < 5),
        treppe_y(z) * 0.0 + 3 * np.clip((z - TREPPE[1] + 0.15) / (TREPPE[0] - TREPPE[1]), 0, 1),
        y,
    )
    return np.where(r < 20.9, 0, y)
