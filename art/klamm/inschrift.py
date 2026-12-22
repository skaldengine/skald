"""Verwitterte Steine mit eingehauener Schrift"""

import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates

from skraw import Part, write
from terrain import fbm, ss
from .verlauf import SPIEL


def stele():
    """Drei verwitterte Steine mit eingehauener Schrift, 1,8 m hoch. Vorn ist +z"""
    from PIL import Image, ImageDraw

    for k in range(3):
        r = np.random.default_rng(40 + k)
        B, D, H = (0.42, 0.17, 1.85), (0.47, 0.15, 1.65), (0.38, 0.20, 2.0)
        b, d, h = (B, D, H)[k]
        # Zeichen aus Strichen auf einem Raster, in Spalten wie auf alten Siegeln. 1 Pixel = 1 mm
        W, Q = int(2 * b * 1000), int(h * 1000)
        im = Image.new("L", (W, Q))
        z = ImageDraw.Draw(im)
        g = 150 if k != 1 else 128
        sp = 3 if k != 1 else 5
        x0 = W / 2 - (sp - 1) * g * 1.12 / 2
        for c in range(sp):
            for l in range(int((h - 0.75) * 1000 / (g * 1.08))):
                cx, cy = x0 + c * g * 1.12, 260 + l * g * 1.08
                R = lambda a: (cx + (a[0] - 1.5) * g * 0.24, cy + (a[1] - 1.5) * g * 0.24)
                w = int(g * 0.085)
                kn = [(i, j) for i in range(4) for j in range(4)]
                r.shuffle(kn)
                if r.random() < 0.55:
                    z.rounded_rectangle([*R((0, 0)), *R((3, 3))], g * 0.08, outline=255, width=w)
                for a, e in zip(kn[:5], kn[5:10]):
                    a, e = tuple(a), tuple(e)
                    e = (a[0], e[1]) if r.random() < 0.5 else (e[0], a[1])
                    if a != e:
                        z.line([R(a), R(e)], 255, w)
                        [
                            z.ellipse([R(q)[0] - w / 2, R(q)[1] - w / 2, R(q)[0] + w / 2, R(q)[1] + w / 2], 255)
                            for q in (a, e)
                        ]
                if r.random() < 0.4:
                    q = R((1.5, 1.5))
                    z.ellipse(
                        [q[0] - g * 0.13, q[1] - g * 0.13, q[0] + g * 0.13, q[1] + g * 0.13], outline=255, width=w
                    )
        T = gaussian_filter(np.asarray(im) / 255.0, 2.2)
        nu, nv = 560, 470
        t = np.linspace(0, 2 * np.pi, nu, endpoint=False)
        f = np.sign
        e = 0.28
        X, Z = b * f(np.cos(t)) * np.abs(np.cos(t)) ** e, d * f(np.sin(t)) * np.abs(np.sin(t)) ** e
        s = np.r_[0, np.cumsum(np.hypot(np.diff(np.r_[X, X[0]]), np.diff(np.r_[Z, Z[0]])))]
        q = np.linspace(0, s[-1], nu, endpoint=False)
        X, Z = np.interp(q, s, np.r_[X, X[0]]), np.interp(q, s, np.r_[Z, Z[0]])
        V = np.r_[np.linspace(-0.35, h, nv), np.full(24, h)]
        eng = np.r_[np.ones(nv), np.linspace(1, 0.02, 24)]
        PX = np.outer(eng, X) * (1 - 0.10 * np.clip(V / h, 0, 1) ** 2)[:, None]
        PZ = np.outer(eng, Z) * (1 - 0.14 * np.clip(V / h, 0, 1))[:, None]
        PY = np.repeat(V[:, None], nu, 1)
        P = np.stack([PX, PY, PZ], -1).reshape(-1, 3)
        n, m = len(V), nu
        i = np.arange(n * m).reshape(n, m)
        a, bb, c, dd = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
        F = np.concatenate([np.stack([a, c, bb], -1).reshape(-1, 3), np.stack([a, dd, c], -1).reshape(-1, 3)])

        def nrm(X):
            fn = np.cross(X[F[:, 1]] - X[F[:, 0]], X[F[:, 2]] - X[F[:, 0]])
            N = np.zeros_like(X)
            [np.add.at(N, F[:, a], fn) for a in range(3)]
            return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)

        N = nrm(P)
        x, y, zz = P.T
        oben = ss(h - 0.3, h, y)
        o = k * 7.3
        # Der Kopf ist schräg abgebrochen, Kanten sind bestoßen, die Fläche ist gewellt
        P[:, 1] -= oben * (0.16 * ss(-b, b, x * (1 if k % 2 else -1)) + 0.10 * (0.5 + 0.5 * fbm(x * 4 + o, zz * 4, 3)))
        kante = np.clip((np.abs(x) / b) ** 6 + (y / h) ** 14, 0, 1)
        tief = (
            0.020 * fbm(x * 2.2 + o, y * 2.2 + zz * 2, 4)
            + 0.006 * fbm(x * 11, y * 11 + zz * 9 + o, 4)
            - kante * 0.045 * np.maximum(fbm(x * 5 + zz * 5 + o, y * 5, 4), 0)
        )
        vorn = (N[:, 2] > 0.6) & (y > 0.05) & (y < h)
        schrift = np.where(
            vorn, map_coordinates(T, [np.clip((h - y) * 1000, 0, Q - 1), np.clip((x + b) * 1000, 0, W - 1)], order=1), 0
        )
        weg = ss(0.15, 0.55, 0.5 + 0.6 * fbm(x * 3 + o, y * 2.4, 4) + 0.25 * (y > 0.5))
        schrift *= weg
        P += N * (tief - 0.013 * schrift)[:, None]
        N = nrm(P)
        C = np.stack(
            [
                np.clip(0.95 - 0.55 * schrift - 0.25 * ss(0.25, -0.05, y), 0, 1),
                0 * x,
                np.clip(0.35 + 0.6 * fbm(x * 2, y * 2 + o, 3), 0, 1),
                np.clip(ss(0.7, 0, y) + 0.6 * oben + 0.8 * schrift * (fbm(x * 2 + 3, y * 2, 2) > 0), 0, 1),
            ],
            1,
        )
        write(SPIEL + f"models/stele{k}.skraw", [Part("stele", P.astype("f4"), N.astype("f4"), F, None, C)])
        print("Stele", k, len(F), flush=True)
