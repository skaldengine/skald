"""Die Hütte der Laborszene `himmel`, zum Hineingehen: hohle Blockwände, Dielen, Dachstuhl, Herd, große Fenster.
Außen gebaut wie die Häuser des Dorfs (art/dorf). -> games/labor/models/himmel_huette*.skraw, zusammen in
prefabs/himmel_huette.toml. Vier Modelle, damit jedes sein eigenes Netz für die Strahlen bekommt.
Aufruf im Projektordner: python art/labor/himmel/huette.py [grob] [Modell …]   (grob: doppelte Zellen)"""

import os
import sys
import time

HIER = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HIER, "..", "..")]
import figure  # noqa: F401  zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist
import maserung
import numpy as np
import skraw
from arena import hsh, quader, rau, schnee
from dorf import Haus, X, ab, bx, fuge, maser, tl, varia
from sdf import F, box, noise, rot, seg, smax, torus

ZIEL = os.path.join(HIER, "..", "..", "..", "games", "labor", "models")
BODEN = 0.42  # Oberkante der Dielen
FENSTER = [
    ("v", 1.35, 1.55, 1.3, 0.95),
    ("h", -0.9, 1.55, 1.4, 0.95),
    ("l", 0.2, 1.55, 1.3, 0.95),
    ("l", 0.0, 3.75, 0.7, 0.7),
]


