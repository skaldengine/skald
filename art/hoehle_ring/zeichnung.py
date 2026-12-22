"""Maße des Rings und die Tafel, auf die gezeichnet wird"""

import numpy as np
from PIL import Image, ImageDraw
from scipy.interpolate import splev, splprep
from scipy.ndimage import distance_transform_edt

Image.MAX_IMAGE_PIXELS = None
RM, R0, R1 = 12.25, 9.25, 15.35
UM = 2 * np.pi * RM

SR = 3.2


def kurve(P, zu=False, n=120):
    P = np.array(list(P) + [P[0]] if zu else P, float)
    t, _ = splprep(P.T, s=0, per=zu, k=min(3, len(P) - 1))
    return np.stack(splev(np.linspace(0, 1, n), t), 1)


class Tafel:
    """H = Höhe 0…1, L = 0 in Fugen und Ritzen"""

    def __init__(t, b, h, k, x0, y0, rund=False):
        t.H, t.L = np.zeros((h, b), "f4"), np.ones((h, b), "f4")
        t.k, t.x0, t.y0, t.rund = k, x0, y0, rund

    def fenster(t, P, rand):
        q = (np.asarray(P) - [t.x0, t.y0]) * t.k
        lo = np.floor(q.min(0) - rand * t.k).astype(int)
        hi = np.ceil(q.max(0) + rand * t.k).astype(int)
        h, b = t.H.shape
        y = np.arange(max(lo[1], 0), min(hi[1], h))
        x = np.arange(lo[0], hi[0])
        x = x % b if t.rund else x[(x >= 0) & (x < b)]
        x0 = lo[0] if t.rund else max(lo[0], 0)
        return np.ix_(y, x), (len(x), len(y)), [tuple(p) for p in q - [x0, max(lo[1], 0)]]

    def flaeche(t, P, hoch=0.6, weich=0.2, luecke=0.04):
        i, g, q = t.fenster(P, luecke + 0.02)
        if min(g) < 1:
            return
        b = Image.new("L", g)
        ImageDraw.Draw(b).polygon(q, fill=255)
        m = np.asarray(b) > 0
        e = distance_transform_edt(m) / t.k
        a = distance_transform_edt(~m) / t.k
        t.L[i] = np.where(m, 1, np.where(a < luecke, 0, t.L[i]))
        t.H[i] = np.where(
            m, hoch * np.sqrt(np.clip(1 - (1 - np.clip(e / weich, 0, 1)) ** 2, 0, 1)), t.H[i] * (a > luecke * 0.8)
        )

    def strang(t, P, b0, b1, hoch=0.6, spitz=6, luecke=0.035):
        C = kurve(P)
        u = np.linspace(0, 1, len(C))
        d = np.gradient(C, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        n = np.stack([-d[:, 1], d[:, 0]], 1)
        w = (b0 + (b1 - b0) * u) * np.sqrt(np.clip(u * 12 + 0.1, 0, 1)) * (1 - u**spitz)
        t.flaeche(np.vstack([C + n * w[:, None], (C - n * w[:, None])[::-1]]), hoch, max(b0 * 0.8, 0.04), luecke)

    def ritz(t, P, b=0.05, tief=0.4, glatt=True):
        C = kurve(P) if glatt else np.asarray(P, float)
        i, g, q = t.fenster(C, b)
        if min(g) < 1:
            return
        k = Image.new("L", g)
        ImageDraw.Draw(k).line(q, fill=255, width=max(int(b * t.k), 1), joint="curve")
        m = np.asarray(k) > 0
        t.L[i] = np.where(m, 0, t.L[i])
        t.H[i] = np.where(m, t.H[i] * tief, t.H[i])
