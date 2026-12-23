"""Zähne, Zahnfleisch, Zunge und Tränenrand: Farbe und Relief nach dem Ort im Mund"""

import numpy as np

from karte import _fill, rausch, zellen
from kopf import weich
from scipy import ndimage as nd


def raum(k, kachel, n):
    """Orte im Mund je Bildpunkt, wie Karte, aber für die Teile neben der Haut"""
    m = np.floor(k["rest_uv"][..., 0].mean(1)) == kachel
    t, uv = k["rest_t"][m], k["rest_uv"][m].reshape(-1, 2) - [kachel, 0]
    i = t.ravel()
    a, da = _fill(
        np.c_[uv[:, 0] * n, n - uv[:, 1] * n].astype(float),
        k["rest"][i].astype(np.float64),
        np.arange(len(i)).reshape(-1, 3),
        n,
    )
    zu = nd.distance_transform_edt(da == 0, return_distances=False, return_indices=True)
    return a[tuple(zu)]


def ablegen(name, p, base, h, rough, ao=None, duenn=0.0):
    from haut import png, zu_srgb

    lu, lv = (np.clip(np.linalg.norm(np.gradient(p, axis=x), axis=2), 2e-3, 0.1) for x in (1, 0))
    nr = np.stack([-np.gradient(h, axis=1) / lu, -np.gradient(h, axis=0) / lv, np.ones_like(h)], 2)
    nr /= np.linalg.norm(nr, axis=2, keepdims=True)
    png(name + "_base", zu_srgb(base))
    png(name + "_norm", nr[..., :2] * 0.5 + 0.5)
    png(name + "_orm", np.stack([np.ones_like(h) if ao is None else ao, np.broadcast_to(rough, h.shape), 0 * h], 2))
    png(name + "_height", np.full_like(h, 0.5))
    png(name + "_mask", np.full_like(h, duenn))


def texturen(k, n=1024):
    p = raum(k, 2, n)
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    zunge = weich((1.9 - np.abs(x)) / 0.25) * weich((9.75 - z) / 0.25) * weich((-2.75 - y) / 0.2) * (y > -5.6)
    c = np.float32([0.50, 0.20, 0.175]) * (1 + 0.20 * rausch(p, 2.5, 3, 1)[..., None])
    r = np.float32([0.46, 0.185, 0.16]) * (1 + 0.15 * rausch(p, 5, 3, 2)[..., None])
    noppen = zellen(p, 9.0, (1, 1, 1), 3)
    r = r * (1 - 0.35 * np.exp(-((x / 0.10) ** 2)))[..., None] + 0.09 * weich((0.35 - noppen[..., 0]) / 0.2)[..., None]
    base = c * (1 - zunge[..., None]) + r * zunge[..., None]
    h = zunge * 0.022 * np.exp(-((noppen[..., 0] / 0.3) ** 2)) + (1 - zunge) * 0.012 * rausch(p, 6, 3, 4)
    ablegen("mund", p, base, h.astype(np.float32), 0.26)
    p = raum(k, 3, n)
    y = p[..., 1]
    mitte = -3.35
    spitze = np.where(y > mitte, weich((mitte + 0.42 - y) / 0.35), weich((y - mitte + 0.42) / 0.35))
    hals = np.where(y > mitte, weich((y - mitte - 0.75) / 0.35), weich((mitte - 0.75 - y) / 0.35))
    c = np.float32([0.62, 0.52, 0.35]) * (1 + 0.10 * rausch(p, 3, 3, 5)[..., None])
    c = c * (1 - hals[..., None] * [0.10, 0.25, 0.42]) * (1 - spitze[..., None] * [0.16, 0.12, 0.05])
    c *= 1 - 0.22 * weich((rausch(p, 7, 3, 6) - 0.1) / 0.3)[..., None] * [0.5, 0.8, 1]
    h = 0.004 * rausch(p * [1, 0.35, 1], 9, 3, 7) + 0.004 * rausch(p, 3, 2, 8)
    ablegen("zahn", p, c, h.astype(np.float32), 0.20)
    q = np.zeros((64, 64, 3), np.float32)
    q[..., 0], q[..., 1] = np.meshgrid(np.arange(64) * 0.02, np.arange(64) * 0.02)
    f = rausch(q, 3, 3, 9)
    ablegen("traene", q, np.float32([0.50, 0.33, 0.28]) * (1 + 0.08 * f[..., None]), 0.002 * f, 0.05)


if __name__ == "__main__":
    texturen(np.load("cache/gesichter/kopf.npz"))
