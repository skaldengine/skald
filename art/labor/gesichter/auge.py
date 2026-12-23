"""Augapfel mit gewölbter Hornhaut und seine Textur: graublaue Iris mit Altersring, Weiß mit Adern.
Die Textur zeigt das Auge von vorn, 36 mm im Quadrat (siehe EYE_SIZE in shaders/material_face.slang)."""

import numpy as np

from karte import rausch
from kopf import KUGEL, MITTE, weich

LIMBUS, HORNHAUT, PUPILLE, BREIT = 5.9, 9.5, 1.9, 36.0  # Millimeter


def netz(seite, ringe=44, n=72):
    """Netz in Zentimetern wie kopf.py. Kugel bis hinter den Rand der Lider, vorn die Hornhaut"""
    R = KUGEL * 10
    r = np.r_[
        np.linspace(0, LIMBUS + 0.6, 22),
        np.sin(np.linspace(np.arcsin((LIMBUS + 0.6) / R), np.radians(100), ringe - 21))[1:] * R,
    ]
    th = np.r_[np.arcsin(r[:22] / R), np.linspace(np.arcsin((LIMBUS + 0.6) / R), np.radians(100), ringe - 21)[1:]]
    z = R * np.cos(th)
    kappe = np.sqrt(R**2 - LIMBUS**2) + np.sqrt(np.maximum(HORNHAUT**2 - r**2, 0)) - np.sqrt(HORNHAUT**2 - LIMBUS**2)
    k = weich((LIMBUS + 0.5 - r) / 0.9) * (th < 1)
    z = z * (1 - k) + np.maximum(kappe, z) * k
    a = np.linspace(0, 2 * np.pi, n + 1)
    p = np.stack([np.outer(r, np.cos(a)), np.outer(r, np.sin(a)), np.repeat(z[:, None], n + 1, 1)], -1)
    dr = np.gradient(p, axis=0)
    da = np.stack(
        [np.outer(np.ones_like(r), -np.sin(a)), np.outer(np.ones_like(r), np.cos(a)), np.zeros((len(r), n + 1))], -1
    )
    nr = np.cross(dr, da)
    nr[0] = [0, 0, 1]
    nr /= np.linalg.norm(nr, axis=2, keepdims=True).clip(1e-9)
    # In der Engine zeigt x andersherum, deshalb das Minus bei u
    uv = np.stack([0.5 - p[..., 0] / BREIT, 0.5 - p[..., 1] / BREIT], -1)
    i = np.arange((len(r) - 1) * (n + 1)).reshape(len(r) - 1, n + 1)[:, :-1].ravel()
    t = np.concatenate([np.stack([i, i + n + 1, i + n + 2], 1), np.stack([i, i + n + 2, i + 1], 1)])
    ao = np.ones((len(r), n + 1))
    return p.reshape(-1, 3) / 10 + MITTE[seite], nr.reshape(-1, 3), uv.reshape(-1, 2), t, ao.ravel()


def textur(n=2048):
    from haut import png, zu_srgb

    g = (np.arange(n) + 0.5) / n * BREIT - BREIT / 2
    X, Y = np.meshgrid(g, g)
    r, a = np.hypot(X, Y), np.arctan2(Y, X)
    P = np.stack([X, Y, 0 * X], 2).astype(np.float32)
    # Fasern laufen vom Rand zur Pupille und verzweigen sich
    kreis = lambda f, s, dr, okt=3: rausch(
        np.stack([np.cos(a) * f, np.sin(a) * f, r * dr], 2).astype(np.float32), 1.0, okt, s
    )
    warp = kreis(3, 1, 0.8) * 0.5
    fas = 0.55 * np.abs(kreis(26, 2, 0.55)) + 0.45 * np.abs(kreis(55, 3, 0.8)) + 0.25 * warp
    fas = np.clip(fas * 2.3, 0, 1)
    krause = 3.05 + 0.30 * kreis(5, 4, 0.0)
    innen = weich((krause - r) / 0.35)
    kry = weich((np.abs(kreis(6, 5, 0.9)) - 0.32) / 0.2) * weich((r - 2.6) / 0.6) * weich((5.0 - r) / 0.8)
    c = np.float32([0.155, 0.215, 0.235]) * (0.45 + 0.95 * fas[..., None])
    c = c * (1 - innen[..., None]) + np.float32([0.24, 0.175, 0.095]) * (0.4 + 0.9 * fas[..., None]) * innen[..., None]
    c *= 1 - 0.55 * kry[..., None]
    c *= (0.85 + 0.3 * rausch(P, 0.45, 3, 6))[..., None]
    ring = np.exp(-(((r - 5.55) / 0.42) ** 2))
    c = c * (1 - 0.62 * ring[..., None])
    alt = np.exp(-(((r - 5.05 - 0.15 * kreis(3, 7, 0)) / 0.26) ** 2)) * (0.65 + 0.35 * kreis(2, 8, 0))
    c = c * (1 - 0.45 * alt[..., None]) + np.float32([0.42, 0.45, 0.43]) * 0.45 * alt[..., None]
    pup = weich((PUPILLE + 0.05 * kreis(12, 9, 0) - r) / 0.10)
    c = c * (1 - pup[..., None]) + 0.004 * pup[..., None]
    # Weiß: elfenbein, zum Rand rosiger, mit gewundenen Adern
    w = np.float32([0.66, 0.60, 0.52]) * (1 + 0.06 * rausch(P, 0.3, 3, 10)[..., None])
    aussen = weich((r - 6.6) / 7)
    q = P + 0.9 * np.stack([rausch(P, 0.45, 3, 11 + k) for k in range(3)], 2)
    ad = np.zeros_like(r)
    for f, d, s in ((0.33, 0.009, 14), (0.75, 0.014, 15), (1.6, 0.022, 16)):
        ad = np.maximum(ad, np.exp(-((rausch(q * [0.55, 1.25, 1], f, 2, s) / d) ** 2)) * (1, 0.75, 0.5)[int(s - 14)])
    ad *= (
        aussen
        * weich((np.abs(X) - np.abs(Y) * 0.6 - 2) / 6)
        * (0.45 + 0.55 * weich((rausch(P, 0.25, 2, 17) + 0.4) / 0.6))
    )
    w = w * (1 - np.float32([0.04, 0.17, 0.19]) * aussen[..., None]) * np.exp(-ad[..., None] * [0.25, 1.1, 1.05])
    rand = weich((r - LIMBUS + 0.35) / 0.75)[..., None]
    base = c * (1 - rand) + w * rand
    h = (
        0.05 * fas * weich((LIMBUS - r) / 0.5) - 0.10 * kry - 0.06 * ad + 0.012 * rausch(P, 1.3, 3, 18) * rand[..., 0]
    ).astype(np.float32)
    mm = BREIT / n
    gx, gy = np.gradient(h, axis=1) / mm, np.gradient(h, axis=0) / mm
    nr = np.stack([-gx, -gy, np.ones_like(h)], 2)
    nr /= np.linalg.norm(nr, axis=2, keepdims=True)
    png("auge_base", zu_srgb(base))
    png("auge_norm", nr[..., :2] * 0.5 + 0.5)
    png("auge_orm", np.stack([1 - 0.35 * kry, np.full_like(h, 0.10), 0 * h], 2))
    png("auge_height", np.full_like(h, 0.5))


if __name__ == "__main__":
    textur()