class Huette(Haus):
    def __init__(s):
        super().__init__(23, 6.6, 5.4, 2.55, 1.05, -1.3, FENSTER, (2.62, 0.0), 0.55)

    def balken(s, p):
        """Runde Stämme, innen wie außen, dazwischen Moos und Lehm statt eines vollen Kerns"""
        x, y, z = X(p)
        h, d = 0.265, np.full(len(p), 9.0, F)
        for ax, halb, quer, ab_, wand in ((x, s.L / 2, z, 0.0, s.W / 2), (z, s.W / 2, x, 0.5, s.L / 2)):
            j = np.clip(np.round((y - 0.50) / h - ab_), 0, np.floor((s.H - 0.42) / h - ab_))
            k = hsh(j, ab_ * 7 + s.s, np.sign(quer))
            welle = 0.018 * np.sin(ax * 1.7 + k * 20)
            e = np.hypot(y - 0.50 - (j + ab_) * h - welle, ab(quer) - wand - welle * 0.6) - 0.15 * (0.95 + 0.1 * k)
            e = np.maximum(e, ab(ax) - halb - 0.34 - 0.10 * (hsh(j, s.s + 3, np.sign(ax)) - 0.5))
            d = np.minimum(d, e + maser(p, 0 if ab_ == 0 else 2, s.s, 0.006))
            kern = np.maximum(ab(ab(quer) - wand) - 0.075, np.maximum(ab(ax) - halb, np.maximum(0.3 - y, y - s.H)))
            d = np.minimum(d, kern + 0.008 * noise(p, 14, 2, seed=5))
        return smax(np.maximum(d, -s.loch(p)), s.dach(p)[0] + 0.03, 0.02)

    def fenster(s, p):
        """Rahmen durch die ganze Wand, ein Kreuz, Sims; die Läden stehen offen"""
        d = np.full(len(p), 9.0, F)
        for sd, u, y, w, h in s.fen:
            a, v, b = s.lokal(p, sd, u, y)
            q = np.stack([a, v, b], 1)
            innen = np.maximum(ab(a) - w / 2 + 0.035, ab(v) - h / 2 + 0.035)
            e = np.maximum(np.maximum(np.maximum(ab(a) - w / 2, ab(v) - h / 2) - 0.05, ab(b) - 0.19), -innen)
            for sims in (0.2, -0.2):
                e = np.minimum(e, box(q, (0, -h / 2 - 0.03, sims), (w / 2 + 0.14, 0.03, 0.10), 0.01))
            kreuz = np.maximum(np.minimum(ab(a) - 0.022, ab(v) - 0.02), np.maximum(ab(b - 0.05) - 0.022, innen))
            e = np.minimum(e, kreuz)
            if y < 3:
                for sg in (-1, 1):
                    c = sg * (w / 2 + 0.10 + w / 4)
                    l = box(q, (c, 0, 0.21), (w / 4, h / 2 + 0.03, 0.018), 0.004) + 0.010 * fuge(a - c, 0.16, 0.004)
                    for r in (-0.3, 0.3):
                        l = np.minimum(l, box(q, (c, r * h, 0.24), (w / 4 - 0.02, 0.035, 0.014), 0.004))
                    e = np.minimum(e, l)
            d = np.minimum(d, e)
        return d

    def haustuer(s, p):
        """Rahmen durch die ganze Wand, das Blatt steht nach innen offen an der Wand"""
        x, y, z = X(p)
        a, b, v = x - s.tuer, z - s.W / 2, y - 1.23
        e = np.maximum(
            np.maximum(np.maximum(ab(a) - 0.60, ab(v - 0.05) - 1.05), ab(b) - 0.20),
            -np.maximum(ab(a) - 0.49, v - 0.95),
        )
        schwelle = bx(p, (s.tuer - 0.58, 0.3, s.W / 2 - 0.2), (s.tuer + 0.58, BODEN + 0.02, s.W / 2 + 0.2), 0.01)
        e = np.minimum(e, schwelle)
        # Angeschlagen links, um 172 Grad nach innen geschwenkt, liegt fast an der Wand
        r = np.radians(172)
        px, pz = a + 0.47, b + 0.24
        u, t = px * np.cos(r) - pz * np.sin(r), px * np.sin(r) + pz * np.cos(r)
        q = np.stack([u - 0.48, y - BODEN - 0.93, t], 1)
        blatt = box(q, (0, 0, 0), (0.475, 0.89, 0.028), 0.006) + 0.012 * fuge(u, 0.19)
        for r in (-0.6, 0.6):
            blatt = np.minimum(blatt, box(q, (0, r, 0.04), (0.44, 0.06, 0.016), 0.004))
        blatt = np.minimum(blatt, seg(q, (-0.4, -0.54, 0.04), (0.4, 0.54, 0.04))[0] - 0.035)
        blatt = np.minimum(blatt, torus(q, (0.38, 0.0, -0.05), 0.05, 0.010, rot("x", 90)))
        return np.minimum(e, blatt)

    def sockel(s, p):
        """Bruchstein unter dem Haus und der Herd: breit bis Brusthöhe, darüber der Schlot durchs Dach"""
        x, y, z = X(p)
        d = np.maximum(np.maximum(ab(x) - s.L / 2 - 0.16, ab(z) - s.W / 2 - 0.16), np.maximum(y - 0.35, -1.1 - y))
        d, _ = quader(d, np.where(ab(z) > s.W / 2 + 0.12, x, z + 7.7), y + 3, s.s, 0.46, 0.27, 0.035)
        kx, kz = s.kamin
        kh = s.first + 0.95
        eng = np.clip((y - 1.75) / 0.6, 0, 1)
        k = np.maximum(np.maximum(ab(x - kx - 0.04) - 0.62 + 0.24 * eng, ab(z - kz) - 0.95 + 0.57 * eng), y - kh)
        k = np.maximum(k * 0.85, 0.3 - y)
        k, _ = quader(k, np.where(ab(x - kx) < 0.5, x - kx, z + 4), y, s.s + 4, 0.34, 0.20, 0.030)
        k = np.minimum(k, bx(p, (kx - 0.48, kh - 0.02, kz - 0.44), (kx + 0.48, kh + 0.12, kz + 0.44), 0.02))
        k = np.minimum(k, bx(p, (kx - 0.95, 0.3, kz - 0.8), (kx, 0.52, kz + 0.8), 0.02))
        # Feuerloch mit rundem Sturz, darüber der Zug
        bogen = np.maximum(np.hypot(z - kz, np.maximum(y - 0.98, 0)) - 0.46, 0.54 - y)
        k = np.maximum(k, -np.maximum(bogen, np.maximum(kx - 0.9 - x, x - kx - 0.32)))
        k = np.maximum(k, -bx(p, (kx - 0.17, 0.9, kz - 0.17), (kx + 0.17, kh + 1, kz + 0.17)))
        return rau(np.minimum(d, k), p, s.s, 0.014)

    def dielen(s, p):
        x, y, z = X(p)
        lx, lz = s.L / 2 - 0.08, s.W / 2 - 0.08
        dicke = 0.006 * hsh(np.floor(z / 0.21), 3)
        return bx(p, (-lx, 0.33, -lz), (lx, BODEN, lz)) + dicke + 0.012 * fuge(z, 0.21, 0.007) + maser(p, 0, 7, 0.002)

    def dachstuhl(s, p):
        """Deckenbalken, Sparren und die Schalung unter den Schindeln"""
        x, y, z = X(p)
        lx, d = s.L / 2 - 0.08, np.full(len(p), 9.0, F)
        kx, kz = s.kamin
        for bx_ in (-2.0, -0.4, 1.2):
            e = np.maximum(box(p, (bx_, s.H + 0.02, 0), (0.09, 0.11, s.W / 2 + 0.05), 0.02), s.dach(p)[0] + 0.1)
            d = np.minimum(d, e + maser(p, 2, 9, 0.004))
        a, t = s.dach(p)
        g = x - 0.55 * np.round(x / 0.55)
        sparren = np.maximum(np.maximum(ab(g) - 0.045, ab(a + 0.16) - 0.07), np.maximum(ab(x) - lx, t - s.W / 2 / s.c))
        d = np.minimum(d, sparren + maser(p, 2, 11, 0.003))
        bretter = np.maximum(ab(a + 0.075) - 0.013, np.maximum(ab(x) - lx, t - s.W / 2 / s.c))
        d = np.minimum(d, bretter + 0.008 * fuge(t, 0.19, 0.004))
        schlot = np.maximum(ab(x - kx) - 0.44, ab(z - kz) - 0.42)
        return np.maximum(d, -np.maximum(schlot, 1.0 - y))

    def moebel(s, p):
        """Tisch am Rückfenster, zwei Bänke, Bett in der Ecke, Bord mit Krügen, Holzstoß am Herd"""
        x, y, z = X(p)
        d = np.full(len(p), 9.0, F)

        def dazu(e):
            return np.minimum(d, e)

        tx, tz, o = -0.9, -1.45, BODEN
        d = dazu(bx(p, (tx - 0.95, o + 0.70, tz - 0.4), (tx + 0.95, o + 0.75, tz + 0.4), 0.01) + 0.01 * fuge(z, 0.2))
        for q in (tz - 0.8, tz + 0.75):
            d = dazu(bx(p, (tx - 0.85, o + 0.40, q - 0.15), (tx + 0.85, o + 0.45, q + 0.15), 0.01))
        for sx in (-0.7, 0.7):
            d = dazu(bx(p, (tx + sx - 0.05, o, tz - 0.32), (tx + sx + 0.05, o + 0.71, tz + 0.32), 0.012))
            for q in (tz - 0.8, tz + 0.75):
                d = dazu(bx(p, (tx + sx - 0.04, o, q - 0.12), (tx + sx + 0.04, o + 0.41, q + 0.12), 0.01))
        # Bett längs der rechten Ecke hinten
        bl, br, bv, bh = 0.55, 1.75, -2.5, -0.55
        for c in (bv + 0.04, bh - 0.04):
            d = dazu(bx(p, (bl, o, c - 0.04), (br, o + 0.72, c + 0.04), 0.015) + 0.01 * fuge(x, 0.2))
        for c in (bl + 0.03, br - 0.03):
            d = dazu(bx(p, (c - 0.03, o + 0.18, bv), (c + 0.03, o + 0.44, bh), 0.01))
        # Bord über dem Bett
        d = dazu(bx(p, (0.2, 2.02, -2.55), (1.8, 2.06, -2.28), 0.008))
        for c in (0.4, 1.6):
            d = dazu(bx(p, (c - 0.02, 1.84, -2.55), (c + 0.02, 2.03, -2.34), 0.006))
        # Holzstoß neben dem Herd: Scheite, Stirn zur Stube
        i, j = np.round((z - 1.75) / 0.135), np.clip(np.round((y - o - 0.07) / 0.12), 0, 5)
        i = np.clip(i, -3, 4)
        k = hsh(i, j, 4)
        r = np.hypot(z - 1.75 - i * 0.135 - 0.05 * (j % 2), y - o - 0.07 - j * 0.12) - 0.058 - 0.008 * k
        d = dazu(np.maximum(r, ab(x - 2.75) - 0.22 - 0.05 * k))
        return d + maser(p, 0, 21, 0.003)

    def decke(s, p):
        """Strohsack, Decke und Kissen"""
        q = noise(p, 3.0, 3, seed=8)
        sack = box(p, (1.15, BODEN + 0.42, -1.52), (0.54, 0.13, 0.90), 0.09) + 0.02 * q
        kissen = box(p, (1.15, BODEN + 0.61, -2.18), (0.38, 0.09, 0.19), 0.08) + 0.012 * q
        ueber = box(p, (1.15, BODEN + 0.46, -1.2), (0.62, 0.13, 0.55), 0.10) + 0.035 * q
        return np.minimum(np.minimum(sack, kissen), ueber)

    def krug(s, p):
        """Krüge auf dem Bord, eine Schale und ein Becher auf dem Tisch"""
        x, y, z = X(p)
        d = np.full(len(p), 9.0, F)
        for cx, cy, cz, r, h in (
            (0.55, 2.06, -2.41, 0.075, 0.20),
            (0.85, 2.06, -2.43, 0.06, 0.15),
            (1.35, 2.06, -2.41, 0.085, 0.24),
            (-0.5, BODEN + 0.75, -1.5, 0.045, 0.10),
            (-1.15, BODEN + 0.75, -1.35, 0.13, 0.07),
        ):
            v = np.clip((y - cy) / h, 0, 1)
            bauch = r * (0.72 + 0.55 * np.sin(np.pi * (0.12 + 0.62 * v))) * 0.85
            e = np.maximum(np.hypot(x - cx, z - cz) - bauch, np.maximum(cy - y, y - cy - h))
            e = np.maximum(e, -np.maximum(np.hypot(x - cx, z - cz) - bauch + 0.012, cy + 0.02 - y))
            d = np.minimum(d, e)
        return d * 0.8

    def teile(s):
        w, t = s.L / 2 + s.vor + 0.3, s.W / 2 + s.vor + 0.35
        lx, lz, o = s.L / 2, s.W / 2, s.first

        def soden(P, N, C):
            C[:, 0], C[:, 1] = C[:, 0] ** 0.5, 0

        w2, t2 = w + 0.2, t + 0.4
        return {
            "huette": [
                (s.balken, (-lx - 0.6, 0.2, -lz - 0.6), (lx + 0.6, s.H + 0.2, lz + 0.6), 0.0150, "blockholz", varia()),
                (s.giebel, (-w, s.H - 0.6, -t - 0.3), (w, o + 1.2, t + 0.3), 0.0125, "balken", varia()),
                (s.rahmen, (-lx - 0.4, -0.15, -lz - 0.9), (lx + 0.4, s.H + 2.5, lz + 0.9), 0.0105, "balken", varia()),
                (s.sockel, (-lx - 0.4, -1.15, -lz - 0.4), (lx + 0.4, o + 1.3, lz + 0.4), 0.0150, "ruin", schnee()),
            ],
            "huette_dach": [
                (s.schindeln, (-w, s.H - 1.3, -t - 0.2), (w, o + 0.3, t + 0.2), 0.0140, "schindel", varia(0.5, 0.5, 2)),
                (s.dachstuhl, (-lx, 1.8, -lz - 0.2), (lx, o, lz + 0.2), 0.0120, "balken", varia()),
            ],
            "huette_soden": [(s.schneedach, (-w2, s.H - 1.4, -t2), (w2, o + 0.6, t2), 0.0260, "schneedecke", soden)],
            "huette_stube": [
                (s.dielen, (-lx, 0.3, -lz - 0.1), (lx, 0.5, lz + 0.1), 0.0100, "diele", varia()),
                (s.moebel, (-2.0, 0.4, -2.6), (3.2, 2.2, 2.5), 0.0090, "balken", varia()),
                (s.decke, (0.4, 0.6, -2.5), (1.9, 1.3, -0.4), 0.0110, "wolle", None),
                (s.krug, (-1.4, 1.1, -2.6), (1.6, 2.4, -1.1), 0.0045, "ton", None),
            ],
        }


