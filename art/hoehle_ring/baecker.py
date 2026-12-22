"""Backt Relief zu Farbe, Normale, Rauheit und Metall"""

import os

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, zoom

from orte import ROOT
from sdf import noise, st
from .ring import ringbild
from .siegel import siegelbild
from .stoffe import bronze, kratzer, lin, normalen, puetz, srgb, steinboden
from .zeichnung import RM

TEX = ROOT + "/games/hoehle/textures/"


def backe(name, t, ziel, sb, sh):
    """Ein Bild: name ring oder siegel, t Tafel mit dem Relief, ziel Größe, sb und sh Farbe und Höhe des Steins"""
    h, b = t.H.shape
    rund = name == "ring"
    grob = lambda f: zoom(f, (h / f.shape[0], b / f.shape[1]), order=1, grid_mode=True, mode="nearest")[:h, :b].astype(
        "f4"
    )
    np.save(
        TEX + f"../../../cache/{name}_relief.npy",
        gaussian_filter(t.H, 0.05 * t.k, mode="nearest" if not rund else ("nearest", "wrap"))[::4, ::4].astype("f4"),
    )

    def netz(n):
        return np.meshgrid((np.arange(b // n) + 0.5) * n / t.k + t.x0, (np.arange(h // n) + 0.5) * n / t.k + t.y0)

    def welt(n):
        x, y = netz(n)
        return ((RM + y) * np.cos(x / RM - np.pi / 2), (RM + y) * np.sin(x / RM - np.pi / 2)) if rund else (x, y)

    def rau(n, f, o, s):
        x, z = welt(n)
        return grob(noise(np.stack([x, 0 * x + s, z], -1).reshape(-1, 3).astype("f4"), f, o).reshape(x.shape))

    stein, sth = steinboden(sb, sh, welt, rau)
    gr, fl, fein = rau(4, 0.55, 4, 12), rau(4, 1.7, 4, 31), rau(2, 9.0, 4, 32)
    H, L = t.H, gaussian_filter(t.L, 0.7)
    weg = st(
        0.63,
        0.69,
        0.5 + 0.42 * fl + 0.40 * gr + 0.10 * fein - (0.12 * np.exp(-(((netz(1)[0] - 4.2) / 3.2) ** 4)) if rund else 0),
    )
    metall = st(0.06, 0.13, H) * st(0.35, 0.7, L) * (1 - weg)
    weich = gaussian_filter(H, 0.045 * t.k)
    tal = np.clip((weich - H) * 3.2, 0, 1)
    grat = np.clip((H - weich) * 4, 0, 1)
    kr = kratzer(t, h, b, rund)
    glanz, gruen, br = bronze(gr, fl, fein, H, tal, grat, kr)
    ruhe = np.clip(1 - 1.1 * tal - 0.55 * (1 - L), 0.22, 1)
    st_ = (
        stein
        * np.array([0.21, 0.25, 0.31], "f4")
        * (0.75 + 0.5 * fl[..., None])
        * (1 + 0.5 * weg * st(0.1, 0.3, H))[..., None]
    )
    mt = metall[..., None]
    F = (st_ * (1 - mt) + br * mt) * ruhe[..., None]
    x, z = welt(4)
    nass = grob(st(0.03, 0.22, puetz(x, z))) * (1 - st(0.45, 0.8, H))
    F *= (1 - 0.45 * nass)[..., None]
    R = (0.56 + 0.25 * (sth - 0.5)) * (1 - metall) + metall * (0.52 - 0.27 * glanz + 0.30 * gruen + 0.10 * fein)
    R = np.clip(R * (1 - nass) + 0.05 * nass, 0.05, 1)
    Me = metall * np.clip(1 - 0.85 * gruen, 0, 1) * (0.65 + 0.35 * glanz) * (1 - 0.6 * nass)
    N = normalen(t, h, rund, sth, fein, H, weg, metall, kr, nass)
    ao = np.clip(1 - 1.0 * tal - 0.35 * (1 - L), 0.3, 1)

    def aus(a, art):
        q = np.stack(
            [np.asarray(Image.fromarray(a[..., i].astype("f4")).resize(ziel, Image.BOX)) for i in range(a.shape[-1])],
            -1,
        )
        if art == "norm":
            q /= np.linalg.norm(q, axis=-1, keepdims=True)
            q = q * 0.5 + 0.5
        if art == "base":
            q = srgb(q)
        q = np.clip(q * 255 + 0.5, 0, 255).astype("u1")
        f = TEX + f"hoehle_{name}_{art}.png"
        Image.fromarray(q[..., 0] if art == "height" else q).save(f + ".neu", "PNG", compress_level=3)
        os.replace(f + ".neu", f)

    aus(F, "base")
    aus(N, "norm")
    aus(np.stack([ao, R, Me], -1), "orm")
    aus(np.clip(H, 0, 1)[..., None], "height")
    print("Bild", name, ziel, "Metall", round(float(metall.mean()), 3), flush=True)


def backen():
    """Relief → Farbe, Normale, Rauheit und Metall. Poliert, wo Füße gehen, Grünspan und Ruß im Grund, Stein
    dazwischen"""
    lade = lambda n, m: np.asarray(Image.open(TEX + f"hoehle_rock_2_{n}.png").convert(m), "f4") / 255
    sb, sh = lin(lade("base", "RGB")), lade("height", "L")
    for name, t, ziel in (("ring", ringbild(), (8192, 1024)), ("siegel", siegelbild(), (1024, 1024))):
        backe(name, t, ziel, sb, sh)
