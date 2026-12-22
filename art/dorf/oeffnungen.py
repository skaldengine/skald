"""Fenster, Tür und Laube"""

import numpy as np

from sdf import F, box, noise, rot, seg, torus
from .holz import X, ab, bx, fuge, maser
from .umriss import Umriss


class Oeffnungen(Umriss):
    """Fenster, Tür und Laube"""

    def rahmen(s, p):
        """Fenster, Läden, Tür, Laube"""
        d = np.minimum(s.fenster(p), s.haustuer(p)) + maser(p, 1, s.s + 9, 0.003)
        if s.laube:
            return s.vorbau(p, d)
        return np.minimum(d, bx(p, (s.tuer - 0.75, -0.1, s.W / 2 + 0.1), (s.tuer + 0.75, 0.24, s.W / 2 + 0.75), 0.02))

    def fenster(s, p):
        """Rahmen, Sprossen, Bretter und Läden aller Fenster"""
        d = np.full(len(p), 9.0, F)
        for sd, u, yy, w, h in s.fen:
            a, v, b = s.lokal(p, sd, u, yy)
            b = b - 0.10
            q = np.stack([a, v, b], 1)
            innen = np.maximum(ab(a) - w / 2, ab(v) - h / 2)
            e = np.maximum(
                np.maximum(np.maximum(ab(a) - w / 2 - 0.09, ab(v) - h / 2 - 0.09), ab(b) - 0.085), -innen - 0.01
            )
            e = np.minimum(e, box(q, (0, -h / 2 - 0.12, 0.06), (w / 2 + 0.17, 0.035, 0.13), 0.01))
            e = np.minimum(e, box(q, (0, h / 2 + 0.13, 0.04), (w / 2 + 0.15, 0.05, 0.11), 0.01))
            for c, l in ((a, w), (v, h)):
                n = max(2, int(round(l / 0.32)))
                g = (c / l + 0.5) * n
                e = np.minimum(
                    e, np.maximum(np.maximum(ab(g - np.round(g)) * l / n - 0.013, ab(b + 0.02) - 0.018), innen)
                )
            if w < 1.3:
                for sg in (-1, 1):
                    c = sg * (w / 2 + 0.12 + w * 0.27)
                    l = np.maximum(
                        np.maximum(ab(a - c) - w * 0.26, ab(v) - h / 2 - 0.03), ab(b - 0.10) - 0.020
                    ) + 0.010 * fuge(a - c, w * 0.13, 0.004)
                    l = np.maximum(l, 0.045 - np.sqrt((a - c) ** 2 + (v - h * 0.22) ** 2))
                    for vv in (-0.3, 0.3):
                        l = np.minimum(l, box(q, (c, vv * h, 0.13), (w * 0.25, 0.035, 0.014), 0.004))
                    e = np.minimum(e, l)
            d = np.minimum(d, e)
        return d

    def haustuer(s, p):
        """Türrahmen, Türblatt mit Bohlen, Querriegeln, Strebe und Ring"""
        x, y, z = X(p)
        a = x - s.tuer
        b = z - s.W / 2
        v = y - 1.23
        q = np.stack([a, v, b], 1)
        e = np.maximum(
            np.maximum(np.maximum(ab(a) - 0.66, ab(v - 0.05) - 1.10), ab(b - 0.06) - 0.13),
            -np.maximum(ab(a) - 0.48, v - 0.95),
        )
        t = np.maximum(np.maximum(ab(a) - 0.485, ab(v) - 0.96), ab(b) - 0.035) + 0.014 * fuge(a + 0.485, 0.194)
        for vv in (-0.62, 0.60):
            t = np.minimum(t, box(q, (0, vv, 0.045), (0.45, 0.065, 0.016), 0.004))
        t = np.minimum(t, seg(q, (-0.42, -0.56, 0.045), (0.42, 0.54, 0.045))[0] - 0.045)
        t = np.minimum(t, torus(q, (0.36, -0.02, 0.075), 0.05, 0.010, rot("x", 90)))
        return np.minimum(e, t)

    def vorbau(s, p, d):
        """Laube vor der Tür: Pfosten, Boden, Stufe, Geländer"""
        x, y, z = X(p)
        x0, x1, tief = s.laube
        zv = s.W / 2 + tief
        for xx in (x0, (x0 + x1) / 2 - 0.95, (x0 + x1) / 2 + 0.95, x1):
            d = np.minimum(d, box(p, (xx, 1.35, zv), (0.085, 1.35, 0.085), 0.015))
            for sg in (-1, 1):
                d = np.minimum(d, seg(p, (xx, 1.95, zv), (xx + sg * 0.42, 2.5, zv))[0] - 0.05)
        d = np.minimum(d, bx(p, (x0 - 0.3, 2.52, zv - 0.09), (x1 + 0.3, 2.70, zv + 0.09), 0.015))
        d = np.minimum(
            d, bx(p, (x0 - 0.2, 0.16, s.W / 2), (x1 + 0.2, 0.27, zv + 0.25), 0.01) + 0.012 * fuge(x, 0.21, 0.006)
        )
        d = np.minimum(d, bx(p, (s.tuer - 0.8, -0.1, zv + 0.2), (s.tuer + 0.8, 0.12, zv + 0.65), 0.02))
        gel = np.minimum(
            bx(p, (x0, 0.95, zv - 0.04), (x1, 1.04, zv + 0.04), 0.01),
            np.maximum(
                np.hypot(np.mod(x, 0.24) - 0.12, z - zv) - 0.028,
                np.maximum(np.maximum(0.27 - y, y - 1.0), np.maximum(x0 - x, x - x1)),
            ),
        )
        return np.minimum(d, np.maximum(gel, 0.87 - ab(x - s.tuer)))

    def scheiben(s, p):
        d = np.full(len(p), 9.0, F)
        for sd, u, y, w, h in s.fen:
            a, v, b = s.lokal(p, sd, u, y)
            d = np.minimum(d, np.maximum(np.maximum(ab(a) - w / 2 - 0.02, ab(v) - h / 2 - 0.02), ab(b - 0.02) - 0.045))
        return d + 0.0025 * noise(p, 5, 2)
