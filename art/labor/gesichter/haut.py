"""Haut des Mönchs: Relief aus Falten, Hautlinien und Poren, Farbe aus Melanin und Blut, dazu die Faltenkarten.
python platz.py cpu -- python art/labor/gesichter/haut.py [Größe]"""

import os, sys
import numpy as np
from PIL import Image
from scipy import ndimage as nd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import falten as fa
from blick import normals
from karte import Karte, rausch, zellen
from kopf import Front, weich

ZW, ZIEL = "cache/gesichter/", "games/labor/textures/gesichter_"
zu_srgb = lambda a: np.where(a <= 0.0031308, a * 12.92, 1.055 * np.maximum(a, 1e-6) ** (1 / 2.4) - 0.055)


def png(name, a):
    a = (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    if a.ndim == 3 and a.shape[2] == 2:
        a = np.dstack([a, np.full(a.shape[:2], 255, np.uint8)])
    Image.fromarray(a).save(ZIEL + name + ".png", compress_level=3)


def fleck(m, x, y, z, r, beide=True):
    """Weicher Fleck im Raum, links und rechts"""
    d = ((np.abs(m.x) if beide else m.x) - x) ** 2 + (m.y - y) ** 2 + (m.z - z) ** 2
    return np.exp(-0.5 * d / r**2)


def zonen(m):
    o = {}
    o["ohr"] = (
        weich((np.abs(m.x) - 7.75) / 0.6)
        * weich((4.0 - np.abs(m.y + 0.2)) / 0.9)
        * weich((2.9 - np.abs(m.z - 0.4)) / 0.8)
    )
    o["nase"] = np.maximum(fleck(m, 0, 0.2, 13.2, 1.1), fleck(m, 1.1, -0.6, 11.5, 0.7))
    o["wange"] = fleck(m, 4.3, 0.6, 8.6, 1.5)
    o["lippe"] = weich((1 - np.hypot(m.x / 2.55, (m.y + 3.75 + 0.05 * m.x**2 * 0.6) / 0.72)) / 0.18) * (m.z > 8.2)
    o["auge"] = weich((1.55 - np.sqrt((np.abs(m.x) - 3.1) ** 2 + ((m.y - 3.3) * 1.25) ** 2)) / 0.6) * (m.z > 6.5)
    o["bart"] = weich((-1.2 - m.y + 0.10 * (np.abs(m.x) - 2)) / 1.4) * weich((m.y + 9.5) / 2) * (m.z > 1)
    o["stirn"] = weich((m.y - 5.6) / 1.2) * weich((m.z - 3) / 3)
    o["innen"] = (
        (np.abs(m.x) < 2.3) & (m.y < -3) & (m.y > -4.6) & (m.z < 9.1) & (m.z > 5) & (m.nr[..., 2] < 0.2)
    ).astype(float)
    return {k: np.asarray(v, np.float32) for k, v in o.items()}


def fein(m, z):
    """Hautlinien und Poren: Rautenmuster, auf Nase und Wangen große Poren. Zentimeter"""
    p = m.p
    warp = np.stack([rausch(p, 2.1, 2, 60 + k) for k in range(3)], 2) * 0.10
    q = p + warp
    a = zellen(q, 15.0, (1.0, 1.5, 1.0), 5)
    b = zellen(q, 31.0, (1.35, 1.0, 1.0), 9)
    linien = lambda c, w: -np.exp(-(((c[..., 1] - c[..., 0]) / w) ** 2))
    h = 0.0042 * linien(a, 0.20) + 0.0022 * linien(b, 0.22)
    # Alte Haut ist quer zur Spannung gefältelt wie Pergament
    r = rausch(p * [0.9, 5.5, 1.5], 1.6, 3, 21)
    h += 0.006 * (np.abs(r) - 0.3) * (0.5 + z["auge"])
    c = zellen(q, 8.5, (1, 1, 1), 33)
    wo = (
        np.clip(z["nase"] * 1.3 + z["wange"] * 0.8 + 0.25 + 0.3 * z["stirn"], 0, 1.2)
        * (1 - z["lippe"])
        * (1 - z["auge"])
    )
    pore = np.exp(-((c[..., 0] / (0.12 + 0.13 * c[..., 2])) ** 2)) * (c[..., 2] > 0.25)
    h -= 0.012 * pore * wo
    # Stirn und Schläfen: feine Querlinien zwischen den großen Falten
    r = rausch(p * [0.5, 6.0, 0.8], 0.9, 4, 23)
    h -= 0.010 * np.exp(-((r / 0.07) ** 2)) * np.clip(z["stirn"] + 0.5 * z["auge"], 0, 1)
    # Lippen: senkrechte Rillen
    l = rausch(p * [7.0, 1.1, 2.0], 1.4, 3, 40)
    h = h * (1 - 0.6 * z["lippe"]) - 0.020 * z["lippe"] * np.exp(-((l / 0.16) ** 2))
    return h.astype(np.float32), pore * wo


def farbe(m, z, h, pore):
    """Grundton, darüber Melanin (braun) und Blut (rot)"""
    p, n = m.p, lambda f, o, s: rausch(p, f, o, s)
    mel = 0.16 + 0.10 * n(0.35, 3, 1) + 0.09 * n(2.6, 4, 2) + 0.05 * n(9, 3, 3)
    blut = 0.30 + 0.16 * n(0.5, 3, 4) + 0.20 * n(3.4, 4, 5) + 0.10 * n(14, 2, 6)
    blut += 0.55 * z["nase"] + 0.42 * z["wange"] + 0.45 * z["ohr"] + 0.20 * z["auge"] - 0.12 * z["stirn"]
    # Altersflecken und Sommersprossen
    for f, s, r, k in ((0.55, 71, 0.30, 0.26), (1.3, 72, 0.30, 0.24), (3.6, 73, 0.24, 0.16)):
        c = zellen(p + 0.24 / f**0.5 * np.stack([n(2.4, 4, s + a) for a in range(3)], 2), f, (1, 1, 1), s)
        da = weich((r * (0.4 + c[..., 2]) - c[..., 0]) / 0.16) * (c[..., 2] > 0.70)
        mel += k * da * (0.35 + 0.65 * weich((m.y - 1.5) / 3)) * (1 - z["auge"]) * (0.8 + 0.4 * n(6, 2, s + 9))
    # Äderchen auf Nase und Wangen
    v = np.abs(rausch(p + 0.25 * np.stack([n(1.6, 2, 80 + a) for a in range(3)], 2), 2.2, 2, 84))
    w = np.abs(rausch(p + 0.12 * np.stack([n(3, 2, 87 + a) for a in range(3)], 2), 4.6, 2, 90))
    ader = np.exp(-((v / 0.012) ** 2)) + 0.7 * np.exp(-((w / 0.016) ** 2))
    blut += 0.75 * ader * np.clip(z["nase"] * 1.2 + z["wange"] - 0.25, 0, 1) * weich((n(0.9, 2, 95) + 0.25) / 0.5)
    tief = np.clip(-(h - m.weich(h, 0.10)) / 0.02, 0, 1.5)
    blut += 0.08 * tief
    mel += 0.09 * tief + 0.12 * pore
    c = np.float32([0.76, 0.55, 0.45]) * np.exp(
        -mel[..., None] * [0.55, 1.05, 1.60] - blut[..., None] * [0.12, 0.64, 0.54]
    )
    # Dünne Lider schimmern violett, Bartschatten ist kühl
    c *= 1 - z["auge"][..., None] * [0.16, 0.24, 0.14]
    c = c * (1 - 0.55 * z["lippe"][..., None]) + 0.55 * z["lippe"][..., None] * np.float32([0.42, 0.185, 0.16]) * (
        1 + 0.25 * n(5, 3, 97)[..., None]
    )
    c *= 1 - z["bart"][..., None] * [0.10, 0.06, 0.03]
    return c * (1 - z["innen"][..., None]) + z["innen"][..., None] * np.float32([0.34, 0.075, 0.065])


def satz(name, m, z, h, base, orm, mask):
    png(name + "_base", zu_srgb(m.rand(base)))
    png(name + "_norm", m.normale(h))
    png(name + "_orm", m.rand(orm))
    png(name + "_mask", m.rand(mask))
    png(name + "_height", np.full(h.shape, 0.5))


def haut(name, kachel, gr, k, f):
    m = Karte(k, kachel, gr)
    z = zonen(m)
    h, pore = fein(m, z)
    if kachel == 0:
        rng, rel = np.random.default_rng(3), fa.Relief(m, f)
        alt = fa.stirn(rng, 0.055) + fa.kraehen(rng, 0.040) + fa.unterlid(rng, 0.030) + fa.wange(rng, 0.030)
        alt += fa.zorn(rng, 0.045) + fa.nase(rng, 0.018) + fa.mund(rng, 0.030) + fa.hals(rng, 0.055)
        w = rel(alt, 1)
        h += w * (0.8 + 0.5 * rausch(m.p, 1.7, 2, 50))
    else:
        w = np.zeros_like(h)
        h *= 0.6
    h += 0.030 * rausch(m.p, 1.3, 3, 55) * (1 - z["lippe"])
    # Grobes geht in die Ecken des Netzes, nur der Rest in die Normalenkarte
    grob = m.weich(h, 0.13)
    base = farbe(m, z, h, pore)
    hohl = np.clip(1 + (h - m.weich(h, 0.06)) / 0.030, 0.35, 1) * np.clip(1 + (h - m.weich(h, 0.30)) / 0.12, 0.45, 1)
    r = (
        0.50
        + 0.05 * rausch(m.p, 5, 3, 57)
        - 0.10 * z["nase"]
        - 0.06 * z["stirn"]
        - 0.13 * z["lippe"]
        - 0.05 * z["auge"]
    )
    r += 0.10 * (1 - hohl) - 0.25 * z["innen"]
    orm = np.stack([hohl, r, np.zeros_like(r)], 2)
    duenn = np.clip(z["ohr"] + 0.45 * fleck(m, 1.55, -0.7, 11.0, 0.45) + 0.2 * z["auge"], 0, 1)
    satz(name, m, z, h - grob, base, orm, duenn)
    j = max(1, gr // 1024)
    np.savez_compressed(ZW + name + "_grob.npz", h=grob[::j, ::j].astype(np.float32))
    return m, base


def faltenkarten(gr, k, f):
    """Zwei Sätze mit je vier Masken, siehe docs/en/faces.md"""
    m = Karte(k, 0, gr)
    z, rng, rel = zonen(m), np.random.default_rng(8), fa.Relief(m, f)
    G = weich
    ax = np.abs(m.x)
    wo = dict(
        stirn=G((m.y - 6.1) / 0.6) * G((11.5 - m.y) / 1.5) * G((m.z - 4) / 2),
        kraehen=np.clip(fleck(m, 5.4, 3.2, 7.4, 1.25) * 1.6 + fleck(m, 3.3, 2.2, 9, 0.9), 0, 1),
        wange=np.clip(fleck(m, 3.6, -1.6, 9, 1.8) * 1.5, 0, 1),
        kinn=np.clip(np.exp(-0.5 * ((ax / 1.9) ** 2 + ((m.y + 5.8) / 1.0) ** 2)) * 1.5 * (m.z > 6), 0, 1),
        zorn=np.exp(-0.5 * ((ax / 1.15) ** 2 + ((m.y - 5.6) / 1.1) ** 2)) * (m.z > 7),
        nase=np.clip(np.exp(-0.5 * (((ax - 0.9) / 0.8) ** 2 + ((m.y - 2.4) / 1.2) ** 2)) * 1.4 * (m.z > 8), 0, 1),
        mund=np.clip(np.exp(-0.5 * ((m.x / 2.2) ** 2 + ((m.y + 3.6) / 1.0) ** 2)) * 1.6 * (m.z > 6), 0, 1),
        hals=G((-8.2 - m.y) / 1.2) * (m.z > 0),
    )
    h = {
        n: rel(getattr(fa, n)(rng, t), 5)
        for n, t in dict(
            stirn=0.105, kraehen=0.075, wange=0.10, kinn=0.09, zorn=0.12, nase=0.07, mund=0.06, hals=0.10
        ).items()
    }
    h["kraehen"] += rel(fa.unterlid(rng, 0.06), 6)
    traene = traenen(m, f)
    rot = np.clip(z["wange"] * 1.1 + z["nase"] * 1.1 + z["ohr"] + z["auge"] * 0.7 + 0.35 * z["stirn"] + 0.12, 0, 1)
    for name, vier, mask in (
        ("falten_a", ("stirn", "kraehen", "wange", "kinn"), traene),
        ("falten_b", ("zorn", "nase", "mund", "hals"), rot),
    ):
        s = sum(h[n] * wo[n] for n in vier)
        w = [np.asarray(wo[n], np.float32) for n in vier]
        png(name + "_base", zu_srgb(m.rand(np.stack(w[:3], 2))))
        png(name + "_height", m.rand(w[3]))
        png(name + "_norm", m.normale(s))
        hohl = np.clip(1 + (s - m.weich(s, 0.12)) / 0.07, 0.4, 1)
        png(name + "_orm", m.rand(np.stack([hohl, np.full_like(hohl, 0.5), 0 * hohl], 2)))
        png(name + "_mask", m.rand(mask))


def traenen(m, f):
    """Laufbahn der Tränen: 1 am Lid, 0 am Bart"""
    from scipy.spatial import cKDTree
    from kopf import bogen

    o = np.zeros(m.p.shape[:2], np.float32)
    bahnen = [
        ([(2.5, 3.05), (2.3, 2.3), (2.15, 1.2), (2.5, 0.0), (3.0, -1.5), (3.2, -3)], 0.13),
        ([(3.7, 2.95), (3.9, 2.0), (4.1, 0.8), (4.0, -0.6), (4.3, -2.2)], 0.09),
    ]
    for pts, b in bahnen:
        for s in (1, -1):
            c = f(bogen(np.array(pts) * [s, 1.0] + [0.08 * s, 0], 0.02))
            d, i = cKDTree(c).query(m.p.reshape(-1, 3), distance_upper_bound=b * 2, workers=8)
            t = np.where(np.isfinite(d), 1 - i / len(c), 0).reshape(o.shape)
            d = d.reshape(o.shape) / b
            o = np.maximum(o, np.where(d < 1.0 + 0.25 * rausch(m.p, 4, 2, 12), 0.04 + 0.96 * t, 0))
    return o


if __name__ == "__main__":
    gr = int(sys.argv[1]) if len(sys.argv) > 1 else 4096
    k = np.load(ZW + "kopf.npz")
    q = k["quads"]
    t = np.concatenate([q[:, [0, 1, 2], 0], q[:, [0, 2, 3], 0]])
    f = Front(k["p"], normals(k["p"], t))
    os.makedirs("games/labor/textures", exist_ok=True)
    haut("gesicht", 0, gr, k, f)
    haut("kopf", 1, gr // 2, k, f)
    faltenkarten(gr // 2, k, f)
