"""Stein, Kratzer, Bronze und Normalen für die Texturen"""

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter

from sdf import noise, st
from .zeichnung import RM


def puetz(x, z):
    rn = lambda f, o, s: noise(np.stack([x, 0 * x + s, z], -1).reshape(-1, 3).astype("f4"), f, o).reshape(np.shape(x))
    return 0.55 * rn(0.16, 3, 2) + 0.45 * rn(0.7, 3, 3)


lin = lambda c: np.where(c < 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
srgb = lambda c: np.where(c < 0.0031308, c * 12.92, 1.055 * np.clip(c, 1e-6, 1) ** (1 / 2.4) - 0.055)


def steinboden(sb, sh, welt, rau):
    """Stein aus zwei verdreht gekachelten Lagen, damit sich nichts wiederholt"""
    x, z = welt(1)
    n = sb.shape[0]
    holen = lambda B, w, g: B[
        ((x * np.sin(w) + z * np.cos(w)) / g * n).astype(int) % n,
        ((x * np.cos(w) - z * np.sin(w)) / g * n).astype(int) % n,
    ]
    wahl = st(-0.12, 0.12, rau(4, 0.9, 3, 21))
    stein = holen(sb, 0.4, 2.2) * wahl[..., None] + holen(sb, 2.1, 1.7) * (1 - wahl[..., None])
    sth = holen(sh, 0.4, 2.2) * wahl + holen(sh, 2.1, 1.7) * (1 - wahl)
    return stein, sth


def kratzer(t, h, b, rund):
    """Kratzer von Sohlen und Klingen"""
    k = Image.new("L", (b, h))
    D = ImageDraw.Draw(k)
    r_ = np.random.default_rng(8)
    for _ in range(5200 if rund else 700):
        q = r_.uniform(0, [b, h])
        w = r_.uniform(0, 2 * np.pi)
        l = r_.exponential(0.22) * t.k
        D.line([tuple(q), tuple(q + l * np.array([np.cos(w), np.sin(w)]))], fill=int(r_.uniform(60, 220)))
    kr = np.asarray(k, "f4") / 255
    return kr


def bronze(gr, fl, fein, H, tal, grat, kr):
    """Bronze: Glanz, wo Füße gehen, Grünspan im Grund"""
    glanz = np.clip(0.30 + 0.55 * grat + 0.5 * gr + 0.35 * fl + 0.18 * fein + 0.5 * kr - 1.3 * tal, 0, 1) * st(
        0.15, 0.5, H
    )
    gruen = np.clip(st(-0.02, 0.26, tal * 0.9 + 0.36 * fl - 0.20 * gr + 0.12 * fein) * (1 - 0.75 * glanz), 0, 1)
    dunkel, hell, span = (
        np.array([0.135, 0.074, 0.033], "f4"),
        np.array([0.70, 0.44, 0.185], "f4"),
        np.array([0.085, 0.19, 0.145], "f4"),
    )
    br = dunkel + (hell - dunkel) * glanz[..., None]
    br = br * (1 - gruen[..., None]) + span * (0.65 + 0.5 * fein[..., None]) * gruen[..., None]
    return glanz, gruen, br


def normalen(t, h, rund, sth, fein, H, weg, metall, kr, nass):
    """Höhe in Metern: was das Netz nicht trägt"""
    z_ = (
        0.042 * (H * (1 - 0.6 * weg) - gaussian_filter(H, 0.05 * t.k))
        + 0.010 * sth * (1 - metall)
        - 0.0009 * kr
        + 0.0010 * fein * metall
        - 0.004 * weg * st(0.05, 0.15, H)
    )
    z_ *= 1 - 0.93 * nass
    gx = np.gradient(z_, axis=1) * t.k
    gy = np.gradient(z_, axis=0) * t.k
    if rund:
        gx *= RM / (RM + t.y0 + (np.arange(h)[:, None] + 0.5) / t.k)
    N = np.stack([-gx, -gy, np.ones_like(gx)], -1)
    N /= np.linalg.norm(N, axis=-1, keepdims=True)
    return N
