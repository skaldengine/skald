"""Blockwände, Giebel mit Ortgang, Sockel und Kamin"""

import numpy as np
from sdf import F, noise, poly, smax, smin
from werkstoff import hsh, quader, rau

from .holz import X, ab, bx, fuge, maser
from .umriss import Umriss


class Waende(Umriss):
    """Blockwände, Giebel, Sockel und Kamin"""

    def balken(s, p):
        x, y, z = X(p)
        h = 0.265
        L, W = s.L / 2, s.W / 2
        d = np.full(len(p), 9.0, F)
        for ax, half, other, off, wand in ((x, L, z, 0.0, W), (z, W, x, 0.5, L)):
            j = np.clip(np.round((y - 0.50) / h - off), 0, np.floor((s.H - 0.42) / h - off))
            k = hsh(j, off * 7 + s.s, np.sign(other))
            wo = 0.018 * np.sin(ax * 1.7 + k * 20)
            e = np.sqrt((y - 0.50 - (j + off) * h - wo) ** 2 + (ab(other) - wand - wo * 0.6) ** 2) - 0.15 * (
                1 + 0.10 * (k - 0.5)
            )
            e = np.maximum(e, ab(ax) - half - 0.34 - 0.10 * (hsh(j, s.s + 3, np.sign(ax)) - 0.5))
            d = np.minimum(d, e + maser(p, 0 if off == 0 else 2, s.s, 0.006))
        d = np.minimum(d, np.maximum(np.maximum(ab(x) - L + 0.02, ab(z) - W + 0.02), np.maximum(0.3 - y, y - s.H)))
        return smax(np.maximum(d, -s.loch(p)), s.dach(p)[0] + 0.03, 0.02)

    def giebel(s, p):
        x, y, z = X(p)
        a, t = s.dach(p)
        u = z / 0.185 + 0.3
        i = np.floor(u)
        k = hsh(i, np.sign(x), s.s)
        d = (
            np.maximum(np.maximum(ab(ab(x) - s.L / 2) - 0.045 - 0.016 * k, a + 0.02), s.H - 0.25 - 0.12 * k - y)
            + 0.030 * fuge(z + 0.0555, 0.185, 0.006)
            + maser(p, 1, s.s + 5)
        )
        d = np.maximum(d, -s.loch(p))
        return s.ortgang(p, d)

    def ortgang(s, p, d):
        """Ortgang, gekreuzt über dem First und als Tierkopf geschnitzt, dazu die Köpfe der Pfetten"""
        x, y, z = X(p)
        w = s.L / 2 + s.vor * 0.8
        for sg in (-1, 1):
            q = z * sg
            aa = (y - s.first) * s.c + q * s.n
            tt = q * s.c - (y - s.first) * s.n
            bb = ab(x) - w - 0.028 * sg
            b = np.maximum(np.maximum(ab(aa + 0.02) - 0.15, ab(bb) - 0.026), np.maximum(-tt - 0.62, tt - s.T - 0.05))
            b = np.maximum(b, -(np.sqrt((aa + 0.2) ** 2 + (np.mod(tt, 0.42) - 0.21) ** 2) - 0.085) * 0.8)
            kopf = np.maximum(
                poly(
                    np.stack([0 * bb, aa, tt], 1),
                    [(0, 0.02, -0.5), (0, 0.10, -0.72), (0, 0.28, -0.80), (0, 0.30, -1.02)],
                    [0.10, 0.085, 0.075, 0.03],
                ),
                ab(bb) - 0.034,
            )
            d = np.minimum(d, smin(b, kopf, 0.03)) + 0.0015 * noise(p, 40, 2)
        for zz, r in ((0, 0.13), (s.W * 0.27, 0.11), (s.W / 2, 0.12)):
            d = np.minimum(
                d,
                np.maximum(np.sqrt((y - s.first + zz * s.k + 0.24) ** 2 + (ab(z) - zz) ** 2) - r, ab(x) - w + 0.06)
                + maser(p, 0, 4),
            )
        return d

    def sockel(s, p):
        x, y, z = X(p)
        d = np.maximum(np.maximum(ab(x) - s.L / 2 - 0.16, ab(z) - s.W / 2 - 0.16), np.maximum(y - 0.36, -1.1 - y))
        d, _ = quader(d, np.where(ab(z) > s.W / 2 + 0.12, x, z + 7.7), y + 3, s.s, 0.46, 0.27, 0.035)
        kx, kz = s.kamin
        kh = s.first + 0.95
        k = np.maximum(np.maximum(ab(x - kx) - 0.40, ab(z - kz) - 0.36), np.maximum(y - kh, s.H - y))
        k, _ = quader(k, np.where(ab(z - kz) > 0.33, x - kx, z + 4), y, s.s + 4, 0.34, 0.20, 0.030)
        k = np.minimum(k, bx(p, (kx - 0.48, kh - 0.02, kz - 0.44), (kx + 0.48, kh + 0.12, kz + 0.44), 0.02))
        k = np.maximum(k, -bx(p, (kx - 0.2, kh - 0.5, kz - 0.17), (kx + 0.2, kh + 1, kz + 0.17)))
        return rau(np.minimum(d, k), p, s.s, 0.014)
