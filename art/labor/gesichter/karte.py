"""Karten im UV-Raum: Für jeden Bildpunkt der Textur steht hier, wo er auf dem Kopf liegt. Dazu Rauschen im Raum."""

import numba as nb
import numpy as np
from scipy import ndimage as nd

from blick import normals


@nb.njit(cache=True, fastmath=True)
def _fill(uv, a, t, n):
    out = np.zeros((n, n, a.shape[1]), np.float32)
    da = np.zeros((n, n), np.uint8)
    for k in range(len(t)):
        i, j, l = t[k]
        x0, y0, x1, y1, x2, y2 = uv[i, 0], uv[i, 1], uv[j, 0], uv[j, 1], uv[l, 0], uv[l, 1]
        d = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
        if abs(d) < 1e-9:
            continue
        for y in range(max(0, int(min(y0, y1, y2) - 0.5)), min(n - 1, int(max(y0, y1, y2)) + 1) + 1):
            for x in range(max(0, int(min(x0, x1, x2) - 0.5)), min(n - 1, int(max(x0, x1, x2)) + 1) + 1):
                px, py = x + 0.5, y + 0.5
                b = ((px - x0) * (y2 - y0) - (x2 - x0) * (py - y0)) / d
                c = ((x1 - x0) * (py - y0) - (px - x0) * (y1 - y0)) / d
                if b < -1e-4 or c < -1e-4 or b + c > 1.0001:
                    continue
                da[y, x] = 1
                for m in range(a.shape[1]):
                    out[y, x, m] = a[i, m] * (1 - b - c) + a[j, m] * b + a[l, m] * c
    return out, da


class Karte:
    """kachel: 0 = Gesicht, 1 = Kopf und Hals. Zeile 0 ist oben (v = 0 der Engine)"""

    def __init__(s, k, kachel, n):
        s.n = n
        q = k["quads"]
        t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        uv = k["uv"][t[..., 1]].astype(float)
        m = np.floor(uv[..., 0].mean(1)) == kachel
        t, uv = t[m], uv[m]
        p = k["p"]
        full = np.concatenate([q[:, [0, 1, 2], 0], q[:, [0, 2, 3], 0]])
        nr = normals(p, full)
        i = t[..., 0].ravel()
        c = uv.reshape(-1, 2) * [n, n] - [kachel * n, 0]
        c[:, 1] = n - c[:, 1]
        a, da = _fill(c, np.c_[p[i], nr[i]].astype(np.float64), np.arange(len(i)).reshape(-1, 3), n)
        s.da = da > 0
        # Rand auffüllen, damit kleinere Stufen nicht ins Leere greifen
        s.zu = nd.distance_transform_edt(~s.da, return_distances=False, return_indices=True)
        a = a[tuple(s.zu)]
        s.p, s.nr = a[..., :3], a[..., 3:]
        s.x, s.y, s.z = s.p[..., 0], s.p[..., 1], s.p[..., 2]
        du, dv = np.gradient(s.p, axis=1), np.gradient(s.p, axis=0)
        s.lu, s.lv = (np.clip(np.linalg.norm(d, axis=2), 1e-4, 0.2) for d in (du, dv))
        s.cm = float(np.median(np.sqrt(s.lu * s.lv)[s.da]))  # Zentimeter je Bildpunkt

    def rand(s, a):
        return a[tuple(s.zu)]

    def normale(s, h):
        """Normalenkarte (0..1) aus einem Relief in Zentimetern"""
        gx, gy = np.gradient(h, axis=1) / s.lu, np.gradient(h, axis=0) / s.lv
        q = np.stack([-gx, -gy, np.ones_like(h)], 2)
        q /= np.linalg.norm(q, axis=2, keepdims=True)
        q = s.rand(q)
        return q[..., :2] * 0.5 + 0.5

    def weich(s, a, cm):
        return nd.gaussian_filter(a, cm / s.cm)


@nb.njit(cache=True, fastmath=True)
def _h(x, y, z, k):
    n = (x * 374761393 + y * 668265263 + z * 2147483647 + k * 1274126177) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    n = ((n ^ (n >> 16)) * 2246822519) & 0xFFFFFFFF
    return ((n ^ (n >> 13)) & 0xFFFFFF) / 16777216.0


@nb.njit(parallel=True, cache=True, fastmath=True)
def zellen(p, f, s, seed):
    """Nächste und zweitnächste Zelle im Raum, dazu eine Zufallszahl der nächsten. s: Streckung je Achse"""
    h, w, _ = p.shape
    out = np.zeros((h, w, 3), np.float32)
    for y in nb.prange(h):
        for x in range(w):
            q0, q1, q2 = p[y, x, 0] * f * s[0], p[y, x, 1] * f * s[1], p[y, x, 2] * f * s[2]
            c0, c1, c2 = int(np.floor(q0)), int(np.floor(q1)), int(np.floor(q2))
            a, b, r = 9.0, 9.0, 0.0
            for i in range(-1, 2):
                for j in range(-1, 2):
                    for k in range(-1, 2):
                        u, v, o = c0 + i, c1 + j, c2 + k
                        d = (
                            (u + _h(u, v, o, seed) - q0) ** 2
                            + (v + _h(u, v, o, seed + 1) - q1) ** 2
                            + (o + _h(u, v, o, seed + 2) - q2) ** 2
                        )
                        if d < a:
                            a, b, r = d, a, _h(u, v, o, seed + 3)
                        elif d < b:
                            b = d
            out[y, x, 0], out[y, x, 1], out[y, x, 2] = np.sqrt(a), np.sqrt(b), r
    return out


@nb.njit(parallel=True, cache=True, fastmath=True)
def rausch(p, f, okt, seed):
    """Weiches Rauschen im Raum, −1 bis 1"""
    h, w, _ = p.shape
    out = np.zeros((h, w), np.float32)
    for y in nb.prange(h):
        for x in range(w):
            g, amp, tot, ff = 0.0, 1.0, 0.0, f
            for o in range(okt):
                q0, q1, q2 = p[y, x, 0] * ff + o * 7.3, p[y, x, 1] * ff + o * 3.1, p[y, x, 2] * ff + o * 5.7
                c0, c1, c2 = int(np.floor(q0)), int(np.floor(q1)), int(np.floor(q2))
                t0, t1, t2 = q0 - c0, q1 - c1, q2 - c2
                t0, t1, t2 = t0 * t0 * (3 - 2 * t0), t1 * t1 * (3 - 2 * t1), t2 * t2 * (3 - 2 * t2)
                e = 0.0
                for i in range(2):
                    for j in range(2):
                        for k in range(2):
                            m = (t0 if i else 1 - t0) * (t1 if j else 1 - t1) * (t2 if k else 1 - t2)
                            e += m * _h(c0 + i, c1 + j, c2 + k, seed + o)
                g += (e * 2 - 1) * amp
                tot += amp
                amp *= 0.5
                ff *= 2.03
            out[y, x] = g / tot
    return out
