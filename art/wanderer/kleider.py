"""Hemd, Rock und Wams"""

import numpy as np

import skraw
from figure import cloth, mirror, part, plate, solid
from sdf import F, V, ball, cone, ell, noise, smax, smin, st, uni
from .gestalt import R, TOP, TR, W_, arm_d, folds


@part("w", "w_tunic")
def hemd():
    def f(p):
        q = mirror(p)
        a = arm_d(q, [(0, 0.070), (0.3, 0.061), (0.5, 0.057), (0.62, 0.058), (0.86, 0.050), (1, 0.040)])
        a = a + folds(q, R.E, R.d, 95, 0.0045, 0.11) + folds(q, R.A + R.d * 0.07, R.d, 80, 0.003, 0.07)
        t = TR(p, 0.010) + noise(p, V(5, 26, 5), 2, seed=9) * 0.004
        d = smin(t, a, 0.055) + noise(p, 34, 2, seed=1) * 0.0016
        return smax(smax(d, 0.93 - p[:, 1], 0.01), (q - R.W) @ R.d + 0.012, 0.01)

    return solid(f, (-0.62, 0.90, -0.16), (0.62, 1.54, 0.17), 0.0022, W_(TOP + ["fore"]))


@part("w", "w_tunic")
def rock():
    # Schoß des Hemds: offene Bahn, vorne geschlitzt
    def pos(u, v):
        th = 0.16 + u * (2 * np.pi - 0.32) + (u - 0.5) * -0.55 * v
        s = noise(np.stack([np.sin(th), np.cos(th), v], 1), 1.6, 2, seed=3)
        r = (
            0.170
            + 0.088 * v
            + (0.004 + 0.017 * v) * np.cos(th * 15 + s * 3)
            + noise(np.stack([u * 40, v * 18, 0 * u], 1), 1, 3, seed=4) * 0.0025
        )
        return np.stack(
            [np.sin(th) * r * 1.02, 1.005 - 0.46 * v + 0.02 * np.cos(th * 2) * v, -np.cos(th) * r * 0.84], 1
        ).astype(F)

    hem = lambda u: 0.95 + 0.05 * noise(np.stack([u * 14, 0 * u, 0 * u], 1), 1, 3, seed=12)
    P, N, T, uv, u, v = cloth(pos, 620, 210, 0.006, (1.3, 0.46), 1, hem)
    th = 0.16 + u * (2 * np.pi - 0.32)
    J, W = R.sheet_weights("skirt", th / (2 * np.pi), v, True)
    top = R.weights(P, ["hips"], 0.1)
    J, W = R.blend(top, (J, W), st(0.03, 0.25, v))
    C = np.stack(
        [
            0.55 + 0.45 * st(0, 0.9, v),
            0.55 * st(0.86, 1, v + noise(P, 40, 2) * 0.08),
            0.5 + 0.4 * noise(P, 9, 2),
            0 * u,
        ],
        1,
    )
    return skraw.Part(None, P, N, T, uv, C, J, W)


@part("w", "w_leather")
def wams():
    def f(p):
        q = mirror(p)
        t = TR(p, 0.017) + noise(p, 18, 2, seed=5) * 0.0018
        reg = uni()
        return t

    def f(p):
        q = mirror(p)
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        d = smin(TR(p, 0.016), ball(q, R.A + V(-0.022, -0.012, 0), 0.074), 0.035) + noise(p, 16, 2, seed=5) * 0.0016
        # Steppnähte: senkrechte Bahnen und Rauten auf der Brust
        th = np.arctan2(x, -z)
        lin = np.abs(((th * 5.2 / np.pi + 0.5) % 1) - 0.5) * 0.105
        d = d + 0.0030 * np.exp(-((lin / 0.0022) ** 2)) * st(1.03, 1.06, y)
        s = np.abs(((y * 36) % 1) - 0.5)
        d = d - 0.0011 * np.exp(-(((lin - 0.0055) / 0.0014) ** 2)) * (s < 0.30)
        for yy in (1.17, 1.29):
            d = d + 0.0028 * np.exp(-(((y - yy - 0.01 * np.cos(th * 2)) / 0.0024) ** 2))
        reg = smax(1.015 - y, y - 1.445, 0.02)
        arm = cone(q, R.A - V(0.01, 0, 0), R.A + R.d * 0.3, 0.062, 0.088)
        reg = smax(reg, -(arm), 0.012)
        nk = ell(p, (0, 1.50, -0.03), (0.098, 0.085, 0.13))
        reg = smax(reg, -nk, 0.012)
        fr = np.where(z < 0, 0.0045 - np.abs(x - 0.012 * np.sin(y * 9)), -1.0)
        reg = np.maximum(reg, fr)
        return plate(d, reg, 0.0045, 0.0035, 0.006)

    def col(P, N, C):
        C[:, 3] = 0.55 * st(0.35, 0.75, noise(P, 11, 3, seed=8) * 0.5 + 0.5) * st(0.0, 0.5, 1 - C[:, 0])

    return solid(f, (-0.27, 0.99, -0.18), (0.27, 1.50, 0.19), 0.0018, W_(TOP), env=lambda p: TR(p, 0.010), col=col)
