"""Höhe, auf der Füße stehen"""

import struct

import numpy as np

from hoehle_form import STUFEN, TREPPE, boden, rn, weg_w, weg_x, weg_y
from sdf import st
from .ausgabe import SPIEL


def grundhoehe(x, z):
    d = np.abs(x - weg_x(z)) / weg_w(z)
    return (
        weg_y(z)
        + 0.10 * rn(x, z, 0.35, 3, 1)
        + 0.045 * rn(x, z, 1.3, 3, 2)
        + 0.30 * st(0.62, 1.15, d) * (1 + 0.6 * rn(x, z, 0.6, 3, 6))
        - 0.03
        + 0.012 * rn(x, z, 5.0, 3, 4)
    )


def treppe_y(z):
    return np.clip(np.ceil((z - TREPPE[1]) / (TREPPE[0] - TREPPE[1]) * STUFEN), 0, STUFEN) * 3 / STUFEN


def gehhoehe(x, z):
    """Worauf Füße stehen"""
    r = np.hypot(x, z)
    y = np.where(z > 26.6, grundhoehe(x, z), boden(x, z))
    y = np.where(
        (z > TREPPE[1] - 0.4) & (z <= 26.6) & (np.abs(x) < 5),
        treppe_y(z) * 0.0 + 3 * np.clip((z - TREPPE[1] + 0.15) / (TREPPE[0] - TREPPE[1]), 0, 1),
        y,
    )
    return np.where(r < 20.9, 0, y)


def hoehen():
    a = np.arange(-112, 112.01, 0.25)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = gehhoehe(X, Z).astype("<f4")
    open(SPIEL + "hoehle.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -112.0, 0.25) + Y.tobytes())
    r = np.hypot(X, Z)
    print("Höhen", Y.shape, "Arena", Y[r < 20].min(), Y[r < 20].max(), flush=True)
