"""Verlauf des Gangs vom Wasserfall bis zum Tor des Tempels: Mittellinie, Boden, Breite, Höhe, Form.
Alles in den Achsen der Höhle (y oben, der Spieler geht nach −z). In der Klamm steht dasselbe um −VERSATZ verschoben."""

import numpy as np
from scipy.interpolate import PchipInterpolator, make_interp_spline
from scipy.spatial import cKDTree

VERSATZ = np.array([7.0, 1.0, 170.75])  # Ort in der Höhle = Ort in der Klamm + VERSATZ (x, z: Raster der Höhenkarten)

# x, z, Boden, halbe Breite, Höhe, Spalt (0 = Gewölbe, 1 = hohe Kluft)
KNOTEN = np.array(
    [
        (-4.6, 130.0, 1.20, 1.8, 3.6, 0.0),
        (-4.6, 125.2, 1.22, 1.7, 3.5, 0.0),  # Mund hinter dem Fall
        (-4.6, 121.0, 1.32, 2.5, 4.6, 0.1),  # Grotte im Wasserlicht
        (-4.5, 117.0, 1.42, 1.9, 5.0, 0.4),
        (-6.0, 112.6, 1.55, 1.2, 5.6, 0.9),  # Kluft
        (-9.6, 109.6, 1.66, 1.05, 6.0, 1.0),
        (-13.6, 108.4, 1.76, 1.1, 5.4, 0.9),
        (-17.0, 105.6, 1.80, 1.5, 4.8, 0.5),
        (-18.6, 101.0, 1.76, 2.9, 5.4, 0.1),  # Sinterkammer, hier wechselt die Szene
        (-17.6, 96.6, 1.66, 2.6, 5.2, 0.2),
        (-14.2, 93.0, 1.50, 1.4, 4.4, 0.6),
        (-10.2, 91.0, 1.34, 1.1, 5.0, 0.9),
        (-7.0, 87.6, 1.10, 1.15, 5.2, 0.9),
        (-7.0, 83.0, 0.86, 1.6, 3.7, 0.3),
        (-8.4, 78.4, 0.45, 2.5, 3.0, 0.0),  # breit und niedrig
        (-5.6, 74.2, -0.10, 2.4, 3.5, 0.1),
        (0.2, 70.8, -0.50, 2.5, 4.8, 0.3),
        (6.0, 65.0, -0.70, 5.6, 8.2, 0.0),  # Schreinkammer am Wasser
        (9.4, 58.4, 0.10, 2.7, 5.2, 0.3),
        (6.4, 51.6, 1.40, 1.5, 5.6, 0.9),
        (-1.6, 45.4, 2.30, 1.5, 5.8, 0.8),
        (-6.8, 39.6, 2.80, 2.6, 5.4, 0.3),  # Fenster zur Halle
        (-4.5, 34.4, 3.00, 3.4, 6.6, 0.1),
        (-0.4, 30.0, 3.00, 4.0, 8.0, 0.0),
        (0.0, 26.6, 3.00, 4.2, 8.8, 0.0),
        (0.0, 19.0, 3.00, 4.2, 9.0, 0.0),
    ],
    float,
)
D = 0.1


def _linie():
    k = np.r_[0, np.cumsum(np.hypot(*np.diff(KNOTEN[:, :2], axis=0).T))]
    b = make_interp_spline(k, KNOTEN[:, :2], 3)
    t = np.linspace(0, k[-1], 6000)
    P = b(t)
    l = np.r_[0, np.cumsum(np.hypot(*np.diff(P, axis=0).T))]
    s = np.arange(0, l[-1], D)
    t = np.interp(s, l, t)
    return np.column_stack([b(t), *(PchipInterpolator(k, KNOTEN[:, i])(t) for i in (2, 3, 4, 5))])


P = _linie()  # x, z, Boden, halbe Breite, Höhe, Spalt je 10 cm
N = np.gradient(P[:, :2], axis=0)
N /= np.linalg.norm(N, axis=1, keepdims=True)  # Laufrichtung (x, z)
_BAUM = cKDTree(P[:, :2])
_i = np.argmin(np.abs(P[:, 1] - 125.0) + (np.arange(len(P)) > 200) * 99)
S = (np.arange(len(P)) - _i) * D  # Meter ab dem Mund
LANG = S[-1]


def bei(s):
    """Werte der Mittellinie nach s Metern: x, z, Boden, halbe Breite, Höhe, Spalt"""
    return np.stack([np.interp(s, S, P[:, a]) for a in range(P.shape[1])], -1)


def richtung(s):
    n = np.stack([np.interp(s, S, N[:, a]) for a in (0, 1)], -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True)


def lage(x, z):
    """Zu jedem Punkt der nächste der Mittellinie: Meter, Abstand nach rechts (in Laufrichtung), Nummer"""
    x, z = np.asarray(x, float), np.asarray(z, float)
    _, i = _BAUM.query(np.stack([x.ravel(), z.ravel()], 1), workers=-1)
    i = i.reshape(x.shape)
    dx, dz = x - P[i, 0], z - P[i, 1]
    t = np.clip(dx * N[i, 0] + dz * N[i, 1], -D, D)
    return S[i] + t, dz * N[i, 0] - dx * N[i, 1], i


def punkt(s, u=0.0, v=0.0):
    """Ort s Meter weit, u nach rechts, v über dem Boden der Mittellinie"""
    a, n = bei(s), richtung(s)
    return np.stack([a[..., 0] - n[..., 1] * u, a[..., 2] + v, a[..., 1] + n[..., 0] * u], -1)


def meter(z, von=0.0):
    """Erste Stelle ab `von` Metern, an der die Linie z erreicht"""
    m = (P[:, 1] <= z) & (S >= von)
    return float(S[np.argmax(m)])


# Gemeinsames Stück der beiden Szenen und die Stelle, an der gewechselt wird. sicht.py prüft, dass man von dort nicht
# über die Enden hinaussieht.
NAHT = meter(100.0)
GETEILT = (meter(118.3), meter(83.0, NAHT))
