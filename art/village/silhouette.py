import numpy as np

from sdf import F
from .wood import down


class Silhouette:
    def __init__(s, seed, L, W, H, steep, door, fen, fireplace, before=0.55, arbour=None):
        s.s, s.L, s.W, s.H, s.k, s.door, s.fen, s.fireplace, s.before, s.arbour = (
            seed,
            L,
            W,
            H,
            steep,
            door,
            fen,
            fireplace,
            before,
            arbour,
        )
        s.first = H + W / 2 * steep
        s.c, s.n = 1 / np.hypot(1, steep), steep / np.hypot(1, steep)
        s.T = (W / 2 + before) / s.c

    def local(s, p, sd, u, y):
        a = (p[:, 0] if sd in "vh" else p[:, 2]) - u
        b = (p[:, 2] if sd in "vh" else p[:, 0]) * (1 if sd in "vr" else -1) - (s.W / 2 if sd in "vh" else s.L / 2)
        return a, p[:, 1] - y, b

    def hole(s, p):
        d = np.full(len(p), 9.0, F)
        for sd, u, y, w, h in s.fen + [("v", s.door, 1.23, 1.02, 1.95)]:
            a, v, b = s.local(p, sd, u, y)
            d = np.minimum(d, np.maximum(np.maximum(down(a) - w / 2, down(v) - h / 2), down(b) - 0.45))
        return d

    def roof(s, p):
        y = p[:, 1] - s.first
        q = down(p[:, 2])
        return y * s.c + q * s.n, q * s.c - y * s.n
