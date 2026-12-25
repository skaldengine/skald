"""Schnelles Vorschaubild eines Netzes ohne Blender und ohne Engine: Tiefenbild mit zwei Lichtern"""

import numba as nb
import numpy as np


def normals(p, t):
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    n = np.zeros_like(p, np.float64)
    for k in range(3):
        for a in range(3):
            n[:, a] += np.bincount(t[:, k], f[:, a], len(p))
    return n / np.linalg.norm(n, axis=1, keepdims=True).clip(1e-12)


@nb.njit(cache=True)
def draw(xy, z, a, t, w, h):
    """Eigenschaften a (N,K) mit Tiefentest über das Bild legen"""
    out = np.zeros((h, w, a.shape[1]))
    zb = np.full((h, w), -1e9)
    for k in range(len(t)):
        i, j, l = t[k]
        x0, y0, x1, y1, x2, y2 = xy[i, 0], xy[i, 1], xy[j, 0], xy[j, 1], xy[l, 0], xy[l, 1]
        d = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
        if abs(d) < 1e-12:
            continue
        for y in range(max(0, int(min(y0, y1, y2))), min(h - 1, int(max(y0, y1, y2)) + 1) + 1):
            for x in range(max(0, int(min(x0, x1, x2))), min(w - 1, int(max(x0, x1, x2)) + 1) + 1):
                px, py = x + 0.5, y + 0.5
                b = ((px - x0) * (y2 - y0) - (x2 - x0) * (py - y0)) / d
                c = ((x1 - x0) * (py - y0) - (px - x0) * (y1 - y0)) / d
                if b < -1e-6 or c < -1e-6 or b + c > 1 + 1e-6:
                    continue
                q = z[i] * (1 - b - c) + z[j] * b + z[l] * c
                if q > zb[y, x]:
                    zb[y, x] = q
                    for m in range(a.shape[1]):
                        out[y, x, m] = a[i, m] * (1 - b - c) + a[j, m] * b + a[l, m] * c
    return out, zb


def shot(p, t, yaw=0, size=(300, 380), scale=14, mid=(0, 0.5, 0), col=None, nrm=None):
    """p in Zentimetern, Gesicht nach +z"""
    n = normals(p, t) if nrm is None else nrm
    a = np.radians(yaw)
    r = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    q, n = (p - mid) @ r.T, n @ r.T
    w, h = size
    xy = np.stack([q[:, 0] * scale + w / 2, h / 2 - q[:, 1] * scale], 1)
    c = np.full((len(p), 3), 0.7) if col is None else col
    o, z = draw(xy, q[:, 2].astype(np.float64), np.concatenate([n, c], 1).astype(np.float64), t, w, h)
    m = o[..., :3] / np.linalg.norm(o[..., :3], axis=2, keepdims=True).clip(1e-6)
    li = lambda d, k: np.clip(m @ (np.array(d) / np.linalg.norm(d)), 0, 1)[..., None] * k
    s = li([-0.7, 0.6, 0.6], 0.95) + li([0.9, 0.1, 0.3], 0.25) + 0.10
    i = np.where((z > -1e8)[..., None], o[..., 3:] * s, 0.12)
    return (np.clip(i, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8)
