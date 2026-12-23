"""Leib der Himmelsschlange: Querschnitte vom Maul bis zum Schwanz. Netz und Haut rechnen mit denselben Zahlen, damit
Auge, Maul und Bauchschilde im Bild dort sitzen, wo die Form sie hat."""

import os
import sys

import numpy as np
from scipy.interpolate import PchipInterpolator

ART = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, ART)
from rauschen import noise  # noqa: E402

ROOT = os.path.dirname(ART)
LANG = 43.0  # Meter vom Maul bis zur Schwanzspitze
NACKEN = 3.2  # so weit hinter dem Maul beginnt die Kette spine_00 …
GLIED, GLIEDER = 0.84, 48
AUGE_S, AUGE_W = 1.62, np.radians(63)  # Lage des Auges: Meter hinter dem Maul, Winkel vom Scheitel
KIEFER = 2.45  # Maulwinkel

_S = [0, 0.04, 0.15, 0.45, 1.0, 1.7, 2.5, 3.3, 4.6, 7.0, 11.0, 16.0, 22.0, 29.0, 36.0, 40.5, 43.0]
_B = [0, 0.20, 0.38, 0.62, 0.86, 1.10, 1.24, 1.06, 0.96, 1.22, 1.58, 1.66, 1.44, 1.00, 0.54, 0.27, 0.05]
_O = [0, 0.13, 0.25, 0.40, 0.56, 0.80, 0.88, 0.84, 0.82, 1.04, 1.36, 1.44, 1.28, 0.96, 0.60, 0.36, 0.06]
_U = [0, 0.13, 0.24, 0.36, 0.46, 0.55, 0.64, 0.66, 0.70, 0.94, 1.22, 1.28, 1.10, 0.78, 0.46, 0.28, 0.05]
breit, oben, unten = (PchipInterpolator(_S, y) for y in (_B, _O, _U))


def ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def glocke(x, m, w):
    return np.exp(-(((x - m) / w) ** 2))


def rau(p, stufen, seed):
    """Rauschen für Punkte in beliebiger Anordnung"""
    return noise(p.reshape(-1, 3), 1.0, stufen, 0.5, seed).reshape(p.shape[:-1])


def lage(t):
    """0..1 im Bild -> Meter hinter dem Maul. Der Kopf bekommt mehr Bild als der Schwanz"""
    return LANG * (0.22 * t + 0.78 * t**1.7)


def maul(s):
    """Winkel der Maulspalte"""
    return np.radians(104 - 9 * ss(0.3, 1.6, s) + 7 * ss(1.7, KIEFER, s))


def flaeche(s, w):
    """Punkt auf dem Leib. s Meter hinter dem Maul, w Winkel vom Scheitel, −π..π; beide gleich geformt"""
    a = np.abs(w)
    kopf = ss(3.6, 1.6, s)
    e = 0.90 - 0.10 * kopf
    si, co = np.sin(w), np.cos(w)
    x = breit(s) * np.sign(si) * np.abs(si) ** e
    y = np.where(co > 0, oben(s), unten(s)) * np.sign(co) * np.abs(co) ** e
    # Brauenwulst, Backe, Nasenloch, Augenhöhle, Maulspalte, Kiemen
    d = 0.13 * glocke(a, np.radians(44), 0.20) * glocke(s, 1.75, 0.75)
    d = d + 0.10 * glocke(a, np.radians(86), 0.26) * glocke(s, 2.45, 0.45)
    d = d - 0.07 * glocke(a, np.radians(40), 0.13) * glocke(s, 0.36, 0.08)
    d = d - 0.10 * glocke(a, AUGE_W, 0.17) * glocke(s, AUGE_S, 0.20)
    offen = ss(KIEFER + 0.1, KIEFER - 0.4, s) * ss(0.0, 0.12, s)
    d = d - 0.10 * offen * glocke(a, maul(s), 0.045) + 0.035 * offen * glocke(a, maul(s) - 0.12, 0.09)
    for k in range(4):
        d = d - 0.07 * glocke(s, 3.55 + 0.34 * k + 0.25 * (a - 1.5) ** 2, 0.055) * ss(0.95, 1.15, a) * ss(2.15, 1.9, a)
    # Rückgrat, und Muskeln unter der Haut
    d = d + 0.05 * glocke(a, 0, 0.16) * ss(3.0, 5.0, s) * ss(LANG, 36, s)
    p = np.stack([x, y, s], -1)
    n = rau(p * np.array([0.9, 0.9, 0.55]), 3, 7)
    d = d + 0.035 * n * ss(0.6, 4.0, s) * ss(LANG, 30, s)
    r = np.sqrt(x * x + y * y).clip(1e-4)
    p[..., 0] += x / r * d
    p[..., 1] += y / r * d
    return p
