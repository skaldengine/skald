"""Gemeinsames für die Tiere: Skelett, Hautgewichte, Schnitte durch einen Leib, Vorschau ohne Karte."""

import os
import sys

HIER = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path.insert(0, os.path.join(ROOT, "art"))
import numpy as np
import sdf as S
from rauschen import noise
from skraw import Part, write

F = np.float32
ZIEL = os.path.join(ROOT, "games", "labor")
V = S.V


def spiegel(p):
    return np.abs(p[:, :1]) * V(1, 0, 0) + p * V(0, 1, 1)


class Skelett:
    """Knochen als Punkte im Modell. `glied`: Strecke mit Halbmesser, an der die Haut hängt, und Strich des Fells"""

    def __init__(s):
        s.name, s.eltern, s.ort, s.glieder = [], [], [], []

    def neu(s, name, eltern, ort):
        s.name.append(name)
        s.eltern.append(s.name.index(eltern) if eltern else -1)
        s.ort.append(np.array(ort, F))
        return name

    def paar(s, name, eltern, ort, **k):
        """Links (−x) und rechts (+x). Eltern mit `*` am Ende gibt es auch zweimal"""
        for seite, v in (("_l", -1), ("_r", 1)):
            s.neu(name + seite, eltern[:-1] + seite if eltern[-1] == "*" else eltern, (ort[0] * v, ort[1], ort[2]))

    def wo(s, name):
        return s.ort[s.name.index(name)]

    def glied(s, knochen, a, b, ra, rb, strich=None, weich=1.0):
        a, b = np.array(a, F), np.array(b, F)
        strich = b - a if strich is None else np.array(strich, F)
        s.glieder.append((s.name.index(knochen), a, b, ra, rb, strich / np.linalg.norm(strich), weich))

    def glied2(s, knochen, a, b, ra, rb, strich=None, weich=1.0):
        for seite, v in (("_l", -1), ("_r", 1)):
            m = lambda q: None if q is None else (q[0] * v, q[1], q[2])
            s.glied(knochen + seite, m(a), m(b), ra, rb, m(strich), weich)

    def knochen(s):
        return [
            dict(
                name=n,
                parent=e,
                pos=[float(x) for x in (o - (s.ort[e] if e >= 0 else 0))],
                rot=[0.0, 0.0, 0.0, 1.0],
            )
            for n, e, o in zip(s.name, s.eltern, s.ort)
        ]

    def haut(s, p, weite=0.022, nur=None, nicht=()):
        """Gewichte nach Nähe zu den Gliedern: (Knochen, Gewichte, Strich)"""
        W = np.zeros((len(p), len(s.name)), F)
        strich = np.zeros((len(p), 3), F)
        d = []
        for k, a, b, ra, rb, st, weich in s.glieder:
            e, h = S.seg(p, a, b)
            e = (e - (ra + (rb - ra) * h)) / weich
            # Glieder der anderen Seite zählen nicht
            if s.name[k].endswith("_l"):
                e = e + np.maximum(p[:, 0] + 0.004, 0) * 6
            elif s.name[k].endswith("_r"):
                e = e + np.maximum(0.004 - p[:, 0], 0) * 6
            if (nur is not None and s.name[k] not in nur) or s.name[k] in nicht:
                e = e + 9
            d.append(e)
        d = np.stack(d, 1)
        w = np.exp(-(d - d.min(1, keepdims=True)) / weite)
        for i, g in enumerate(s.glieder):
            W[:, g[0]] += w[:, i]
            strich += w[:, i : i + 1] * g[5]
        j = np.argsort(-W, 1)[:, :4]
        g = np.take_along_axis(W, j, 1)
        g[g < 0.02 * g[:, :1]] = 0
        g /= g.sum(1, keepdims=True)
        return j.astype(np.uint8), g, strich / S.ln(strich)[:, None].clip(1e-6)


def leib(p, schnitte, ecke=2.2):
    """Rumpf aus Querschnitten [(z, oben, unten, halbe Breite)], dazwischen glatt verbunden"""
    q = np.array(schnitte, F)
    q = q[np.argsort(q[:, 0])]
    from scipy.interpolate import PchipInterpolator

    z = p[:, 2].clip(q[0, 0], q[-1, 0])
    o, u, b = PchipInterpolator(q[:, 0], q[:, 1:])(z).astype(F).T
    m, h = (o + u) / 2, (o - u) / 2
    x, y = np.abs(p[:, 0]) / b, np.abs(p[:, 1] - m) / h
    r = (x**ecke + y**ecke) ** (1 / ecke)
    d = (r - 1) * np.minimum(b, h) * (0.55 + 0.45 * np.minimum(b, h) / np.maximum(b, h))
    d = np.where(r > 1, np.maximum(d, 0), d)
    vor = np.maximum(q[0, 0] - p[:, 2], p[:, 2] - q[-1, 0])
    return np.where(vor > 0, np.sqrt(np.maximum(d, 0) ** 2 + vor**2), d)


def schau(datei, teile, blick="seite", hoch=900, mitte=(0, 0.5, 0), breit=1.8, farbe=None):
    """Vorschau ohne Grafikkarte: dichte Ecken als Punkte mit Tiefenpuffer"""
    from PIL import Image

    R = {
        "seite": S.rot("y", -90),
        "vorne": S.rot("y", 180),
        "schräg": S.rot("x", 12) @ S.rot("y", 215),
        "oben": S.rot("x", 90),
        "hinten": S.rot("y", 20),
    }[blick]
    tief = np.full((hoch, hoch), 1e9, F)
    bild = np.full((hoch, hoch, 3), 0.18, F)
    licht = V(-0.4, 0.75, 0.55) / np.linalg.norm(V(-0.4, 0.75, 0.55))
    for t in teile:
        a, b, c = t.pos[t.tris[:, 0]], t.pos[t.tris[:, 1]], t.pos[t.tris[:, 2]]
        n = max(1, int(np.ceil(np.sqrt(S.ln(np.cross(b - a, c - a)).max() / 2) / (breit / hoch) * 1.3)))
        n = min(n, 6)
        for i in range(n):
            for j in range(n - i):
                u, v = (i + 0.33) / n, (j + 0.33) / n
                w = 1 - u - v
                P = (a * w + b * u + c * v - V(*mitte)) @ R.T
                N = (t.nrm[t.tris[:, 0]] * w + t.nrm[t.tris[:, 1]] * u + t.nrm[t.tris[:, 2]] * v) @ R.T
                C = t.col[t.tris[:, 0], 0] * (w + u + v)
                X = ((P[:, 0] / breit + 0.5) * hoch).astype(int)
                Y = ((0.5 - P[:, 1] / breit) * hoch).astype(int)
                ok = (X >= 0) & (X < hoch) & (Y >= 0) & (Y < hoch)
                X, Y, Z = X[ok], Y[ok], -P[ok, 2]
                o = np.argsort(-Z)
                X, Y, Z = X[o], Y[o], Z[o]
                L = (0.25 + 0.75 * np.clip(N[ok][o] @ licht, 0, 1)) * C[ok][o]
                F_ = np.array(farbe(t) if farbe else (0.8, 0.78, 0.75), F) * L[:, None]
                m = Z < tief[Y, X]
                tief[Y[m], X[m]] = Z[m]
                bild[Y[m], X[m]] = F_[m]
    Image.fromarray((np.clip(bild, 0, 1) ** (1 / 1.6) * 255).astype(np.uint8)).save(datei)