def bauen(auftrag):
    """Ein Modell schreiben. Holz bekommt seine Maserung längs, die Dielen laufen alle entlang des Firsts"""
    name, grob = auftrag
    zeit, teile = time.time(), []
    for f, lo, hi, h, stoff, farbe in Huette().teile()[name]:
        q = tl(f, lo, hi, h * grob, "himmel_" + stoff, farbe)
        if stoff == "diele":
            q.uv = np.tile(maserung.oct(np.array([[1.0, 0.0, 0.0]])) + 3, (len(q.pos), 1)).astype(np.float32)
        elif stoff in maserung.HOLZ:
            q.uv = maserung.achsen(q.pos, q.nrm, stoff)
        teile.append(q)
    ziel = os.path.join(ZIEL, f"himmel_{name}.skraw")
    skraw.write(ziel + ".tmp", teile)
    os.replace(ziel + ".tmp", ziel)
    return f"{name} {time.time() - zeit:.0f} s"


if __name__ == "__main__":
    from multiprocessing import Pool

    grob = 2.0 if "grob" in sys.argv else 1.0
    namen = [n for n in Huette().teile() if n in sys.argv] or list(Huette().teile())
    with Pool(min(4, len(namen))) as p:
        for text in p.imap_unordered(bauen, [(n, grob) for n in namen]):
            print(text, flush=True)
