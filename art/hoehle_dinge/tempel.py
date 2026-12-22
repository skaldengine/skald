"""Bauteile des Tempels: Säulen, Gebälk, Nische, Brüstung, Treppe, Tor, Thron"""

import numpy as np

from hoehle_form import STUFEN, TREPPE
from sdf import F, V, box, ell, noise, smin, st, torus
from .werkstatt import alt


def lotus(p, c, r, h, n=12):
    q = p - np.array(c, F)
    a = np.arctan2(q[:, 2], q[:, 0])
    R = (
        r
        * (1 + 0.13 * np.abs(np.cos(a * n / 2)))
        * np.interp(q[:, 1] / h, [0, 0.35, 0.75, 1], [1.0, 1.12, 0.92, 0.72]).astype(F)
    )
    return np.maximum(np.maximum(np.hypot(q[:, 0], q[:, 2]) - R, -q[:, 1]), q[:, 1] - h) * 0.8


def acht(p, r):
    return np.maximum(np.maximum(np.abs(p[:, 0]), np.abs(p[:, 2])), (np.abs(p[:, 0]) + np.abs(p[:, 2])) * 0.7071) - r


def saeule(p, H=7.0, r=0.42):
    y = p[:, 1]
    d = np.maximum(acht(p, r * (1 - 0.10 * y / H)), np.abs(y - H / 2) - H / 2)
    d = smin(d, lotus(p, (0, 0.32, 0), r * 1.55, 0.55), 0.04)
    d = np.minimum(d, box(p, (0, 0.16, 0), (r * 1.95, 0.17, r * 1.95), 0.03))
    for h in (1.35, H * 0.55, H - 1.35):
        d = smin(d, torus(p, (0, h, 0), r * 0.98, 0.09), 0.05)
    a = np.arctan2(p[:, 2], p[:, 0])
    d = d - 0.05 * st(0.75, 1, np.sin(a * 2 + y * 2.6)) * st(1.5, 1.8, y) * st(
        H - 1.5, H - 1.8, y
    )  # Wolkenband windet sich empor
    d = smin(d, lotus(p * V(1, -1, 1), (0, -(H - 0.62), 0), r * 1.75, 0.5), 0.04)
    for w, h in ((r * 2.4, H - 0.42), (r * 3.7, H - 0.12)):
        d = np.minimum(
            d, np.minimum(box(p, (0, h, 0), (w, 0.13, 0.24), 0.03), box(p, (0, h, 0), (0.24, 0.13, w), 0.03))
        )
    return d + alt(p)


def gebaelk(p):
    """Gebälk mit Kragarmen und Ziegeldach, ein Joch von 6 m entlang x. Die Wand liegt bei +z"""
    x, y, z = p.T
    d = box(p, (0, 0.28, 0), (3.0, 0.28, 0.38), 0.03)
    d = np.minimum(d, box(p, (0, 0.72, -0.1), (3.0, 0.12, 0.55), 0.02))
    q = np.stack([np.abs((x + 3) % 1 - 0.5), y, z], 1)
    for c, h in (((0, 1.0, -0.45), (0.13, 0.16, 0.55)), ((0, 1.28, -0.75), (0.32, 0.11, 0.16))):
        d = np.minimum(d, box(q, c, h, 0.02))
    d = np.minimum(d, box(p, (0, 1.5, -0.75), (3.0, 0.10, 0.14), 0.02))
    s = y - 1.75 - (z + 1.75) * 0.52 - 0.038 * (z + 1.75) ** 2
    zi = np.abs(((x + 3) / 0.30) % 1 - 0.5) * 0.30
    dach = (
        np.maximum(
            np.maximum(
                np.abs(s)
                - 0.10
                - 0.085 * np.sqrt(np.clip(1 - (zi / 0.095) ** 2, 0, 1))
                - 0.025 * np.abs(np.sin(z * 7)),
                np.abs(z) - 1.75,
            ),
            np.abs(x) - 3.0,
        )
        * 0.75
    )
    return np.minimum(np.minimum(d, dach), box(p, (0, 3.92, 1.62), (3.0, 0.26, 0.2), 0.06)) + alt(p, 0.8, 2)


