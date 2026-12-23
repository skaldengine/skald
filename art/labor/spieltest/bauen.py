"""Laborszene „spieltest“: Rest einer hohen Steinbrücke mit drei eingebauten Fehlern für `skald playtest`.
python art/labor/spieltest/bauen.py      schreibt games/labor/models/spieltest_*.skraw
Fehler: Loch im Weg (z 8), Wanne ohne Ausstieg (z -3), Sims mit abgebrochener Treppe (z 20)."""

import os, sys
import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path[:0] = [os.path.join(WURZEL, "art", "labor", "einstellungen"), os.path.join(WURZEL, "art")]
import skraw
from formen import quader, zusammen

ZIEL = os.path.join(WURZEL, "games", "labor", "models")
rng = np.random.default_rng(11)
OBEN, BREIT, FUSS = 9.0, 2.5, -1.5  # Höhe des Wegs, halbe Breite, Unterkante der Pfeiler
LOCH = (-0.75, 0.95, 7.2, 8.8)  # x0, x1, z0, z1
WANNE = (-2.0, 2.0, -5.0, -1.0)
TIEF = 1.9


class Haufen:
    """Sammelt Steine, jeder mit eigener Farbe, Moos nach Lage"""

    def __init__(s):
        s.g, s.c = [], []

    def stein(s, a, b, moos=0.2, wackeln=0.012, fase=0.02):
        a, b = np.minimum(a, b), np.maximum(a, b)
        if (b - a).min() < 0.06:
            return
        g = quader((a + b) / 2, (b - a) / 2 - 0.006, min(fase, (b - a).min() * 0.2), rng, wackeln)
        c = np.tile([1.0, 0.0, rng.uniform(0.1, 0.9), 0.0], (len(g[0]), 1))
        c[:, 3] = np.clip(moos + rng.normal(0, 0.12), 0, 1)
        s.g.append(g), s.c.append(c)

    def schreibe(s, name, grenzen=()):
        """grenzen = z, an denen geteilt wird: ab 9 m Halbmesser vergröbert die Engine Strahlennetz und Kollision"""
        ort = np.searchsorted(grenzen, [g[0][:, 2].mean() for g in s.g])
        for k in range(len(grenzen) + 1):
            i = np.flatnonzero(ort == k)
            p, n, t = zusammen([s.g[j] for j in i])
            teil = skraw.Part("spieltest_stein", p, n, t, col=np.concatenate([s.c[j] for j in i]))
            skraw.write(os.path.join(ZIEL, f"spieltest_{name}{k if grenzen else ''}.skraw"), [teil])


def teile(a, b, von, bis):
    """Strecke a..b in zufällige Stücke"""
    x = [a]
    while x[-1] < b - bis * 1.2:
        x.append(x[-1] + rng.uniform(von, bis))
    return list(zip(x, x[1:] + [b]))


def frei(x0, x1, z0, z1, loch):
    return x1 <= loch[0] or x0 >= loch[1] or z1 <= loch[2] or z0 >= loch[3]


def belag(h, x0, x1, z0, z1, loch=None, y=OBEN, dick=0.34):
    """Platten quer zum Weg. An einem Loch bricht der Belag genau ab"""
    zs = teile(z0, z1, 0.7, 1.05)
    if loch:
        zs = sorted({z for p in zs for z in p if min(abs(z - loch[2]), abs(z - loch[3])) > 0.3} | {loch[2], loch[3]})
        zs = list(zip(zs, zs[1:]))
    for a, b in zs:
        xs = [x for p in teile(x0, x1, 0.8, 1.5) for x in p]
        if loch and not frei(x0, x1, a, b, loch):
            xs = [x for x in xs if min(abs(x - loch[0]), abs(x - loch[1])) > 0.25] + [loch[0], loch[1]]
        xs = sorted(set(xs))
        for c, d in zip(xs, xs[1:]):
            if loch and not frei(c + 0.01, d - 0.01, a + 0.01, b - 0.01, loch):
                continue
            o = y + rng.normal(0, 0.007)
            h.stein((c, o - dick, a), (d, o, b), moos=0.25, wackeln=0.006, fase=0.014)


