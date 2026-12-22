"""Drehungen: Eulerwinkel wie in der Engine, Einheitsvektoren und Übergänge zwischen Richtungen"""

import math

import numpy as np


def eu(r):
    y, x, z = np.radians(r)
    cy, sy, cx, sx, cz, sz = math.cos(y), math.sin(y), math.cos(x), math.sin(x), math.cos(z), math.sin(z)
    return (
        np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
        @ np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
        @ np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    )


def ry(a):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])


def nz(v):
    n = np.linalg.norm(v)
    return v / n if n > 1e-9 else v


def slerp(a, b, t):
    a, b = nz(a), nz(b)
    d = np.clip(a @ b, -1, 1)
    o = math.acos(d)
    if o < 1e-4:
        return b
    if math.pi - o < 1e-3:
        b = nz(b + np.array([0.02, 0.03, 0.01]))
        d = np.clip(a @ b, -1, 1)
        o = math.acos(d)
    return (a * math.sin((1 - t) * o) + b * math.sin(t * o)) / math.sin(o)
