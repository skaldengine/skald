"""Weiches Rauschen für alle Generatoren, mit numba auf allen Kernen"""

import numpy as np

F = np.float32
_R = np.random.RandomState(4711)
_T = _R.uniform(-1, 1, (64, 64, 64)).astype(F)

try:
    import numba

    @numba.njit(parallel=True, fastmath=True, cache=True)
    def schnell(q, T, o, g):
        """Dasselbe wie _langsam, auf allen Kernen"""
        r = np.empty(len(q), np.float32)
        for k in numba.prange(len(q)):
            x, y, z = q[k, 0], q[k, 1], q[k, 2]
            s, a, t = np.float32(0), np.float32(1), np.float32(0)
            for _ in range(o):
                i, j, l = np.floor(x), np.floor(y), np.floor(z)
                u, v, w = x - i, y - j, z - l
                u, v, w = u * u * (3 - 2 * u), v * v * (3 - 2 * v), w * w * (3 - 2 * w)
                i, j, l = int(i) & 63, int(j) & 63, int(l) & 63
                e, f, h = (i + 1) & 63, (j + 1) & 63, (l + 1) & 63
                c00 = T[i, j, l] + (T[e, j, l] - T[i, j, l]) * u
                c10 = T[i, f, l] + (T[e, f, l] - T[i, f, l]) * u
                c01 = T[i, j, h] + (T[e, j, h] - T[i, j, h]) * u
                c11 = T[i, f, h] + (T[e, f, h] - T[i, f, h]) * u
                c0, c1 = c00 + (c10 - c00) * v, c01 + (c11 - c01) * v
                s += (c0 + (c1 - c0) * w) * a
                t += a
                a *= g
                m, n = np.float32(2.03), np.float32(17.7)
                x, y, z = x * m + n, y * m + n, z * m + n
            r[k] = s / t
        return r

except ImportError:  # geht auch ohne, nur langsamer
    schnell = None


def noise(p, f=1.0, o=1, g=0.5, seed=0):
    """Weiches Rauschen −1..1, f = Wellen je Meter (Zahl oder Vektor), o = Stufen"""
    q = np.asarray(p, F) * np.asarray(f, F) + F(seed * 7.13)
    if schnell is not None:
        return schnell(q.astype(F), _T, o, F(g))
    return _langsam(q, o, g)


def _langsam(q, o, g):
    r = 0
    a = 1
    t = 0
    for _ in range(o):
        i = np.floor(q)
        d = q - i
        d = d * d * (3 - 2 * d)
        i = i.astype(np.int32)
        x, y, z = i[:, 0], i[:, 1], i[:, 2]
        dx, dy, dz = d[:, 0], d[:, 1], d[:, 2]
        g_ = lambda a_, b_, c_: _T[(x + a_) & 63, (y + b_) & 63, (z + c_) & 63]
        l = lambda u, v, w: u + (v - u) * w
        n = l(
            l(l(g_(0, 0, 0), g_(1, 0, 0), dx), l(g_(0, 1, 0), g_(1, 1, 0), dx), dy),
            l(l(g_(0, 0, 1), g_(1, 0, 1), dx), l(g_(0, 1, 1), g_(1, 1, 1), dx), dy),
            dz,
        )
        r = r + n * a
        t += a
        a *= g
        q = q * 2.03 + 17.7
    return r / t
