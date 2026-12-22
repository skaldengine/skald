"""Rauschen und Zellen, mit numba übersetzt"""

import numba as nb
import numpy as np

from sdf import F

_H = np.random.RandomState(815).uniform(-1, 1, 1 << 16).astype(F)


@nb.njit(fastmath=True, inline="always")
def _h(i, j, k):
    return _H[(i * 73856093 ^ j * 19349663 ^ k * 83492791) & 65535]


@nb.njit(fastmath=True)
def vn(x, y, z):
    i = int(np.floor(x))
    j = int(np.floor(y))
    k = int(np.floor(z))
    a = x - i
    b = y - j
    c = z - k
    a = a * a * a * (a * (a * 6 - 15) + 10)
    b = b * b * b * (b * (b * 6 - 15) + 10)
    c = c * c * c * (c * (c * 6 - 15) + 10)
    r = 0.0
    for u in (0, 1):
        for v in (0, 1):
            for w in (0, 1):
                r += _h(i + u, j + v, k + w) * (a if u else 1 - a) * (b if v else 1 - b) * (c if w else 1 - c)
    return r


@nb.njit(fastmath=True)
def fb(x, y, z, o, g):
    r = 0.0
    a = 1.0
    t = 0.0
    for _ in range(o):
        r += a * vn(x, y, z)
        t += a
        a *= g
        x = x * 2.03 + 17.7
        y = y * 2.03 + 9.2
        z = z * 2.03 + 31.1
    return r / t


@nb.njit(parallel=True, fastmath=True)
def _nz(P, f, o, g, s):
    r = np.empty(len(P), np.float32)
    for i in nb.prange(len(P)):
        r[i] = fb(P[i, 0] * f[0] + s * 7.13, P[i, 1] * f[1] + s * 3.7, P[i, 2] * f[2] + s * 5.9, o, g)
    return r


def nz(P, f=1.0, o=3, g=0.5, s=0):
    """Rauschen −1..1, f Wellen je Meter (Zahl oder drei), beliebige Form (…,3)"""
    P = np.asarray(P, F)
    q = P.reshape(-1, 3)
    return _nz(q, np.broadcast_to(np.asarray(f, np.float64), 3).copy(), o, g, s).reshape(P.shape[:-1])


@nb.njit(parallel=True, fastmath=True)
def _wo(P, f, s):
    r = np.empty((len(P), 3), np.float32)
    for n in nb.prange(len(P)):
        x = P[n, 0] * f[0] + s * 7.1
        y = P[n, 1] * f[1] + s * 3.3
        z = P[n, 2] * f[2] + s * 9.7
        i = int(np.floor(x))
        j = int(np.floor(y))
        k = int(np.floor(z))
        a = 9.0
        b = 9.0
        c = 0.0
        for u in range(-1, 2):
            for v in range(-1, 2):
                for w in range(-1, 2):
                    dx = i + u + 0.5 + 0.5 * _h(i + u, j + v, k + w) - x
                    dy = j + v + 0.5 + 0.5 * _h(i + u + 91, j + v, k + w) - y
                    dz = k + w + 0.5 + 0.5 * _h(i + u, j + v + 57, k + w) - z
                    d = np.sqrt(dx * dx + dy * dy + dz * dz)
                    if d < a:
                        b = a
                        a = d
                        c = _h(i + u, j + v, k + w + 33)
                    elif d < b:
                        b = d
        r[n, 0] = a
        r[n, 1] = b
        r[n, 2] = c * 0.5 + 0.5
    return r


def zellen(P, f, s=0):
    P = np.asarray(P, F)
    r = _wo(P.reshape(-1, 3), np.broadcast_to(np.asarray(f, np.float64), 3).copy(), s)
    return [r[:, k].reshape(P.shape[:-1]) for k in range(3)]
