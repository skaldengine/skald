"""Bogen: jede Bewegung in gleichmäßigen Bildern von schräg vorn und von der Seite, schattiert nach Tiefe"""

import math
import os

import numpy as np
from PIL import Image, ImageDraw

from orte import ROOT
from .backen import backen
from .drehung import nz
from .figur import koerper
from .gestell import FIG
from .posen import lies

PX = 170  # Breite eines Bildes
HOCH = int(PX * 1.45)
SC = PX / 2.5  # Pixel je Meter
BODEN = HOCH - 26


def weg(P):
    """zurückgelegter Weg als Ort in der Welt"""
    return np.array([P["move"][0], 0, -P["move"][1]])


class Sicht:
    """Blick auf die Figur, um grad gedreht; Bild i steht an der i-ten Stelle der Reihe"""

    def __init__(s, grad):
        s.c, s.q = math.cos(math.radians(grad)), math.sin(math.radians(grad))

    def punkt(s, p, i):
        return i * PX + PX / 2 + (p[0] * s.c + p[2] * s.q) * SC, BODEN - p[1] * SC

    def tiefe(s, p):
        return p[2] * s.c - p[0] * s.q


def scharf(ev, t):
    """Trifft die Klinge zu dieser Zeit?"""
    return any(e[1] == "an" and e[0] <= t for e in ev) and not any(e[1] == "aus" and e[0] < t for e in ev)


def waffe(P, h, o, an):
    """Schaft und Klinge als Kapseln"""
    w0, w1 = o["waffe"]
    bl = nz(P["blade"])
    farbe = (255, 120, 90) if an else (225, 230, 235)
    schaft = (h + bl * w0, h + bl * w1 * 0.5, 0.014, 0.014, (170, 150, 90))
    klinge = (h + bl * w1 * 0.5, h + bl * w1, 0.03, 0.008, farbe)
    return (h + bl * 0.5, schaft), (h + bl * 0.7, klinge)


def kapsel(D, S, i, d, k):
    """eine Kapsel mit dunklem Rand, hinten dunkler"""
    a, b, r0, r1, col = k
    f = 0.72 + 0.28 * np.clip(d / 0.5 + 0.5, 0, 1)
    col = tuple(int(x * f) for x in col)
    rand = tuple(int(x * 0.6) for x in col)
    pa, pb = np.array(S.punkt(a, i)), np.array(S.punkt(b, i))
    ra, rb = r0 * SC, r1 * SC
    e = pb - pa
    nn = np.array([-e[1], e[0]]) / max(np.linalg.norm(e), 1e-6)
    po = [tuple(pa + nn * ra), tuple(pb + nn * rb), tuple(pb - nn * rb), tuple(pa - nn * ra)]
    D.polygon(po, fill=col)
    for x, r in ((pa, ra), (pb, rb)):
        D.ellipse([x[0] - r, x[1] - r, x[0] + r, x[1] + r], fill=col)
    D.line([po[0], po[1]], fill=rand)
    D.line([po[2], po[3]], fill=rand)


def reihe(name, o, ev, t, A, n, grad):
    """n Bilder einer Bewegung nebeneinander, dazu die Bahn der Klingenspitze"""
    S = Sicht(grad)
    figuren = [koerper(o["rig"], P) for P in A]
    bahn = [(hand + weg(P)) + nz(P["blade"]) * o["waffe"][1] for (_, hand), P in zip(figuren, A)]
    B = Image.new("RGB", (PX * n, HOCH), (38, 40, 44))
    D = ImageDraw.Draw(B)
    idx = np.unique(np.linspace(0, len(t) - 1, n).round().astype(int)) if len(t) > 1 else [0]
    for i, k in enumerate(idx):
        (C, hand), P = figuren[k], A[k]
        D.line([(i * PX, BODEN), (i * PX + PX, BODEN)], fill=(70, 72, 78))
        L = [(S.tiefe((c[0] + c[1]) / 2), c) for c in C]
        L += [(S.tiefe(m), c) for m, c in waffe(P, hand, o, scharf(ev, t[k]))]
        spur = [S.punkt(bahn[j] - weg(P), i) for j in range(max(0, k - 14), k + 1)]
        if len(spur) > 1:
            D.line(spur, fill=(90, 150, 120), width=2)
        for d, c in sorted(L, key=lambda x: x[0]):
            kapsel(D, S, i, d, c)
        D.text((i * PX + 4, 3), "%.2f" % t[k], fill=(230, 230, 230))
        for e in ev:
            if abs(e[0] - t[k]) < t[-1] / n / 2:
                D.text((i * PX + 40, 3), e[1], fill=(255, 190, 90))
        D.text((i * PX + 4, HOCH - 14), "m %.2f" % P["move"][1], fill=(120, 120, 120))
    D.text((PX * n - 150, HOCH - 14), f"{name} {grad} Grad", fill=(255, 255, 255))
    return B


def bogen(fig, namen, n=12, sicht=(35, 90)):
    posen, clips = lies(fig)
    Z = []
    for name in namen:
        t, A = backen(fig, name, clips[name], posen, clips, [])
        Z += [reihe(name, FIG[fig], clips[name].get("event", []), t, A, n, s) for s in sicht]
    out = Image.new("RGB", (Z[0].width, sum(z.height + 3 for z in Z)))
    y = 0
    for z in Z:
        out.paste(z, (0, y))
        y += z.height + 3
    p = os.path.join(ROOT, "cache", "bogen")
    os.makedirs(p, exist_ok=True)
    p = os.path.join(p, f"{fig}_{namen[0]}.png")
    out.save(p)
    print(p)
