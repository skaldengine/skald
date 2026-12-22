"""Fels ohne Knochen: Verwitterung, Menhire, Pfeiler, Altar, Trümmer und Eisspitzen"""

import numpy as np

from figure import solid
from sdf import V, box, crystal, groove, noise, plane, rot, smax, smin, st, torus, uni

IDENT = lambda P: (np.zeros((len(P), 4), np.uint8), np.tile(V(1, 0, 0, 0), (len(P), 1)))


def fels(d, p, s, a=0.03):
    return (
        d
        + a * noise(p, 1.7, 4, 0.55, seed=s)
        + a * 0.35 * np.abs(noise(p, 5.5, 3, seed=s + 1))
        + 0.004 * noise(p, 38, 3, seed=s + 2)
        - a * 0.5 * np.clip(noise(p, V(1, 6, 1), 2, seed=s + 3) - 0.3, 0, 1)
    )


def menhir(s, H, w, t, lean, runes=True):
    def f(p):
        q = p @ rot("z", lean).T
        y = q[:, 1]
        k = 1 - 0.28 * st(0.2, 1, y / H) - 0.10 * np.sin(y * 2.1 + s)
        b = np.stack([q[:, 0] / k, y, q[:, 2] / k], 1)
        d = box(b, (0, H / 2 - 0.3, 0), (w, H / 2 + 0.3, t), 0.10) * 0.8
        d = smax(d, plane(q, (0, H * 0.93, 0), (0.35 * np.sin(s * 3), 1, 0.3 * np.cos(s * 2))), 0.08)
        d = fels(d, p, s, 0.055)
        if runes:
            z = np.abs(q[:, 2]) - t * k
            u = q[:, 0]
            band = np.exp(-((z / 0.12) ** 2)) * st(H * 0.24, H * 0.30, y) * st(H * 0.82, H * 0.74, y)
            r = np.abs(np.sqrt(u**2 + (y - H * 0.52) ** 2) - w * 0.52)
            d = d + 0.016 * np.exp(-((r / 0.014) ** 2)) * band
            g = y * 3.1
            i = np.floor(g)
            h = np.sin(i * 12.9 + s * 7.7) * 43.7
            a = (h - np.floor(h) - 0.5) * 2.4
            e = np.minimum(np.abs(u - a * (g - i - 0.5) * 0.22), np.abs(u + 0.10 * np.sign(a)))
            d = d + 0.018 * np.exp(-((e / 0.011) ** 2)) * band * (np.abs(g - i - 0.5) < 0.40) * (np.abs(u) < w * 0.42)
        return d

    return f, H, w, t


def stein(name, f, lo, hi, h):
    def g():
        return solid(
            f,
            lo,
            hi,
            h,
            IDENT,
            col=lambda P, N, C: C.__setitem__(
                (slice(None), 1), st(0.45, 0.85, N[:, 1] + noise(P, 5, 3, seed=9) * 0.35) * 0.9
            ),
        )

    g.__name__ = name
    return g


STONES = {}
for i, (H, w, t, lean) in enumerate(
    ((4.2, 0.72, 0.34, 3), (3.5, 0.62, 0.38, -5), (4.8, 0.80, 0.36, 2), (2.3, 0.70, 0.40, -9))
):
    f, *_ = menhir(11 + i * 5, H, w, t, lean)
    STONES["menhir%d" % i] = (f, (-1.5, -0.45, -0.9), (1.5, H + 0.3, 0.9), 0.017)


def pfeiler(H, s, broken):
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        r = np.sqrt(x * x + z * z)
        a = np.arctan2(z, x)
        d = np.maximum(r - (0.52 - 0.03 * y / H) + 0.022 * np.abs(np.cos(a * 8)) ** 0.6, np.abs(y - H / 2) - H / 2)
        d = groove(d, ((y / 1.15 + 0.5) % 1 - 0.5) * 1.15, 0.012, 0.03)
        d = np.minimum(d, box(p, (0, 0.16, 0), (0.78, 0.20, 0.78), 0.03))
        d = smin(d, torus(p, (0, 0.44, 0), 0.55, 0.09), 0.04)
        if broken:
            d = smax(d, plane(p, (0, H * 0.80, 0), (0.42, 1, 0.25)) + 0.14 * noise(p, 2.4, 4, 0.6, seed=s), 0.02)
        else:
            d = np.minimum(d, box(p, (0, H + 0.10, 0), (0.74, 0.16, 0.74), 0.03))
            d = smin(d, torus(p, (0, H - 0.12, 0), 0.52, 0.10), 0.05)
        return fels(d, p, s, 0.020)

    return f


