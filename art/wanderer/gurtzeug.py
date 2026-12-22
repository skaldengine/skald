"""Gurte und Beschläge"""

import numpy as np

from figure import part, plate, solid
from sdf import V, ball, box, cone, loc, look, noise, rot, smax, smin, st, torus
from .gestalt import TR, W_


@part("w", "w_leather2")
def gurte():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        b = plate(TR(p, 0.026), np.abs(y - 1.005 - 0.004 * np.sin(x * 9)) - 0.024, 0.005, 0.0022, 0.004)
        n = V(0.60, -0.76, 0.25)
        n = n / np.linalg.norm(n)
        q = (p - V(0, 1.25, 0)) @ n
        s = plate(TR(p, 0.0265), smax(np.abs(q) - 0.019, 0.97 - y, 0.01), 0.005, 0.002, 0.004)
        s = s + 0.0008 * (np.abs(np.abs(q) - 0.0135) < 0.0012) * (np.abs(((y * 70) % 1) - 0.5) < 0.28)
        d = smin(b, s, 0.004)
        d = d + noise(p, 60, 2) * 0.0005
        for i in range(9):
            a = -1.9 + i * 0.16
            d = np.maximum(
                d,
                -cone(
                    p,
                    (np.sin(a) * 0.1, 1.005, -np.cos(a) * 0.1),
                    (np.sin(a) * 0.25, 1.005, -np.cos(a) * 0.25),
                    0.0026,
                    0.0026,
                ),
            )
        # Taschen
        for c, h, r in (
            ((0.158, 0.955, 0.045), (0.036, 0.046, 0.024), 82),
            ((-0.150, 0.945, 0.070), (0.030, 0.040, 0.022), -66),
            ((0.105, 0.945, 0.118), (0.040, 0.036, 0.020), 30),
        ):
            M = rot("y", r)
            L = loc(p, c, M)
            e = box(L, (0, 0, 0), h, 0.012)
            e = e + 0.004 * noise(p, 30, 2, seed=11)
            lid = box(L, (0, h[1] * 0.38, -0.003), (h[0] + 0.003, h[1] * 0.62, h[2] + 0.003), 0.012)
            lid = smax(lid, -(L[:, 1] - (-0.25 * h[1] + 0.35 * h[1] * (L[:, 0] / h[0]) ** 2)), 0.004)
            e = smin(e, lid, 0.002)
            e = np.minimum(e, ball(L, (0, -0.05 * h[1], -h[2] - 0.004), 0.0055))
            d = np.minimum(d, e)
        return d

    return solid(
        f,
        (-0.24, 0.87, -0.19),
        (0.24, 1.47, 0.20),
        0.0017,
        W_(["hips", "spine", "chest"], 0.08),
        env=lambda p: TR(p, 0.017),
    )


@part("w", "w_gold")
def beschlag():
    def f(p):
        q = p - V(0.012, 1.005, -0.140)
        fr = np.abs(box(q, (0, 0, 0), (0.026, 0.030, 0.004), 0.006)) - 0.0
        fr = smax(
            box(q, (0, 0, 0), (0.027, 0.031, 0.0045), 0.006), -box(q, (0, 0, 0), (0.017, 0.021, 0.02), 0.004), 0.003
        )
        d = np.minimum(fr, cone(q, (-0.02, 0, -0.003), (0.021, 0, -0.005), 0.0026, 0.002))
        for s in (-1, 1):
            d = np.minimum(d, box(q, (s * 0.040, 0, 0.002), (0.004, 0.025, 0.003), 0.002))
        n = V(0.60, -0.76, 0.25)
        n = n / np.linalg.norm(n)
        c = V(-0.075, 1.31, -0.128)
        M = look(np.cross(n, V(0, 0, -1)), (0, 0, -1))
        L = loc(p, c, M)
        d = np.minimum(
            d,
            smax(
                box(L, (0, 0, 0), (0.027, 0.017, 0.005), 0.005), -box(L, (0, 0, 0), (0.0195, 0.010, 0.02), 0.003), 0.002
            ),
        )
        # Schließe des Umhangs: zwei Scheiben mit Wirbel
        for s in (-1, 1):
            e = p - V(s * 0.088, 1.432, -0.088)
            E = loc(e, (0, 0, 0), look(V(s * 0.45, 0.25, -0.9)))
            r = np.sqrt(E[:, 0] ** 2 + E[:, 2] ** 2)
            a = np.arctan2(E[:, 2], E[:, 0])
            k = (
                np.maximum(r - 0.024, np.abs(E[:, 1]) - 0.004 - 0.002 * np.cos(a * 3 + r * 260) * st(0.022, 0.012, r))
                - 0.001
            )
            d = np.minimum(d, k)
        for i in range(12):
            t = i / 11
            c = (
                V(-0.088, 1.432, -0.092) * (1 - t)
                + V(0.088, 1.432, -0.092) * t
                - V(0, 0.038 * np.sin(t * np.pi), 0.034 * np.sin(t * np.pi))
            )
            d = np.minimum(d, torus(p, c, 0.0062, 0.0016, rot("x", 90 if i % 2 else 20)))
        return d

    return solid(f, (-0.13, 0.96, -0.19), (0.13, 1.47, -0.05), 0.0011, W_(["hips", "spine", "chest"], 0.06))
