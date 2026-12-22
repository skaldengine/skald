"""Platzhalter der Glefe"""

import numpy as np

import skraw
from sdf import F, cone, ell, noise, rot, smax, smin, torus
from .werkzeug import OUT, teil


def glefe():
    # Griff bei 0, Fuß bei -0.55, Spitze bei 1.20; Schneide nach +z
    x = np.linspace(0.60, 1.20, 25)
    u = (x - 0.6) / 0.6
    zc = -0.055 + 0.16 * u**1.7 - 0.02 * np.sin(u * 3.1)
    br = 0.070 * (1 - u**2.4) ** 0.7 * (1 + 0.35 * np.exp(-(((u - 0.22) / 0.16) ** 2))) + 0.003

    def blatt(p):
        k = np.clip((p[:, 0] - 0.6) / 0.6, 0, 1)
        c = np.interp(p[:, 0], x, zc).astype(F)
        b = np.interp(p[:, 0], x, br).astype(F)
        z = (p[:, 2] - c) / b
        zahn = 0.012 * np.abs(np.sin(p[:, 0] * 62)) * np.exp(-(((z + 1.0) / 0.35) ** 2)) * (k < 0.75)
        dick = 0.0135 * (1 - k * 0.75) * np.clip(1 - np.maximum(z, 0) ** 1.6, 0.02, 1)
        return (
            smax(
                smax(np.abs(p[:, 1]) - dick, (np.abs(z) - 1) * b * 0.7 - zahn, 0.003),
                np.maximum(0.58 - p[:, 0], p[:, 0] - 1.20),
                0.004,
            )
            + noise(p, 40, 3) * 0.0012
        )

    schaft = lambda p: (
        cone(p, (-0.50, 0, 0), (0.62, 0, 0), 0.0165, 0.0150)
        + 0.0012 * np.sin(p[:, 0] * 180 + np.arctan2(p[:, 1], p[:, 2]) * 2) * ((p[:, 0] > -0.42) & (p[:, 0] < 0.30))
    )

    def bronze(p):
        d = cone(p, (0.50, 0, 0), (0.66, 0, 0.0), 0.024, 0.030)
        for a in (0.50, 0.545, 0.60, 0.655, -0.46, -0.40, 0.33):
            d = np.minimum(d, torus(p, (a, 0, 0), 0.020, 0.0065, rot("z", 90)))
        d = np.minimum(d, cone(p, (-0.46, 0, 0), (-0.55, 0, 0), 0.026, 0.006))
        return smin(d, ell(p, (0.60, 0, -0.055), (0.045, 0.014, 0.035)), 0.012) + noise(p, 60, 2) * 0.0008

    skraw.write(
        OUT + "glefe.skraw",
        [
            teil(blatt, (0.56, -0.05, -0.18), (1.22, 0.05, 0.22), 0.0032, "g_kiefer"),
            teil(schaft, (-0.53, -0.03, -0.03), (0.64, 0.03, 0.03), 0.0030, "g_schaft"),
            teil(bronze, (-0.57, -0.06, -0.11), (0.69, 0.06, 0.06), 0.0030, "g_bronze"),
        ],
    )
