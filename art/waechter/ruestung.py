"""Kettenhemd, Schurz, Harnisch und der Kern darunter"""

import numpy as np

import skraw
from figure import cloth, mirror, part, plate, solid
from sdf import V, ball, cone, ell, groove, limb, noise, smax, smin, st
from .gestalt import R, TOP, TR, W_, arm, dents, frost, ring, wear


@part("f", "f_chain")
def kette():
    def f(p):
        q = mirror(p)
        d = smin(TR(p, 0.004), arm(q, [(0, 0.092), (0.3, 0.080), (0.5, 0.066), (1, 0.050)]), 0.07)
        d = smax(smax(d, 0.92 - p[:, 1], 0.01), (q - R.W) @ R.d, 0.01)
        l = smin(
            limb(q, R.H + V(0, 0.02, 0), R.N, [(0, 0.112), (0.4, 0.100), (1, 0.072)]),
            limb(q, R.N, R.F, [(0, 0.072), (0.3, 0.070), (1, 0.055)]),
            0.03,
        )
        return smin(d, l, 0.03) + noise(p, V(7, 22, 7), 2, seed=2) * 0.004

    return solid(f, (-0.72, 0.12, -0.18), (0.72, 1.64, 0.20), 0.0032, W_(TOP + ["fore", "leg", "shin"], 0.08))


@part("f", "f_chain")
def schurz():
    pos = lambda u, v: (
        ring(u * 2 * np.pi, v)
        * (
            1
            + V(1, 0, 1)
            * (np.cos(u * 2 * np.pi * 13 + noise(np.stack([u * 9, v * 2, 0 * u], 1), 1, 2) * 2) * 0.05 * v)[:, None]
        )
    )
    P, N, T, uv, u, v = cloth(
        pos, 560, 160, 0.007, (1.6, 0.40), 1, lambda u: 0.97 + 0.03 * np.sign(np.sin(u * 2 * np.pi * 36))
    )
    J, W = R.sheet_weights("skirt", u % 1.0, v, True)
    J, W = R.blend(R.weights(P, ["hips"], 0.1), (J, W), st(0.0, 0.25, v))
    C = np.stack([0.5 + 0.5 * st(0, 0.9, v), 0.35 * st(0.9, 1, v), 0.5 + 0 * u, 0 * u], 1)
    return skraw.Part(None, P, N, T, uv, C, J, W)


@part("f", "f_iron")
def harnisch():
    def f(p):
        q = mirror(p)
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        ax = q[:, 0]
        front = st(0.02, -0.06, z)
        s = (
            smin(TR(p, 0.028), ell(q, (0.095, 1.375, -0.075), (0.115, 0.100, 0.105)), 0.06)
            - front * 0.022 * np.exp(-((ax / 0.030) ** 2)) * st(1.12, 1.3, y)
            + wear(p)
            + dents(p)
        )
        # Rippen, Zierlinien und Runenband
        for k in (0.060, 0.118):
            s = s - 0.0032 * np.exp(-(((ax - k - 0.16 * (y - 1.12) * (y > 1.12)) / 0.0055) ** 2)) * st(
                1.08, 1.12, y
            ) * st(1.46, 1.40, y)
        s = groove(s, y - 1.455 - 0.05 * ax, 0.0035, 0.0035)
        s = groove(s, y - 1.428 - 0.05 * ax, 0.0035, 0.0035)
        a = np.arctan2(x, -z)
        s = s + 0.0022 * ((np.abs(((a * 22) % 1) - 0.5) < 0.13) | (np.abs(((a * 22 + y * 31) % 1) - 0.5) < 0.09)) * (
            np.abs(y - 1.4415 - 0.05 * ax) < 0.009
        )
        reg = smax(1.085 - 0.05 * np.exp(-((ax / 0.06) ** 2)) * (z < 0) - y, y - 1.500, 0.015)
        reg = smax(reg, -cone(q, R.A - V(0.02, 0, 0), R.A + R.d * 0.3, 0.090, 0.115), 0.015)
        reg = smax(reg, -ell(p, (0, 1.56, -0.01), (0.112, 0.085, 0.125)), 0.012)
        reg = smax(reg, -(ball(p, (0, 1.315, -0.200), 0.047)), 0.006)
        d = plate(s, reg, 0.006, 0.006, 0.009)
        # Bauchreifen
        for i in range(4):
            yy = 1.085 - 0.052 * i
            e = TR(p, 0.024 + 0.008 * i + 0.10 * (yy - y)) + wear(p)
            d = np.minimum(
                d,
                plate(
                    e,
                    smax(
                        smax(yy - 0.040 - y, y - yy - 0.018, 0.004),
                        -(ell(p, (0, 0.90, -0.2), (0.03, 0.02, 0.05))),
                        0.004,
                    ),
                    0.0045,
                    0.0035,
                    0.006,
                ),
            )
            a2 = np.abs(((a * 9 / np.pi + 0.5) % 1) - 0.5) * 0.1
        # Kragen
        d = np.minimum(
            d,
            plate(
                cone(p, (0, 1.50, 0.02), (0, 1.60, 0.005), 0.135, 0.098) + wear(p),
                smax(1.505 - y, y - 1.590 + 0.10 * np.clip(-z, 0, 1), 0.01),
                0.005,
                0.005,
                0.007,
            ),
        )
        return d

    def f2(p):
        d = f(p)
        q = mirror(p)
        c = V(0, 1.315, -0.195)
        L = p - c
        r = np.sqrt(L[:, 0] ** 2 + L[:, 1] ** 2)
        return np.minimum(
            d,
            plate(
                TR(p, 0.046),
                np.abs(r - 0.056) - 0.011 - 0.006 * np.cos(np.arctan2(L[:, 1], L[:, 0]) * 8),
                0.008,
                0.003,
                0.005,
            )
            + (p[:, 2] > 0) * 0.5,
        )

    return solid(
        f2,
        (-0.33, 0.87, -0.27),
        (0.33, 1.64, 0.24),
        0.0024,
        W_(["hips", "spine", "chest", "neck"], 0.05),
        col=lambda P, N, C: frost(P, N, C, 0.55),
    )


@part("f", "f_glut")
def kern():
    return solid(
        lambda p: (
            ell(p, (0, 1.315, -0.176), (0.046, 0.046, 0.026))
            + noise(p, 40, 2) * 0.004
            - 0.004 * np.abs(noise(p, 90, 1))
        ),
        (-0.07, 1.25, -0.22),
        (0.07, 1.38, -0.13),
        0.0014,
        W_(["spine", "chest"], 0.05),
    )