STONES["pfeiler0"] = (pfeiler(4.6, 40, False), (-1, -0.15, -1), (1, 5.0, 1), 0.017)
STONES["pfeiler1"] = (pfeiler(4.2, 44, True), (-1, -0.15, -1), (1, 4.6, 1), 0.017)
STONES["pfeiler2"] = (pfeiler(2.2, 48, True), (-1, -0.15, -1), (1, 2.6, 1), 0.015)


def altar(p):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    o = lambda r: np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x) + np.abs(z)) * 0.7071) - r
    d = np.maximum(o(1.15), np.abs(y - 0.0) - 0.16)
    d = np.minimum(d, np.maximum(o(0.80), np.abs(y - 0.10) - 0.24))
    d = np.minimum(d, np.maximum(o(0.42 + 0.10 * np.abs(y - 0.62)), np.abs(y - 0.62) - 0.34))
    d = np.minimum(d, np.maximum(o(0.58), np.abs(y - 1.00) - 0.085))
    r = np.sqrt(x * x + z * z)
    a = np.arctan2(z, x)
    top = st(1.05, 1.08, y)
    d = (
        d
        + 0.020 * np.exp(-(((r - 0.44) / 0.014) ** 2)) * top
        + 0.020 * np.exp(-(((r - 0.32) / 0.012) ** 2)) * top
        + 0.018 * (np.abs(((a * 12 / np.pi) % 1) - 0.5) < 0.10) * (np.abs(r - 0.38) < 0.045) * top
    )
    d = smax(d, -box(p, (0, 1.10, 0), (0.014, 0.30, 0.075), 0.004), 0.004)
    s = np.abs(y - 0.62)
    d = d + 0.014 * np.exp(-(((s - 0.16) / 0.012) ** 2))
    return fels(d, p, 60, 0.016)


STONES["altar"] = (altar, (-1.25, -0.25, -1.25), (1.25, 1.15, 1.25), 0.0085)
for i in range(4):

    def tr(p, i=i):
        M = rot("y", 37 * i) @ rot("z", 22 + 31 * i)
        return fels(
            smax(
                box(p, (0, 0, 0), (0.42 - 0.05 * i, 0.24 + 0.02 * i, 0.30), 0.03, M),
                plane(p, (0.16, 0.10, 0), (1, 0.8 * np.cos(i), 0.5)) * 1.0 + 0.05 * noise(p, 4, 3, seed=i),
                0.02,
            ),
            p,
            70 + i,
            0.024,
        )

    STONES["truemmer%d" % i] = (tr, (-0.65, -0.65, -0.65), (0.65, 0.65, 0.65), 0.0075)


def eisspitze(s):
    r = np.random.RandomState(s)
    L = [(V(0, -0.35, 0), V(0.1 * r.normal(), 1, 0.1 * r.normal()), 2.1, 0.17, 1.0)] + [
        (
            V(np.cos(a), 0, np.sin(a)) * r.uniform(0.05, 0.20) + V(0, -0.3, 0),
            V(np.cos(a) * r.uniform(0.25, 0.8), 1, np.sin(a) * r.uniform(0.25, 0.8)),
            r.uniform(0.7, 1.6),
            r.uniform(0.06, 0.12),
            a,
        )
        for a in np.linspace(0, 6.28, 10)[:-1]
    ]
    return lambda p: uni(*[crystal(p, *k) for k in L]) + noise(p, 7, 3) * 0.012 + noise(p, 40, 2) * 0.002


for i in range(2):
    STONES["eis%d" % i] = (eisspitze(20 + i), (-1.2, -0.5, -1.2), (1.2, 2.1, 1.2), 0.0095)
MATS = {"eis0": "ice", "eis1": "ice", "altar": "stein"} | {"menhir%d" % i: "stein" for i in range(4)}
