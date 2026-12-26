import numpy as np
from sdf import F, noise, smax, st
from stuffs import hsh

from .wood import X, down, grain
from .silhouette import Silhouette


class Roofs(Silhouette):
    def shingles(s, p):
        x, y, z = X(p)
        a, t = s.roof(p)
        sd = np.sign(z)
        R, B = 0.27, 0.165
        j = np.floor((t + 0.02) / R)
        ft = (t + 0.02) / R - j
        u = x / B + hsh(j, sd, s.s) * 7 + 0.12 * np.sin(j * 3.1)
        i = np.floor(u)
        fu = np.minimum(u - i, 1 - u + i) * B
        k = hsh(i, j + sd * 50, s.s)
        ho = (
            0.030
            + 0.036 * ft
            + 0.018 * (k - 0.5)
            + 0.020 * (hsh(i, j, s.s + 9) - 0.5) * (u - i - 0.5)
            - 0.028 * np.exp(-((fu / 0.006) ** 2))
        )
        d = np.maximum(a - ho, -a - 0.055)
        return np.maximum(
            d * 0.8, np.maximum(down(x) - s.L / 2 - s.before * 0.78, t - s.T - 0.05 * (hsh(i, 5, sd) - 0.5))
        ) + grain(p, 1, s.s + 2, 0.003)

    def arbourroof(s, p):
        x0, x1, deep = s.arbour
        x, y, z = X(p)
        m = 0.42
        c = 1 / np.hypot(1, m)
        u = z - s.W / 2
        a = (y - 3.32 + u * m) * c
        t = u / c
        j = np.floor(t / 0.27)
        i = np.floor(x / 0.165 + hsh(j, 3) * 7)
        f = x / 0.165 + hsh(j, 3) * 7 - i
        ho = (
            0.03
            + 0.036 * (t / 0.27 - j)
            + 0.018 * (hsh(i, j) - 0.5)
            - 0.028 * np.exp(-((np.minimum(f, 1 - f) * 0.165 / 0.006) ** 2))
        )
        return np.maximum(
            np.maximum(a - ho, -a - 0.05),
            np.maximum(np.maximum(x0 - 0.55 - x, x - x1 - 0.55), np.maximum(-0.1 - u, u - deep - 0.55)),
        )

    def snowroof(s, p):
        x, y, z = X(p)
        a, t = s.roof(p)
        sd = np.sign(z)
        q = np.stack([x, t, sd * 3], 1).astype(F)
        n = noise(q, 0.55, 4, 0.55, seed=s.s + 20)
        w = s.L / 2 + s.before * 0.86 + 0.05 * noise(q, 1.8, 3, seed=s.s + 21)
        T = s.T + 0.10 + 0.10 * noise(q, 1.1, 3, seed=s.s + 22)
        thick = 0.20 + 0.10 * n + 0.03 * noise(q, 2.7, 3, seed=s.s + 23)
        kx, kz = s.fireplace
        thick = (
            thick
            - 0.42 * st(1.15, 0.45, np.hypot(x - kx, (z - kz) * 1.1) + 0.2 * n)
            - 0.40 * st(0.40, 0.62, noise(q, 0.8, 3, seed=s.s + 31) + 0.25 * t / s.T)
        )
        d = np.maximum(smax(a - 0.05 - thick, smax(down(x) - w, t - T, 0.16) + 0.02, 0.17), 0.028 - a) * 0.85
        if s.arbour:
            x0, x1, deep = s.arbour
            u = z - s.W / 2
            aa = (y - 3.32 + u * 0.42) * 0.922
            d = np.minimum(
                d,
                np.maximum(
                    smax(
                        aa - 0.05 - 0.17 - 0.07 * n,
                        smax(smax(x0 - 0.6 - x, x - x1 - 0.6, 0.1), np.maximum(-0.05 - u, u - deep - 0.62), 0.15),
                        0.15,
                    ),
                    0.03 - aa,
                )
                * 0.85,
            )
        return d
