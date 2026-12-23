"""Mauern der kleinen Festung: Stück, Bresche, Eckbastion, Torbau, Treppe. Wehrgang auf 3,6 m, außen ist +z"""

import numpy as np

from arena import hsh, quader, rau
from dorf import ab, tl
from sdf import F, V, box, noise, rot, st

GANG = 3.6


def X(p):
    return p[:, 0], p[:, 1], p[:, 2]


def moos(P, N, C):
    """Verdeckung bleibt, die Maske für Moos steckt im letzten Wert"""
    C[:, 1] = 0
    n = noise(P, 0.9, 4, seed=4)
    C[:, 3] = np.clip(st(-0.1, 0.45, n + 0.35 * N[:, 1] - 0.16 * P[:, 1] + 0.10), 0, 1)


def zinnen(u, y, v, lang, s, fuss=GANG):
    """Brustwehr entlang u bei v = 0 (Mitte), 0.45 dick, mit Lücken zum Schießen"""
    d = np.maximum(np.maximum(ab(u) - lang, ab(v) - 0.225), np.maximum(fuss - 0.3 - y, y - fuss - 1.62))
    luecke = np.maximum(ab(np.mod(u + 1.0, 2.0) - 1.0) - 0.36, fuss + 0.92 - y)
    d = np.maximum(d, -luecke)
    d, _ = quader(d, np.where(ab(v) > 0.2, u, v), y, s, 0.52, 0.30, 0.02)
    oben = np.where(ab(np.mod(u + 1.0, 2.0) - 1.0) < 0.40, fuss + 0.92, fuss + 1.62)
    platte = np.maximum(np.maximum(ab(u) - lang, ab(v) - 0.29), ab(y - oben) - 0.055)
    return np.minimum(d, platte + 0.012 * noise(np.stack([u, y, v], 1), 3, 2, seed=3))


def leib(p, s, lang=3.0, tief=-1.6):
    """Mauer mit leichtem Anlauf, oben Platten als Weg"""
    x, y, z = X(p)
    an = 0.10 * np.clip(1.6 - y, 0, 4)
    d = np.maximum(np.maximum(ab(x) - lang, ab(z) - 1.1 - an), np.maximum(tief - y, y - GANG + 0.02))
    d, _ = quader(d, x, y, s, 0.86, 0.44, 0.034)
    j = np.floor(x / 0.75)
    f = np.minimum(x / 0.75 - j, 1 - x / 0.75 + j) * 0.75
    k = np.floor(z / 0.62 + 0.5 * (j % 2))
    g = z / 0.62 + 0.5 * (j % 2) - k
    f = np.minimum(f, np.minimum(g, 1 - g) * 0.62)
    weg = np.maximum(np.maximum(ab(x) - lang, ab(z) - 1.16), ab(y - GANG + 0.05) - 0.05 - 0.012 * (hsh(j, k, s) - 0.5))
    return np.minimum(d, weg + 0.03 * np.exp(-((f / 0.018) ** 2)))


def mauer(s):
    def f(p):
        x, y, z = X(p)
        d = np.minimum(leib(p, s), zinnen(x, y, z - 0.875, 3.0, s + 1))
        schlitz = np.maximum(np.maximum(ab(x - 0.4) - 0.09, ab(y - 1.9) - 0.55), ab(z) - 2)
        return rau(np.maximum(d, -np.where(z > -0.2, schlitz, 9)), p, s, 0.018)

    return tl(f, (-3.02, -1.6, -1.5), (3.02, 5.4, 1.5), 0.0200, "ki_stein", moos)


def brocken(p, liste):
    """Heruntergefallene Quader"""
    d = np.full(len(p), 9.0, F)
    for c, h, w, q in liste:
        nah = ab(p - V(*c)).max(1) < 1.4
        if nah.any():
            d[nah] = np.minimum(d[nah], box(p[nah], c, h, 0.05, rot("y", w) @ rot("x", q)))
    return d


def schutt(seed, zahl, breit, lang):
    r = np.random.RandomState(seed)
    B = []
    for _ in range(zahl):
        z = r.uniform(-lang, lang)
        x = r.normal(0, breit)
        rand = np.clip(ab(x) / 1.4, 0, 1)
        g = r.uniform(0.10, 0.36)
        B.append(
            ((x, -0.10 + rand * r.uniform(0, 0.55), z), (g * 1.5, g * 0.8, g), r.uniform(0, 180), r.uniform(-25, 25))
        )
    return B


def bresche():
    """Eingestürztes Stück: unten 2,4 m frei, nach oben weiter"""
    B = schutt(5, 60, 1.5, 2.6)
    # In der Mitte bleibt ein Durchgang ohne hohe Steine
    B = [b for b in B if ab(b[0][0]) > 0.95 or b[1][1] < 0.11]

    def f(p):
        x, y, z = X(p)
        d = np.minimum(leib(p, 31), zinnen(x, y, z - 0.875, 3.0, 32))
        i, j = np.floor(x / 0.43 + 0.5 * (np.floor(y / 0.44) % 2)), np.floor(y / 0.44)
        loch = ab(x) - (1.15 + 0.34 * np.maximum(y, 0) + 0.45 * hsh(i, j, 3) + 0.25 * noise(p, 1.1, 2, seed=7))
        d = np.maximum(d, -np.maximum(loch, 0.0 - y))
        boden = np.maximum(np.maximum(ab(x) - 2.2, ab(z) - 1.3), np.maximum(-1.6 - y, y - 0.02))
        return rau(np.minimum(np.minimum(d, boden), brocken(p, B)), p, 33, 0.022)

    return tl(f, (-3.4, -1.6, -3.3), (3.4, 5.4, 3.3), 0.0210, "ki_stein", moos)


