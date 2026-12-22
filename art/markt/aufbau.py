"""Marktstand ohne Waren: Stangen, Tisch, Nägel, Seile und die Plane mit Schnee"""

import numpy as np
from scipy.interpolate import RegularGridInterpolator

import skraw
from dorf import N9, ab, maser, tl
from figure import cloth
from sdf import F, V, ln, noise, poly, rot, smax, st
from .werkzeug import bretter, stange, strick, viele


def tuchbahn(s, breit, tief, ho, hu, zug):
    """Plane, die zwischen den Stangen durchhängt: Falten laufen zu den Bindestellen, Saum ist ausgefranst"""
    r = np.random.RandomState(s)
    a = r.uniform(0, 9, 8)
    knoten = [(0, 0), (0.33, 0), (0.66, 0), (1, 0), (0, 1), (0.33, 1), (0.66, 1), (1, 1)]

    def pos(u, v):
        x = (u - 0.5) * breit
        z = tief * (0.5 - v)
        y = ho + (hu - ho) * v
        dl = np.sin(np.pi * np.clip(np.mod(u * 3, 1.0001), 0, 1))
        y = y - zug * (
            0.55 * np.sin(np.pi * v) * (0.7 + 0.3 * np.sin(u * np.pi * 3 + a[0]))
            + 0.40 * dl * (np.exp(-v / 0.14) + np.exp(-(1 - v) / 0.14)) * 0.5
        )
        for i, (ku, kv) in enumerate(knoten):
            du, dv = (u - ku) * breit, (v - kv) * tief
            q = np.hypot(du, dv) + 0.03
            w = np.arctan2(dv, du)
            y = y + 0.030 * np.sin(w * 11 + a[i]) * np.exp(-q / 0.38) * st(0, 0.12, q)
        y = (
            y
            + 0.012 * np.sin(u * 38 + 3 * np.sin(v * 5 + a[1])) * np.sin(v * np.pi)
            + 0.006 * np.sin(v * 46 + 4 * np.sin(u * 6 + a[2]))
        )
        ueber = np.maximum(0, 0.075 - v) / 0.075
        y = y - 0.17 * ueber * (1 + 0.25 * np.sin(u * 31 + a[3]))
        z = z - (0.10 * ueber**2) + 0.03 * ueber * np.sin(u * 44 + a[4])
        return np.stack([x + 0.02 * np.sin(v * 7 + a[5]), y, z], 1)

    P, N, T, uv, u, v = cloth(
        pos, 420, 340, 0.005, (breit, tief), s, lambda u: 0.985 + 0.012 * np.sin(u * 130 + a[6]) * np.sin(u * 47)
    )
    C = np.tile(V(1, 0, 0.5, 0), (len(P), 1))
    C[:, 2] = np.clip(0.5 + 0.35 * noise(P, 1.7, 4, seed=s), 0, 1)
    for i in range(4):
        cu, cv = r.uniform(0.1, 0.9), r.uniform(0.15, 0.85)
        m = np.maximum(ab((u - cu) * breit + 0.2 * (v - cv)), ab((v - cv) * tief)) - r.uniform(0.07, 0.14)
        C[m < 0, 2] = r.choice([0.05, 0.95])
        C[ab(m) < 0.008, 0] = 0.35  # Flicken mit Naht
    c = P[T].mean(1)
    loch = noise(c, 4.2, 4, 0.6, seed=s + 3) > 0.47
    return pos, P, N, T[~loch], uv, C, u, v


BREIT = 1.55  # halbe Breite des Gestells


def gestell(r):
    """Maße: Pfosten, Querstangen, Tischbohlen, Latten der Schürze"""
    PF = [
        (
            (sx * BREIT + r.uniform(-0.05, 0.05), -0.35, sz * 0.88 + r.uniform(-0.04, 0.04)),
            (
                sx * BREIT + r.uniform(-0.07, 0.07),
                2.62 + r.uniform(0, 0.22) if sz > 0 else 2.28 + r.uniform(0, 0.18),
                sz * 0.88 + r.uniform(-0.05, 0.05),
            ),
            r.uniform(0.050, 0.062),
        )
        for sx in (-1, 1)
        for sz in (1, -1)
    ]
    QU = [
        ((-BREIT - 0.35, 2.50, 0.95), (BREIT + 0.28, 2.47, 0.97), 0.042),
        ((-BREIT - 0.22, 2.13, -0.80), (BREIT + 0.38, 2.17, -0.82), 0.040),
        ((-BREIT - 0.05, 2.58, 1.12), (-BREIT + 0.02, 2.10, -1.1), 0.036),
        ((BREIT + 0.06, 2.54, 1.14), (BREIT - 0.02, 2.13, -1.05), 0.036),
        ((-BREIT, 0.82, 1.0), (-BREIT, 0.79, -1.06), 0.040),
        ((BREIT, 0.80, 1.02), (BREIT, 0.82, -1.02), 0.040),
        ((-BREIT - 0.12, 0.30, -0.86), (BREIT + 0.1, 1.35, -0.90), 0.028),
    ]
    B = []
    z = 0.06
    while z < 1.05:
        b = r.uniform(0.065, 0.105)
        B.append(
            (
                z + b,
                b - 0.004,
                0.885 + r.uniform(-0.006, 0.006),
                r.uniform(-0.05, 0.05),
                r.uniform(0.02, 0.22),
                r.uniform(0.02, 0.22),
            )
        )
        z += 2 * b + r.uniform(0.003, 0.014)
    V_ = [
        (r.uniform(-0.02, 0.02) + x, r.uniform(-0.05, 0.05), r.uniform(0.0, 0.05), r.uniform(0.055, 0.095))
        for x in np.arange(-1.45, 1.5, 0.185)
        if r.rand() > 0.12
    ]
    return PF, QU, B, V_