def nische(p):
    """Flammenbogen mit Pfosten, darin Platz für eine Figur. 4 m breit, 6 m hoch, Öffnung nach −z"""
    x, y, z = p.T
    b = 1.45 * np.sqrt(np.clip(1 - np.clip((y - 3.0) / 2.0, 0, 1) ** 1.7, 0, 1))
    innen = np.maximum(np.abs(x) - b, y - 5.0)
    d = np.maximum(
        box(p, (0, 3.05, 0), (2.15, 3.05, 0.75), 0.06), -np.maximum(np.maximum(innen * 0.8, 0.62 - y), z - 0.45)
    )
    d = np.minimum(d, np.maximum(np.maximum(np.abs(innen) - 0.10, np.abs(z + 0.80) - 0.12), 0.62 - y) * 0.8)
    d = np.minimum(
        d,
        np.maximum(
            np.maximum(np.abs(innen - 0.34 - 0.10 * np.sin(y * 7 + np.abs(x) * 3)) - 0.05, np.abs(z + 0.78) - 0.07),
            0.9 - y,
        )
        * 0.7,
    )
    d = np.minimum(d, saeule(np.stack([np.abs(x) - 1.85, y, z + 0.72], 1), 5.2, 0.20))
    d = np.minimum(d, box(p, (0, 5.75, -0.35), (2.3, 0.22, 0.75), 0.04))
    return np.minimum(d, box(p, (0, 0.31, -0.25), (2.3, 0.31, 0.95), 0.05)) + alt(p, 0.7, 4)


def bruestung(p):
    x, y, z = p.T
    d = np.minimum(box(p, (0, 0.12, 0), (2.0, 0.13, 0.24), 0.03), box(p, (0, 1.02, 0), (2.0, 0.09, 0.13), 0.04))
    q = np.stack([np.abs(np.abs(x) - 1.0), y, z], 1)
    d = np.minimum(d, box(q, (1.0, 0.62, 0), (0.15, 0.62, 0.15), 0.03))
    d = smin(d, ell(q, (1.0, 1.42, 0), (0.15, 0.24, 0.15)), 0.05)
    loch = np.hypot(np.abs((x / 0.5) % 1 - 0.5) * 0.5, y - 0.58) - 0.15
    return np.minimum(d, np.maximum(box(p, (0, 0.56, 0), (2.0, 0.34, 0.06), 0.01), -loch)) + alt(p, 0.5, 6)


def treppe(p):
    """15 Stufen zur Arena, in der Mitte ausgetreten, seitlich Wangen"""
    a, b = TREPPE
    x, y, z = p.T
    t = np.floor((z - b) / (a - b) * STUFEN)
    hs = 3 / STUFEN
    ls = (a - b) / STUFEN
    tief = 0.035 * np.exp(-((x / 1.7) ** 2)) * (1 + 0.5 * noise(p, 0.8, 2))
    o = lambda k: np.maximum(y - np.clip(k + 1, 0, STUFEN) * hs + tief, (b + k * ls) - z)
    d = np.minimum(np.minimum(o(t), o(t - 1)), o(t + 1))
    d = np.maximum(np.maximum(d, z - 27.2), np.maximum(np.abs(x) - 3.9, -y - 1.0))
    w = np.maximum(
        np.maximum(np.abs(np.abs(x) - 4.25) - 0.42, (y - 3 * np.clip((z - b) / (a - b), 0, 1) - 0.42) * 0.85),
        np.maximum(np.maximum(b - 0.35 - z, z - 27.2), -y - 1.0),
    )
    return np.minimum(d, w - 0.03) + alt(p, 0.6, 8)


def tor(p):
    """Zwei Pfeiler mit Halbsäulen, geschwungener Sturz; lichte Weite 6,2 m, Höhe 7.9 m"""
    x, y, z = p.T
    q = np.stack([np.abs(x), y, z], 1)
    d = box(q, (4.35, 4.2, 0), (0.85, 4.3, 1.0), 0.06)
    for c, h in (((4.35, 0.55, 0), (1.10, 0.65, 1.25)), ((4.35, 7.4, 0), (1.10, 0.35, 1.25))):
        d = np.minimum(d, box(q, c, h, 0.07))
    d = np.minimum(d, saeule(q - V(3.75, 0, -1.25), 7.6, 0.34))
    s = 8.6 + 0.022 * x * x
    for dy, hy, bx, bz in ((0, 0.62, 6.6, 1.05), (0.95, 0.26, 7.3, 1.45), (1.45, 0.16, 6.9, 1.2)):
        d = np.minimum(d, np.maximum(np.maximum(np.abs(y - s - dy) - hy, np.abs(x) - bx), np.abs(z) - bz) * 0.9 - 0.04)
    return np.minimum(
        d,
        np.maximum(
            np.maximum(np.abs(np.abs(q[:, 0] - 4.35) - 0.55) - 0.05, np.abs(y - 4.2) - 2.4),
            np.abs(np.abs(z) - 1.0) - 0.07,
        ),
    ) + alt(p, 0.9, 9)


