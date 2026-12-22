"""Ordner, Laden von Modellen, Netze aus Abstandsfunktionen und Verwitterung"""

import json
import os
import struct

import numpy as np

from orte import ROOT
from sdf import F, ev, mesh as netz, noise, st
from skraw import Part, write

SPIEL = ROOT + "/games/hoehle/"
M = SPIEL + "models/"
GROB = float(os.environ.get("GROB", 1))


def lade(name):
    f = open(M + name + ".skraw", "rb")
    f.read(4)
    (k,) = struct.unpack("<I", f.read(4))
    h = json.loads(f.read(k))
    v, t = h["verts"], h["tris"]
    g = lambda d, n, c: np.frombuffer(f.read(n * c * np.dtype(d).itemsize), d).reshape(n, c)
    P, N, U, C, T = g("<f4", v, 3), g("<f4", v, 3), g("<f4", v, 2), g("u1", v, 4) / 255.0, g("<u4", t, 3)
    return P, N, U, C, T, np.frombuffer(f.read(t * 4), "<u4"), h["materials"]


def fest(name, f, lo, hi, h, mat="hoehle_stein", maske=None, R=(0.04, 0.12, 0.4, 1.0), grow=1.9, teile=()):
    """Abstandsfunktion → Modell mit Verdeckung in den Ecken. maske(p, n) = Anteil der zweiten Schicht"""
    P, N, T = netz(f, lo, hi, h * GROB, grow=grow)
    ao = np.ones(len(P), F)
    for r in R:
        ao *= 0.55 + 0.45 * np.clip(ev(f, P + N * r) / r, 0, 1) ** 0.8
    m = np.zeros(len(P)) if maske is None else np.clip(maske(P, N), 0, 1)
    write(
        M + name + ".skraw",
        [Part(mat, P, N, T, None, np.stack([ao.clip(0.2, 1), 0 * ao, 0.5 + 0.5 * noise(P, 1.1, 2), m], -1)), *teile],
    )


def alt(p, k=1.0, s=0):
    """Verwitterung: ausgewaschen, bestoßen, rissig"""
    n = noise(p, 1.3, 4, 0.55, s)
    r = np.abs(noise(p, 0.9, 3, 0.5, s + 3))
    return k * (
        0.045 * n
        + 0.012 * noise(p, 6, 3, 0.5, s)
        + 0.05 * st(0.035, 0, r) * st(-0.1, 0.3, noise(p, 0.4, 2, 0.5, s + 5))
    )


def fleck(f=0.7, a=0.0, b=0.5):
    return lambda P, N: st(a, b, noise(P, f, 3))
