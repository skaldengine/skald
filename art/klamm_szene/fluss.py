"""Wasserflächen und Sprühnebel"""

import numpy as np

from klamm import FAELLE, breite, fluss_x, spiegel
from terrain import ss
from .buch import f


# Zulauf oben, vor der Kante. Der linke endet früh: darunter führt der Gang in den Berg, und wer unter einem Spiegel
# steht, gilt der Engine als getaucht
LAUF = ((-10, -6, -2.4), (-52, -40, -30, -20, -12, -6, -2.4))


def wasser():
    """Fluss, Kessel, Wasserfälle und Sprühnebel als fertiger Text"""
    # ---------------- Wasser
    W = (
        '[[water]]\nname = "fluss"\npath = ['
        + ", ".join(
            f([float(fluss_x(z)), float(spiegel(z)), float(z), float(breite(z) + 6)])
            for z in np.r_[-20.5:-15:1.2, -15:2:3.4, 2:8:1.2, 8:30:3.6, 30:37:1.3, 37:63:4, 63:71:1.4, 71:118:6]
        )
        + "]\nflow = 1.3\nwaves = 0.35\nclear = 6\ncolor = [0.014, 0.050, 0.042]\nfoam = 1.0\n"
    )
    W += (
        '[[water]]\nname = "kessel"\npos = [0, 0, -39]\nsize = [46, 37]\nwaves = 0.4\nclear = 6\n'
        "color = [0.012, 0.055, 0.048]\nflow = 0.2\n"
    )
    W += "[[mist]]\npos = [0, 5, 92]\nsize = [30, 11, 13]\ndensity = 0.05\nrise = 0.2\n"
    for w in FAELLE:
        o, x, z, b = w["oben"], w["x"], w["z"], w["b"]
        q = lambda d: x + 1.6 * np.sin(d * 0.09) * float(ss(0.0, -12.0, d))
        P = [(q(d), o - 0.03 * -d * -1, z + d, b + 1.4) for d in LAUF[b > 4]] + [
            (x, o - 0.05, z - 0.5, b - 0.3),
            (x, o - 0.9, z + 0.55, b - 0.5),
            (x, o * 0.55, z + 1.15, b * 0.95),
            (x, 0.5, z + 1.5, b * 1.05),
            (x, -0.12, z + 3.4, b * 1.4),
        ]
        W += (
            f'[[water]]\nname = "{w["name"]}"\npath = ['
            + ", ".join(f([float(a) for a in p]) for p in P)
            + "]\nflow = 1.4\nwaves = 0.3\nclear = 1.6\ncolor = [0.05, 0.11, 0.10]\nfoam = 1.3\n"
        )
        W += (
            f"[[mist]]\npos = [{x}, 1.6, {z + 3}]\nsize = [{b * 1.1 + 2:.1f}, 4.5, 4.6]\ndensity = 0.09\nrise = 0.5\n"
            if b > 4
            else f"[[mist]]\npos = [{x + 0.8}, 1.2, {z + 4}]\nsize = [5.5, 5.5, 6.5]\ndensity = 0.030\nrise = 0.5\n"
        )
    W += (
        "[[mist]]\npos = [0, 2.0, -34]\nsize = [18, 3.4, 16]\ndensity = 0.009\nrise = 0.15\n[[mist]]\n"
        "pos = [2, 0.6, 12]\nsize = [11, 2.2, 30]\ndensity = 0.008\nrise = 0.08\n"
    )
    return W