def holzwerk(s, stangen, B, V_):
    """Form aus allen Stangen, Tischbohlen und Latten"""

    def f(p):
        d = N9(p)
        for i, (a, b, q) in enumerate(stangen):
            d = np.minimum(d, stange(p, a, b, q, i + s * 7, 0.03))
        d = np.minimum(d, bretter(p, -BREIT, BREIT, B, 0.019, s))
        for i, (x, k, y0, b) in enumerate(V_):
            q = (p - V(x, 0.42, 1.03)) @ rot("z", k * 57)
            e = np.maximum(
                np.maximum(ab(q[:, 0]) - b, ab(q[:, 2]) - 0.012),
                ab(q[:, 1] - y0) - 0.42 + 0.02 * np.sin(q[:, 0] * 60 + i),
            )
            m = e < 0.02
            e = e.astype(F)
            e[m] += maser(q[m], 1, i, 0.003)
            d = np.minimum(d, e)
        return d

    return f


def naegel(B, V_):
    """Form aller Nagelköpfe in Tisch und Latten"""
    return lambda p: viele(
        p,
        [
            ((x, y, z_), 0.02, lambda q: np.maximum(ln(q * V(1, 1.6, 1)) - 0.0085, -9))
            for x in (-BREIT, BREIT)
            for z_, b, y, *_ in [(c[0], c[1], c[2] + 0.021) for c in B]
        ]
        + [
            ((x + dx, 0.74, 1.044), 0.02, lambda q: ln(q * V(1, 1, 1.6)) - 0.008)
            for x, *_ in V_
            for dx in (-0.03, 0.03)
        ],
        0.10,
    )


def seile(PF):
    """Form der Stricke an den Pfosten und der beiden Abspannungen"""

    def f(p):
        d = N9(p)
        for (a, b, q), (sx, sz) in zip(PF, ((-1, 1), (-1, -1), (1, 1), (1, -1))):
            y = 2.49 if sz > 0 else 2.15
            d = np.minimum(d, strick(p, (sx * BREIT, y, sz * 0.90), (0.6 * sx, 0.8, 0.1), 0.088, 6))
            d = np.minimum(d, strick(p, (sx * BREIT, y + 0.01, sz * 0.90), (-0.6 * sx, 0.8, -0.1), 0.092, 4))
            d = np.minimum(d, strick(p, (sx * BREIT, 0.80, sz * 0.88), (0.7, 0.6, 0.2), 0.080, 4))
        for sx in (-1, 1):
            d = np.minimum(
                d,
                poly(
                    p,
                    [
                        (sx * (BREIT + 0.2), 2.54, 1.25),
                        (sx * (BREIT + 0.65), 1.4, 1.75),
                        (sx * (BREIT + 1.0), 0.02, 2.2),
                    ],
                    0.010,
                ),
            )
            d = np.minimum(
                d,
                poly(
                    p, [(sx * BREIT, 2.44, 0.95), (sx * BREIT + 0.03, 2.2, 1.02), (sx * BREIT - 0.02, 2.05, 1.0)], 0.010
                ),
            )
        return d + 0.0012 * np.sin((p[:, 0] + p[:, 1] + p[:, 2]) * 330)

    return f


def plane(s):
    """Plane mit dem Schnee, der in ihren Mulden liegt"""
    pos, P, N, T, uv, C, u, v = tuchbahn(s, 3.75, 2.75, 2.66, 2.24, 0.17)
    C[:, 1] = 0.75 * st(0.05, 0.55, noise(P, 1.3, 4, seed=s)) * (N[:, 1] > 0.2) * st(0.06, 0.2, v)
    gu, gv = np.meshgrid(np.linspace(0.02, 0.98, 60), np.linspace(0.09, 0.98, 44), indexing="ij")
    G = pos(gu.ravel(), gv.ravel())
    hh = RegularGridInterpolator(
        (np.linspace(-1.80, 1.80, 60), np.linspace(-1.32, 1.127, 44)),
        G[:, 1].reshape(60, 44)[:, ::-1],
        bounds_error=False,
        fill_value=None,
    )

    def schn(p):
        q = np.stack([np.clip(p[:, 0], -1.78, 1.78), np.clip(p[:, 2], -1.3, 1.1)], 1)
        y = p[:, 1] - hh(q).astype(F)
        dick = 0.055 + 0.085 * noise(p * V(1, 0, 1), 1.15, 4, seed=s + 4) + 0.05 * st(0.3, -1.1, p[:, 2])
        return smax(
            smax(
                ab(p[:, 0]) - 1.76 - 0.06 * noise(p, 2.2, 3),
                ab(p[:, 2] + 0.09) - 1.22 - 0.07 * noise(p, 2, 3, seed=8),
                0.08,
            ),
            np.maximum(y - dick, -y - 0.01),
            0.05,
        ) * 0.8 + 0.003 * noise(p, 24, 2)

    return [
        skraw.Part("plane%d" % (s % 2), P, N, T, uv, C),
        tl(schn, (-1.95, 1.9, -1.45), (1.95, 2.95, 1.25), 0.013, "schneedecke"),
    ]
