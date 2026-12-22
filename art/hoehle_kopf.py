"""Kopf eines Erleuchteten: halb geschlossene Augen, Lockenhaar mit Scheitelwulst, lange Ohren. Kinn bei y −1, Scheitel
bei 1, blickt nach −z"""

import numpy as np

from sdf import F, V, ball, ell, limb, ln, poly, rot, smax, smin, st


def spiegel(p):
    q = p.copy()
    q[:, 0] = np.abs(q[:, 0])
    return q


def gesicht(p):
    q = spiegel(p)
    d = ell(q, (0, 0.30, 0.12), (0.78, 0.82, 0.90))
    d = smin(d, ell(q, (0, -0.24, -0.10), (0.68, 0.80, 0.70)), 0.25)
    d = smin(d, ell(q, (0, -0.80, -0.48), (0.24, 0.19, 0.22)), 0.28)
    d = smin(d, ell(q, (0.36, -0.33, -0.44), (0.29, 0.33, 0.27)), 0.22)
    d = smin(
        d, limb(q, (0, -0.7, 0.12), (0, -1.75, 0.22), [(0, 0.44), (0.5, 0.42), (1, 0.58)]), 0.16
    )  # Hals mit drei Falten
    for y in (-1.10, -1.24, -1.40):
        d = d + 0.030 * np.exp(-(((p[:, 1] - y - 0.10 * (p[:, 2] + 0.2)) / 0.022) ** 2)) * st(-0.9, -1.02, p[:, 1])
    d = smax(d, -ell(q, (0.33, 0.055, -0.90), (0.27, 0.125, 0.20)), 0.15)  # Augenhöhlen
    d = smin(
        d, limb(q, (0, 0.20, -0.74), (0, -0.30, -0.97), [(0, 0.055), (0.55, 0.085), (0.88, 0.125), (1, 0.10)]), 0.13
    )
    d = smin(d, ell(q, (0.115, -0.315, -0.86), (0.085, 0.068, 0.095)), 0.06)
    d = smax(d, -ell(q, (0.065, -0.385, -0.90), (0.036, 0.022, 0.05)), 0.03)
    d = smin(
        d,
        poly(
            q,
            [
                (0.05, 0.165, -0.79),
                (0.20, 0.265, -0.785),
                (0.38, 0.28, -0.715),
                (0.56, 0.19, -0.585),
                (0.66, 0.06, -0.45),
            ],
            [0.018, 0.026, 0.028, 0.024, 0.012],
        ),
        0.055,
    )  # Brauenbogen
    d = smin(d, ell(q, (0.315, 0.015, -0.655), (0.215, 0.120, 0.155), rot("y", -20)), 0.035)  # gewölbtes Lid
    lid = np.interp(q[:, 0], [0.10, 0.18, 0.30, 0.42, 0.53], [-0.030, -0.058, -0.075, -0.055, -0.005]).astype(F)
    vorn = st(-0.45, -0.6, p[:, 2]) * st(0.08, 0.13, q[:, 0]) * st(0.56, 0.50, q[:, 0])
    d = d + 0.030 * np.exp(-(((p[:, 1] - lid) / 0.011) ** 2)) * vorn
    d = d + 0.014 * np.exp(-(((p[:, 1] - lid - 0.135 + 0.35 * (q[:, 0] - 0.31) ** 2) / 0.014) ** 2)) * vorn
    # Lippen: geschwungen, Mundwinkel leicht gehoben
    d = smin(
        d,
        poly(
            q,
            [(0, -0.492, -0.835), (0.065, -0.470, -0.832), (0.15, -0.492, -0.785), (0.245, -0.500, -0.700)],
            [0.040, 0.046, 0.034, 0.010],
        ),
        0.045,
    )
    d = smin(
        d,
        poly(
            q,
            [(0, -0.592, -0.815), (0.09, -0.588, -0.800), (0.17, -0.558, -0.755), (0.24, -0.512, -0.700)],
            [0.056, 0.052, 0.036, 0.010],
        ),
        0.045,
    )
    mund = np.interp(q[:, 0], [0, 0.06, 0.15, 0.27], [-0.545, -0.538, -0.532, -0.498]).astype(F)
    d = d + 0.036 * np.exp(-(((p[:, 1] - mund) / 0.012) ** 2)) * st(-0.55, -0.66, p[:, 2]) * st(0.30, 0.25, q[:, 0])
    d = d + 0.022 * np.exp(-((q[:, 0] / 0.030) ** 2) - ((p[:, 1] + 0.425) / 0.035) ** 2) * (p[:, 2] < -0.6)
    d = d + 0.020 * np.exp(-(((p[:, 1] + 0.68) / 0.035) ** 2) - (q[:, 0] / 0.16) ** 2) * (p[:, 2] < -0.6)
    d = smin(d, ball(q, (0, 0.29, -0.775), 0.042), 0.012)  # Mal zwischen den Brauen
    o = ell(q, (0.80, -0.02, 0.10), (0.085, 0.36, 0.21), rot("x", -8))
    o = smin(o, ell(q, (0.775, -0.52, 0.02), (0.070, 0.30, 0.115)), 0.10)
    o = smax(o, -ell(q, (0.90, 0.03, 0.06), (0.075, 0.24, 0.12)), 0.05)
    o = smax(o, -ell(q, (0.80, -0.60, 0.02), (0.12, 0.14, 0.045)), 0.03)
    return smin(d, o, 0.04)


def haar(p):
    c, r = V(0, 0.30, 0.14), V(0.835, 0.875, 0.955)
    q = (p - c) / r
    k = ln(q).clip(1e-6)
    n = q / k[:, None]
    grund = ell(p, c, r)
    linie = (
        0.40
        + 0.10 * np.cos(np.clip(np.abs(p[:, 0]) / 0.62, 0, 1) * np.pi) * (p[:, 2] < 0)
        - 1.15 * st(-0.35, 0.35, p[:, 2])
        + 0.0
    )
    d = smax(grund, (linie - p[:, 1]) * 0.8, 0.05)
    sch = ell(p, (0, 1.10, 0.22), (0.36, 0.34, 0.38))
    d = smin(d, sch, 0.10)

    # Locken: Reihen kleiner Schnecken auf der Kugel
    def locken(n, nr):
        b = np.arcsin(np.clip(n[:, 1], -1, 1))
        z = np.floor(b * nr + 0.5)
        br = (b * nr + 0.5) % 1 - 0.5
        m = np.maximum(np.round(2 * np.pi * nr * np.cos(z / nr) * 0.95), 1)
        a = np.arctan2(n[:, 0], -n[:, 2]) / (2 * np.pi) * m + 0.5 * (z % 2)
        ar = a % 1 - 0.5
        h = np.hypot(ar, br)
        return np.sqrt(np.clip(1 - (h / 0.56) ** 2, 0, 1)) * (1 + 0.22 * np.sin(h * 20 + np.arctan2(br, ar)))

    l = np.where(
        sch < grund,
        locken(
            (p - V(0, 1.10, 0.22))
            / V(0.36, 0.34, 0.38)
            / ln((p - V(0, 1.10, 0.22)) / V(0.36, 0.34, 0.38)).clip(1e-6)[:, None],
            4.2,
        ),
        locken(n, 10.5),
    )
    return d - 0.052 * l.astype(F)


def kopf(p):
    return np.minimum(gesicht(p), haar(p))
