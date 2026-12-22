"""Rumpf aus Querschnitten, Bleche auf einer Fläche, Faust um einen Stab"""

import numpy as np

from sdf import F, V, ball, box, cone, poly, smax, smin, uni


def trunk(prof):
    """Rumpf aus Querschnitten [(y, halbe Breite, halbe Tiefe, Mitte z)…]. Liefert f(p, Aufmaß)"""
    y, rx, rz, cz = [np.array(c, F) for c in zip(*prof)]

    def f(p, off=0.0):
        h = np.clip(p[:, 1], y[0], y[-1])
        a = np.interp(h, y, rx).astype(F) + off
        b = np.interp(h, y, rz).astype(F) + off
        x = p[:, 0] / a
        z = (p[:, 2] - np.interp(h, y, cz).astype(F)) / b
        k = (np.abs(x) ** 2.3 + np.abs(z) ** 2.3 + 1e-9) ** (1 / 2.3)
        g = np.sqrt((x / a) ** 2 + (z / b) ** 2) / np.maximum(k, 1e-4)
        d = np.where(k > 0.35, (k - 1) / np.maximum(g, 1e-3), -np.minimum(a, b) * 0.65)
        o = p[:, 1] - h
        return np.where(o == 0, d, np.sqrt(np.maximum(d, 0) ** 2 + o * o) + np.minimum(d, 0))

    return f


def plate(d, region, t=0.0045, rim=0.0045, w=0.008):
    """Blech auf der Fläche d: Dicke t, begrenzt durch region<0, mit gewulstetem Rand"""
    k = np.exp(-((np.minimum(region, 0) / w) ** 2)) * rim
    return smax(np.maximum(d - t - k, -d - 0.002 - k * 0.4), region, 0.003)


def hand(r, p, fat=1.0, plates=False):
    """Faust um einen Stab entlang z (rechte Seite). Finger umschließen den Punkt r.C"""
    q = p - r.W
    x = q @ r.d
    o = -(q @ r.inw)
    z = q[:, 2]
    L = np.stack([x, o, z], 1)  # x längs, o nach außen
    c = V(0.088, -0.020, 0)
    palm = box(L, (0.047, 0.010, 0), (0.050, 0.0155 * fat, 0.043), 0.0135)
    palm = smin(palm, cone(L, (-0.02, 0, 0), (0.03, 0.006, 0), 0.029, 0.030), 0.02)
    d = palm
    for i, zz in enumerate((-0.0335, -0.0115, 0.0105, 0.0315)):
        s = [1.0, 1.05, 1.0, 0.88][i]
        a = 0.0265 + 0.0015 * (i % 2)
        rr = 0.0105 * s * fat
        P = [
            (0.084, 0.013, zz),
            (c[0] + a * 0.93, c[1] + a * 0.62, zz * 1.03),
            (c[0] + a * 0.80, c[1] - a * 0.80, zz * 1.0),
            (c[0] - a * 0.35, c[1] - a * 1.02, zz * 0.96),
        ]
        f = poly(L, P, [rr * 1.08, rr * 1.02, rr * 0.98, rr * 0.86])
        if plates:
            for k in range(2):
                m = (np.array(P[k]) + np.array(P[k + 1])) / 2
                f = np.minimum(
                    f, box(L, m + np.array([0.002, 0.004 - 0.004 * k, 0]), (0.0135 - 0.004 * k, 0.0125, 0.0095), 0.003)
                )
        d = smin(d, f, 0.005)
    d = smin(
        d,
        poly(
            L,
            [(0.012, 0.0, -0.040), (0.045, -0.012, -0.056), (0.076, -0.036, -0.052), (0.098, -0.045, -0.030)],
            [0.0145 * fat, 0.0125 * fat, 0.0115 * fat, 0.0095 * fat],
        ),
        0.008,
    )
    if plates:
        d = np.minimum(d, box(L, (0.040, 0.030, 0), (0.036, 0.006, 0.041), 0.005) + 0.0015 * np.cos(z * 190))
        d = np.minimum(d, uni(*[ball(L, (0.082, 0.026, zz), 0.0105) for zz in (-0.0335, -0.0115, 0.0105, 0.0315)]))
    return d
