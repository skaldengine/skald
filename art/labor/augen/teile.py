"""Baut die Ausstellungsstücke der Laborszene `augen`: python art/labor/augen/teile.py
Jedes Stück hat einen Fehler, den `skald inspect` finden soll. Alles hier entstanden, keine fremden Vorlagen."""

import os, sys
import numpy as np
from PIL import Image

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path.insert(0, os.path.join(WURZEL, "art"))
import skraw

ZIEL = os.path.join(WURZEL, "games", "labor")
SEITEN = {"+x": (0, 1), "-x": (0, -1), "+y": (1, 1), "-y": (1, -1), "+z": (2, 1), "-z": (2, -1)}


def kasten(mat, a, b, ohne=()):
    """Quader von a bis b mit UV in Metern. `ohne`: weggelassene Seiten"""
    a, b = np.array(a, float), np.array(b, float)
    pos, nrm, uv, tris = [], [], [], []
    for name, (k, s) in SEITEN.items():
        if name in ohne:
            continue
        u, v = [i for i in range(3) if i != k]
        if k == 0:
            u, v = 2, 1
        n = np.zeros(3)
        n[k] = s
        ecken = []
        for p, q in ((0, 0), (1, 0), (1, 1), (0, 1)):
            e = np.zeros(3)
            e[k] = b[k] if s > 0 else a[k]
            e[u] = (a, b)[p][u]
            e[v] = (a, b)[q][v]
            ecken.append(e)
        o = len(pos)
        t = [[0, 1, 2], [0, 2, 3]]
        if np.dot(np.cross(ecken[1] - ecken[0], ecken[2] - ecken[0]), n) < 0:
            t = [[0, 2, 1], [0, 3, 2]]
        pos += ecken
        nrm += [n] * 4
        uv += [(e[u], e[v]) for e in ecken]
        tris += [[o + i for i in d] for d in t]
    return skraw.Part(mat, pos, nrm, tris, uv)


def modell(name, *teile):
    skraw.write(os.path.join(ZIEL, "models", f"augen_{name}.skraw"), list(teile))


def rauschen(n, felder, zufall):
    """Kachelbares weiches Rauschen ohne Richtung, 0 bis 1. `felder`: Flecken je Kachel und ihr Gewicht"""
    k = np.hypot(*np.meshgrid(np.fft.fftfreq(n, 1 / n), np.fft.fftfreq(n, 1 / n)))
    h = np.zeros((n, n))
    for f, w in felder:
        band = np.exp(-((np.log(np.maximum(k, 1e-3) / f) / 0.5) ** 2)) * (k > 0)
        t = np.fft.ifft2(np.fft.fft2(zufall.standard_normal((n, n))) * band).real
        h += w * t / t.std()
    h -= h.min()
    return h / h.max()


def textur(name, farbe, hoehe, rau):
    n = len(hoehe)
    d = [np.roll(hoehe, -1, k) - np.roll(hoehe, 1, k) for k in (1, 0)]
    nor = np.dstack([-d[0] * n * 0.012, -d[1] * n * 0.012, np.ones((n, n))])
    nor /= np.linalg.norm(nor, axis=2)[..., None]
    orm = np.dstack([np.ones((n, n)), rau, np.zeros((n, n))])
    for art, bild in dict(base=farbe, norm=nor * 0.5 + 0.5, orm=orm, height=hoehe).items():
        bild = (np.clip(bild, 0, 1) * 255 + 0.5).astype(np.uint8)
        Image.fromarray(bild).save(os.path.join(ZIEL, "textures", f"augen_{name}_{art}.png"))


def main():
    # Bodenplatte und Wandstück mit ebenen Flächen, Kiste ohne Rückwand, Gitter aus feinen hellen Stäben
    modell("plate", kasten("augen_stone", (-1, 0, -1), (1, 0.12, 1)))
    modell("wall", kasten("augen_plaster", (-2, 0, -0.12), (2, 3, 0.12)))
    modell("chest", kasten("augen_stone", (-0.6, 0, -0.45), (0.6, 0.9, 0.45), ohne=("+z",)))
    staebe = [kasten("augen_wire", (x, 0.1, -0.002), (x + 0.004, 2.2, 0.002)) for x in np.arange(-1, 1, 0.05)]
    modell("wires", kasten("augen_stone", (-1.1, -0.6, -0.12), (1.1, 0.12, 0.12)), *staebe)
    fuss = kasten("augen_stone", (-0.25, -0.6, -0.25), (0.25, 0.42, 0.25))
    modell("lamp", fuss, kasten("augen_burnt", (-0.7, 0.4, -0.7), (0.7, 1.8, 0.7)))
    z = np.random.default_rng(5)
    os.makedirs(os.path.join(ZIEL, "textures"), exist_ok=True)
    # Putz mit einem auffälligen Fleck: Jede Kachel zeigt ihn wieder
    h = rauschen(512, ((5, 0.8), (18, 0.7), (60, 0.5)), z)
    y, x = np.mgrid[0:512, 0:512] / 512 - 0.5
    fleck = np.exp(-((x + 0.1) ** 2 + (y - 0.05) ** 2) * 26) + 0.6 * np.exp(-((x - 0.28) ** 2 + (y + 0.27) ** 2) * 70)
    ton = 0.62 + 0.12 * h - 0.34 * fleck
    textur("plaster", np.dstack([ton, ton * 0.93, ton * 0.82]), h, 0.75 + 0.2 * h)
    h = rauschen(512, ((4, 1.0), (12, 0.7), (40, 0.5), (110, 0.35)), z)
    ton = 0.40 + 0.16 * h
    textur("stone", np.dstack([ton, ton * 0.98, ton * 0.94]), h, 0.7 + 0.25 * h)


main()