def sockel(p):
    y = p[:, 1]
    d = np.minimum(box(p, (0, 0.13, 0), (0.72, 0.16, 0.72), 0.04), box(p, (0, 0.92, 0), (0.66, 0.12, 0.66), 0.04))
    d = np.minimum(d, np.maximum(acht(p, 0.44 + 0.22 * np.abs(y / 0.95 - 0.5)), np.abs(y - 0.5) - 0.5))
    return smin(d, lotus(p, (0, 0.26, 0), 0.58, 0.22), 0.03) + alt(p, 0.5, 12)


def thron(p):
    """Sechs Stufen, Sitz, hohe Rückwand mit Flammenrand und Sonnenrad. Blick nach −z"""
    d = None
    for i in range(6):
        e = box(p, (0, 0.16 + 0.32 * i, 0.3 * i), (7.4 - 0.75 * i, 0.165, 5.4 - 0.62 * i), 0.03)
        d = e if d is None else np.minimum(d, e)
    q = p - V(0, 1.92, 1.2)
    x, y, z = q.T
    k = np.stack([np.abs(x), y, z], 1)
    for c, h in (
        ((0, 0.5, 0.5), (1.9, 0.5, 1.1)),
        ((0, 1.05, 0.45), (1.7, 0.10, 1.0)),
        ((1.95, 0.95, 0.4), (0.28, 0.95, 1.05)),
    ):
        d = np.minimum(d, box(k, c, h, 0.05))
    d = smin(d, ell(k, (1.95, 2.0, -0.45), (0.36, 0.36, 0.5)), 0.08)
    b = 2.35 * np.sqrt(np.clip(1 - np.clip((y - 2.6) / 4.6, 0, 1) ** 1.6, 0, 1))
    s = np.maximum(np.abs(x) - b - 0.16 * np.sin(y * 5 + np.abs(x) * 2), y - 7.2)
    d = np.minimum(d, np.maximum(np.maximum(s * 0.75, -y), np.abs(z - 1.75) - 0.38))
    d = np.maximum(d, -np.maximum(np.maximum(np.abs(x) - b + 0.42, y - 6.7) * 0.8, np.abs(z - 1.30) - 0.16))
    rr = np.hypot(x, y - 3.9)
    w = np.arctan2(y - 3.9, x)
    d = np.minimum(d, np.maximum(np.abs(rr - 1.15) - 0.10, np.abs(z - 1.42) - 0.13))
    return np.minimum(
        d,
        np.maximum(
            np.maximum(np.abs(np.sin(w * 8)) * rr * 0.12 - 0.035, np.abs(rr - 1.75) - 0.42), np.abs(z - 1.42) - 0.10
        ),
    ) + alt(p, 0.8, 14)


def bruecke(p):
    """Steinsteg über den Wasserring, 8,4 m entlang z, Oberkante auf 0, flacher Bogen darunter, Randsteine"""
    x, y, z = p.T
    tief = 0.03 * np.exp(-((x / 1.4) ** 2)) * (1 + noise(p, 0.7, 2))
    d = np.maximum(np.maximum(np.abs(x) - 3.3, np.abs(z) - 4.2), np.maximum(y + tief, -y - 0.55 - 1.5 * (z / 4.2) ** 2))
    q = np.abs((z + 4.2) % 1.4 - 0.7)
    d = d + 0.03 * st(0.05, 0.0, 0.7 - q) * (np.abs(y) < 0.3)
    e = p.copy()
    e[:, 0] = np.abs(x) - 3.12
    return np.minimum(d, box(e, (0, 0.02, 0), (0.24, 0.22, 4.2), 0.05)) + alt(p, 0.7, 21)


def rahmen(p):
    """Rahmen für die Reliefs, lichte Öffnung 3,36 × 1,62 m, Mitte unten im Ursprung, Blick nach −z"""
    x, y, z = p.T
    q = np.stack([np.abs(x), y, z], 1)
    d = np.minimum(
        box(p, (0, 0.86, 0.20), (1.95, 1.1, 0.14), 0.03), box(q, (1.80, 0.84, 0.02), (0.14, 0.98, 0.20), 0.03)
    )
    d = np.minimum(d, box(p, (0, -0.10, -0.02), (2.1, 0.14, 0.26), 0.04))
    d = np.minimum(d, box(p, (0, 1.80, -0.04), (2.12, 0.12, 0.30), 0.03))
    d = np.minimum(d, box(p, (0, 1.99, -0.10), (2.3, 0.08, 0.38), 0.03))
    u = np.stack([(x % 0.42) - 0.21, y, z], 1)
    return np.minimum(d, np.maximum(box(u, (0, 1.68, -0.12), (0.07, 0.07, 0.16), 0.02), np.abs(x) - 1.9)) + alt(
        p, 0.45, 31
    )