def ecke():
    """Bastion 5,4 x 5,4 m, Zinnen nach +x und +z, auf den beiden anderen Seiten schließen die Mauern an"""

    def f(p):
        x, y, z = X(p)
        an = 0.10 * np.clip(1.6 - y, 0, 6)
        q = np.maximum(ab(x), ab(z))
        d = np.maximum(q - 2.7 - an, np.maximum(-3.9 - y, y - GANG))
        d, _ = quader(d, np.where(ab(x) > ab(z), z, x), y, 41, 0.92, 0.46, 0.036)
        kragen = np.maximum(ab(q - 2.72) - 0.12, ab(y - GANG + 0.22) - 0.13)
        d = np.minimum(d, kragen)
        d = np.minimum(d, zinnen(x, y, z - 2.5, 2.72, 42))
        d = np.minimum(d, zinnen(z, y, x - 2.5, 2.72, 43))
        # Auf den Innenseiten nur dort Brustwehr, wo kein Wehrgang ankommt
        innen = np.maximum(ab(x + 2.05) - 0.65, ab(z + 2.5) - 0.2)
        innen = np.minimum(innen, np.maximum(ab(z + 2.05) - 0.65, ab(x + 2.5) - 0.2))
        return rau(np.minimum(d, np.maximum(innen, ab(y - GANG - 0.35) - 0.55)), p, 44, 0.018)

    return tl(f, (-3.4, -3.9, -3.4), (3.4, 5.4, 3.4), 0.0230, "ki_stein", moos)


def torbau():
    """7 x 5 m, Durchfahrt 3,2 m breit, Bogen bis 3,1 m"""

    def f(p):
        x, y, z = X(p)
        an = 0.09 * np.clip(1.6 - y, 0, 6)
        d = np.maximum(np.maximum(ab(x) - 3.5 - an, ab(z) - 2.4 - an), np.maximum(-3.9 - y, y - GANG))
        d, _ = quader(d, np.where(ab(z) > 2.3, x, z), y, 51, 0.92, 0.46, 0.036)
        r = np.hypot(x, np.maximum(y - 1.55, 0))
        gang = np.maximum(r - 1.6, -0.02 - y)
        d = np.maximum(d, -gang)
        w = np.arctan2(np.maximum(y - 1.55, 0), x)
        i = np.floor(w * 5.1)
        fr = np.minimum(w * 5.1 - i, 1 - w * 5.1 + i) * 0.32
        ring = np.maximum(np.maximum(ab(r - 1.79) - 0.19, ab(ab(z) - 2.42) - 0.10), 0.0 - y)
        d = np.minimum(d, ring + 0.03 * np.exp(-((fr / 0.014) ** 2)) + 0.02 * (hsh(i, 1) - 0.5))
        d = np.minimum(d, zinnen(x, y, z - 2.2, 3.5, 52))
        for a in (-1, 1):
            seite = np.maximum(zinnen(z, y, x - a * 3.28, 2.4, 53), 0.1 - z)
            d = np.minimum(d, seite)
        d = np.minimum(d, np.maximum(np.maximum(ab(x) - 3.5, ab(z + 2.2) - 0.18), ab(y - GANG - 0.3) - 0.5))
        return rau(d, p, 54, 0.018)

    return tl(f, (-4.0, -3.9, -3.0), (4.0, 5.4, 3.0), 0.0230, "ki_stein", moos)


def treppe():
    """18 Stufen nach +x auf 3,6 m, oben ein Absatz. 1,4 m breit, lehnt mit +z an der Mauer"""
    n = 18

    def f(p):
        x, y, z = X(p)
        k = np.clip(np.floor((x + 3.4) / 0.3) + 1, 0, n)
        ab_ = np.where(x > 2.0, GANG, k * 0.2)
        d = np.maximum(np.maximum(ab(x) - 3.4, ab(z) - 0.72), np.maximum(-0.8 - y, (y - ab_) * 0.8))
        d, _ = quader(d, x, y, 61, 0.6, 0.40, 0.026)
        wange = np.maximum(ab(z + 0.66) - 0.10, ab(x) - 3.4)
        wange = np.maximum(wange, np.maximum(-0.8 - y, (y - np.clip((x + 3.7) / 0.3 * 0.2, 0, GANG) - 0.10) * 0.8))
        return rau(np.minimum(d, wange), p, 62, 0.012)

    return tl(f, (-3.5, -0.8, -0.9), (3.5, 3.9, 0.8), 0.0150, "ki_stein", moos)