def mauer(h, a, b, x, dick, y0, y1, rauh=0.0, quer=False, bogen=None, kurs=0.46):
    """Lagen von a bis b (Richtung z, quer = Richtung x). bogen = (Mitte, Kämpferhöhe, Halbmesser) bleibt offen"""
    ys = teile(y0, y1, kurs * 0.85, kurs * 1.15)
    for i, (u, o) in enumerate(ys):
        for c, d in teile(a - (i % 2) * 0.3, b, 0.7, 1.35):
            c = max(c, a)
            if rauh and i == len(ys) - 1 and rng.random() < rauh:
                continue
            if bogen:
                m, k, r = bogen
                hoch = max(u - k, 0.0)
                w = np.sqrt(max(r * r - hoch * hoch, 0.0))
                if c < m - w < d:
                    d = m - w
                elif c < m + w < d:
                    c = m + w
                elif c >= m - w and d <= m + w:
                    continue
            v = rng.normal(0, 0.012)
            e, f = (x - dick + v, x + dick + v), (c, d)
            p, q = ((f[0], u, e[0]), (f[1], o, e[1])) if quer else ((e[0], u, f[0]), (e[1], o, f[1]))
            h.stein(p, q, moos=0.18 + 0.3 * (o < 2.0))


def bogenstueck(h, z0, z1, loch=None):
    """Ein Joch: zwei Stirnmauern mit Bogen, dazwischen die Wölbung"""
    m, r = (z0 + z1) / 2, (z1 - z0) / 2 - 0.9
    k = OBEN - 0.55 - r - 0.35
    for x in (-BREIT + 0.1, BREIT - 0.1):
        mauer(h, z0, z1, x, 0.32, k, OBEN - 0.36, bogen=(m, k, r + 0.35))
    n = 17
    for i in range(n):
        w0, w1 = np.pi * i / n, np.pi * (i + 1) / n
        w = (w0 + w1) / 2
        for c, d in teile(-BREIT - 0.3, BREIT + 0.3, 1.0, 1.9):
            z, y = m + np.cos(w) * (r + 0.18), k + np.sin(w) * (r + 0.18)
            if loch and not frei(c, d, z - 0.2, z + 0.2, loch) and np.sin(w) > 0.7:
                if d - loch[1] > 0.3:
                    c = loch[1]
                elif loch[0] - c > 0.3:
                    d = loch[0]
                else:
                    continue
            b = r * np.pi / n / 2 * 1.04
            g = quader((0, 0, 0), ((d - c) / 2 - 0.006, 0.19, b), 0.02, rng, 0.01)
            s, co = np.sin(w - np.pi / 2), np.cos(w - np.pi / 2)
            um = lambda v: np.stack([v[:, 0], v[:, 1] * co + v[:, 2] * s, -v[:, 1] * s + v[:, 2] * co], 1)
            farbe = np.tile([1.0, 0.0, rng.uniform(0.1, 0.9), np.clip(rng.normal(0.2, 0.1), 0, 1)], (len(g[0]), 1))
            h.g.append((um(g[0]) + [(c + d) / 2, y, z], um(g[1]), g[2])), h.c.append(farbe)
    return k


def pfeiler(h, z, halb, breit=BREIT, oben=OBEN - 0.36):
    for x in (-breit, breit):
        mauer(h, z - halb, z + halb, x, 0.35, FUSS, oben)
    for s in (-halb, halb):
        mauer(h, -breit, breit, z + s, 0.3, FUSS, oben, quer=True)


def bruestung(h, a, b, x, quer=False):
    """Zwei bis drei Lagen, oben ausgebrochen. Nie niedriger als 0,6 m: darüber steigt niemand"""
    mauer(h, a, b, x, 0.2, OBEN - 0.05, OBEN + 0.62, quer=quer, kurs=0.34)
    mauer(h, a, b, x, 0.2, OBEN + 0.62, OBEN + 0.95, quer=quer, rauh=0.4, kurs=0.34)


