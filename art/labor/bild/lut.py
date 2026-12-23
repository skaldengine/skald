"""Farbtabellen der Laborszene `bild` als .cube. Aufruf im Projektordner: python art/labor/bild/lut.py"""

import os
import numpy as np

ZIEL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "games", "labor", "luts")
N = 17


def st(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mondfilm(c):
    """Bleicher Nachtfilm: Schatten nach Petrol, Haut bleibt warm, Blau verliert Farbe"""
    l = c @ np.array([0.2126, 0.7152, 0.0722])
    grau = l[..., None]
    warm = np.clip(c[..., 0] - c[..., 2], -1, 1)
    satt = 0.80 + 0.34 * st(0.02, 0.35, warm)
    out = grau + (c - grau) * satt[..., None]
    schatten = (st(0.0, 0.10, l) * st(0.55, 0.12, l))[..., None]
    licht = st(0.55, 1.0, l)[..., None]
    out = out + schatten * np.array([-0.020, 0.006, 0.022]) + licht * np.array([0.018, 0.004, -0.026])
    return np.clip(out, 0, 1)


def schreiben(name, f):
    k = np.linspace(0, 1, N)
    b, g, r = np.meshgrid(k, k, k, indexing="ij")  # Rot läuft am schnellsten
    c = f(np.stack([r, g, b], -1)).reshape(-1, 3)
    with open(os.path.join(ZIEL, name + ".cube"), "w", newline="\n") as d:
        d.write(f'TITLE "{name}"\nLUT_3D_SIZE {N}\n')
        d.writelines("%.5f %.5f %.5f\n" % tuple(z) for z in c)


os.makedirs(ZIEL, exist_ok=True)
schreiben("mondfilm", mondfilm)
