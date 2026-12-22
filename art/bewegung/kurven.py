"""Glatte Kurven durch die Schlüssel, für Zahlen und für Richtungen"""

import math

import numpy as np

from .drehung import nz, slerp


def pchip(T, Y, vv, t, ueber=0.18):
    """monotone Kurve mit etwas Überschwingen. T (n), Y (n, k), vv (n) Tempo je Schlüssel, t (m)"""
    n = len(T)
    if n == 1:
        return np.repeat(Y, len(t), 0)
    h = np.diff(T)[:, None]
    d = np.diff(Y, axis=0) / h
    m = np.zeros_like(Y)
    for i in range(1, n - 1):
        a, b = d[i - 1], d[i]
        w1, w2 = 2 * h[i] + h[i - 1], h[i] + 2 * h[i - 1]
        with np.errstate(all="ignore"):
            hm = np.where(a * b > 0, (w1 + w2) / (w1 / np.where(a == 0, 1, a) + w2 / np.where(b == 0, 1, b)), 0)
        cr = (a * h[i] + b * h[i - 1]) / (h[i] + h[i - 1])
        g = np.minimum(np.abs(a), np.abs(b)) * 3
        cr = np.clip(cr, -np.maximum(g, np.abs(hm)), np.maximum(g, np.abs(hm)))
        m[i] = (hm + (cr - hm) * ueber * 2) * vv[i]
    i = np.clip(np.searchsorted(T, t, "right") - 1, 0, n - 2)
    hh = h[i]
    u = np.clip((t - T[i])[:, None] / hh, 0, 1)
    u2, u3 = u * u, u * u * u
    return (
        Y[i] * (2 * u3 - 3 * u2 + 1)
        + m[i] * hh * (u3 - 2 * u2 + u)
        + Y[i + 1] * (-2 * u3 + 3 * u2)
        + m[i + 1] * hh * (u3 - u2)
    )


def kugel(T, D, vv, t):
    """Richtungen: weite Bögen erst teilen, dann weich verbinden"""
    TT, DD, VV = [T[0]], [nz(D[0])], [vv[0]]
    for i in range(1, len(T)):
        a, b = DD[-1], nz(D[i])
        w = math.degrees(math.acos(np.clip(a @ b, -1, 1)))
        k = int(w // 50)
        for j in range(1, k + 1):
            TT.append(T[i - 1] + (T[i] - T[i - 1]) * j / (k + 1))
            DD.append(slerp(a, b, j / (k + 1)))
            VV.append(1)
        TT.append(T[i])
        DD.append(b)
        VV.append(vv[i])
    # Zwischenpunkte sollen dem Tempo der Enden folgen, nicht gleichmäßig laufen
    Y = pchip(np.array(TT), np.array(DD), np.array(VV), t)
    return Y / np.linalg.norm(Y, axis=1)[:, None].clip(1e-6)