def bastion(h, z, halb, offen):
    """Breiter Pfeiler mit Brüstung, offen = Seiten (+1/-1), an denen der Weg weitergeht"""
    pfeiler(h, z, halb, halb)
    for x in (-halb + 0.2, halb - 0.2):
        bruestung(h, z - halb, z + halb, x)
    for s in (-1, 1):
        zz = z + s * (halb - 0.2)
        if s in offen:
            bruestung(h, -halb, -BREIT + 0.1, zz, True)
            bruestung(h, BREIT - 0.1, halb, zz, True)
        else:
            bruestung(h, -halb, halb, zz, True)


def bruecke():
    boden, wand = Haufen(), Haufen()
    # Platz am Anfang, z 15..25
    belag(boden, -5, 5, 15, 25)
    bastion(wand, 20, 5, (-1,))
    # Zwei Joche, im zweiten das Loch
    belag(boden, -BREIT, BREIT, 2, 15, LOCH)
    k = bogenstueck(wand, 11.5, 15.0 + 1.9)
    bogenstueck(wand, 4.6, 11.4, LOCH)
    pfeiler(wand, 11.5, 0.7, oben=k + 0.2)
    pfeiler(wand, 3.3, 1.2)
    for x in (-BREIT + 0.1, BREIT - 0.1):
        bruestung(wand, 2, 15, x)
    # Platz mit der Wanne, z -8..2
    belag(boden, -5, 5, -8, 2, WANNE)
    bastion(wand, -3, 5, (-1, 1))
    x0, x1, z0, z1 = WANNE
    belag(boden, x0 - 0.3, x1 + 0.3, z0 - 0.3, z1 + 0.3, y=OBEN - TIEF)
    for x in (x0 - 0.18, x1 + 0.18):
        mauer(wand, z0, z1, x, 0.18, OBEN - TIEF - 0.2, OBEN - 0.03)
    for z in (z0 - 0.18, z1 + 0.18):
        mauer(wand, x0 - 0.3, x1 + 0.3, z, 0.18, OBEN - TIEF - 0.2, OBEN - 0.03, quer=True)
    # Letztes Joch und das abgebrochene Ende
    belag(boden, -BREIT, BREIT, -20, -8)
    bogenstueck(wand, -14.8, -8.0)
    pfeiler(wand, -17.4, 2.6)
    for x in (-BREIT + 0.1, BREIT - 0.1):
        bruestung(wand, -20, -8, x)
    bruestung(wand, -BREIT, BREIT, -19.8, True)
    for i in range(26):
        z = -20 - rng.uniform(0, 1.6)
        x, y = rng.uniform(-2.4, 2.4), OBEN - 0.5 - (-20 - z) * 2.2 - rng.uniform(0, 1.2)
        wand.stein((x, y, z), (x + 0.8, y + 0.45, z + 1.3), wackeln=0.05)
    teile_z = (-14, -8, 2, 8, 15)
    boden.schreibe("weg", teile_z), wand.schreibe("mauer", teile_z)


def sims():
    """Sockel mit dem Schrein. Die Treppe hat ihre untersten Stufen verloren: der erste Tritt liegt 0,7 m hoch"""
    h = Haufen()
    belag(h, -4.6, -1.8, 21.6, 24.6, y=OBEN + 1.25)
    for z in (21.75, 24.45):
        mauer(h, -4.6, -1.8, z, 0.15, OBEN - 0.1, OBEN + 0.93, quer=True, kurs=0.36)
    for x in (-4.45, -1.95):
        mauer(h, 21.6, 24.6, x, 0.15, OBEN - 0.1, OBEN + 0.93, kurs=0.36)
    for i, o in enumerate((0.98, 0.72)):
        z = 21.6 - 0.34 * i
        h.stein((-3.9, OBEN - 0.05 + 0.3 * i, z - 0.36), (-2.5, OBEN + o, z), moos=0.35)
    for x, z, w in ((-2.4, 20.5, 0.42), (-3.7, 20.3, 0.36), (-3.1, 20.1, 0.3)):
        h.stein((x, OBEN - 0.03, z), (x + w * 1.5, OBEN + w * 0.62, z + w), moos=0.4, wackeln=0.05)
    h.schreibe("sims")


bruecke()
sims()
