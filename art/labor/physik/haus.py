"""Bauwerke zum Einstürzen: ein Haus aus Bruchstein, Fachwerk und Ziegeln, und ein Steg auf Holzböcken"""

from formen import *
from mauern import teilung

LEHM, ZIEGEL = "einsturz_lehm", "einsturz_ziegel"
# Haus: Breite, Tiefe, Mauerdicke, Höhe einer Lage
B, T, D, LAGE = 5.0, 4.0, 0.4, 0.3
# Dach: Höhe der Sparrenmitte über der Wand, Neigung
TRAUF, STEIL = 5.15, 0.713


def mauer(lang, offen, seed):
    """Acht Lagen Steine, um x = 0. `offen`: Öffnungen (x0, x1, unterste Lage, erste Lage darüber), darüber ein Sturz"""
    r = np.random.RandomState(seed)
    o = []
    weg = [(x0, x1, u, h) for x0, x1, u, h in offen] + [(x0 - 0.3, x1 + 0.3, h, h + 1) for x0, x1, _, h in offen]
    for k in range(8):
        stuecke = [(a - lang / 2, b - lang / 2) for a, b in teilung(lang, r, 0.45, 0.75)]
        for x0, x1, u, h in weg:
            if not u <= k < h:
                continue
            neu = []
            for a, b in stuecke:
                if b <= x0 or a >= x1:
                    neu.append((a, b))
                else:
                    neu += [(a, x0)] * bool(x0 - a > 0.08) + [(x1, b)] * bool(b - x1 > 0.08)
            stuecke = neu
        for i, (a, b) in enumerate(stuecke):
            s = stein(((b - a) / 2 - 0.003, LAGE / 2 - 0.002, D / 2 * r.uniform(0.94, 1.05)), seed + 50 * k + i, fein=7)
            o += rueck([s], weg=((a + b) / 2, (k + 0.5) * LAGE, 0))
    for i, (x0, x1, _, h) in enumerate(offen):
        y = (h + 0.5) * LAGE
        o.append(balken((x0 - 0.297, y, 0), (x1 + 0.297, y, 0), D * 0.95, LAGE - 0.006, seed + 900 + i))
    return o


def feld(x, y, z, breit, hoch, seed, quer=False):
    """Ausfachung aus Lehm zwischen zwei Pfosten"""
    h = (0.06, hoch / 2, breit / 2) if quer else (breit / 2, hoch / 2, 0.06)
    p, t, e = kasten(h, 0.02, 9, seed, 0.004, 0.02, 0.01)
    return rueck([teil(LEHM, p, t, e, None, 0.5, 0.0)], weg=(x, y, z))


def hoehe(z):
    """Mitte der Sparren über der Stelle z"""
    return TRAUF + (1.85 - abs(z)) * STEIL


def haus():
    """5 × 4 m, 6,6 m hoch. Tür und Schaufenster vorn (z > 0), so steht die Front auf drei Pfeilern"""
    o = rueck(mauer(B, [(-1.5, -0.5, 0, 7), (0.4, 1.6, 2, 6)], 3000), weg=(0, 0, T / 2 - D / 2))
    o += rueck(mauer(B, [(-0.6, 0.6, 3, 6)], 4000), weg=(0, 0, D / 2 - T / 2))
    for x, s in ((-1, 5000), (1, 6000)):
        o += rueck(mauer(T - 2 * D - 0.006, [(-0.5, 0.5, 3, 6)], s), (90, 0, 0), (x * (B / 2 - D / 2), 0, 0))
    # Decke: Balken quer, Bretter längs
    for i, x in enumerate(np.linspace(-2.2, 2.2, 9)):
        o.append(balken((x, 2.51, -T / 2 - 0.15), (x, 2.51, T / 2 + 0.15), 0.18, 0.215, 7000 + i))
    for i, z in enumerate(np.linspace(-1.85, 1.85, 11)):
        for a, b in ((-2.5, -0.003), (0.003, 2.5)):
            o.append(balken((a, 2.645, z), (b, 2.645, z), 0.362, 0.05, 7100 + 2 * i + (a > 0), fein=5))
    # Fachwerk: Schwellen, Pfosten, Rähm
    n = 7200
    for y in (2.77, 4.97):
        for z in (-1.85, 1.85):
            n += 1
            o.append(balken((-2.5, y, z), (2.5, y, z), 0.2, 0.196, n))
        for x in (-2.4, 2.4):
            n += 1
            o.append(balken((x, y, -1.747), (x, y, 1.747), 0.2, 0.196, n))
    reihe = np.linspace(-2.4, 2.4, 4)
    for x, z in [(x, z) for x in reihe for z in (-1.85, 1.85)] + [(-2.4, 0), (2.4, 0)]:
        n += 1
        o.append(balken((x, 2.87, z), (x, 4.87, z), 0.18, 0.18, n))
    for z in (-1.85, 1.85):
        for i in range(3):
            n += 1
            if z > 0 and i == 1:  # vorn in der Mitte ist ein Fenster
                continue
            o += feld((reihe[i] + reihe[i + 1]) / 2, 3.87, z, 1.415, 1.99, n)
    for x in (-2.4, 2.4):
        for z in (-0.925, 0.925):
            n += 1
            o += feld(x, 3.87, z, 1.665, 1.99, n, True)
    # Dach: Firstpfosten, First, Sparren, Ziegel in großen Platten
    first = TRAUF + 1.78 * STEIL
    for x in (-2.4, 2.4):
        n += 1
        o.append(balken((x, 5.07, 0), (x, first - 0.1, 0), 0.16, 0.16, n))
    o.append(balken((-2.65, first, 0), (2.65, first, 0), 0.14, 0.2, n + 1))
    w = np.degrees(np.arctan(STEIL))
    for i, x in enumerate(np.linspace(-2.4, 2.4, 5)):
        for s in (-1, 1):
            unten, oben = (x, hoehe(2.25), 2.25 * s), (x, hoehe(0.075), 0.075 * s)
            o.append(balken(unten, oben, 0.12, 0.16, 7400 + 2 * i + (s > 0)))
    c, si = np.cos(np.radians(w)), np.sin(np.radians(w))
    for i, x in enumerate((-1.8, -0.6, 0.6, 1.8)):
        for k, u in enumerate(np.linspace(0.05, 2.35, 6)[:-1] + 0.23):
            for s in (-1, 1):
                q = 7500 + 20 * i + 2 * k + (s > 0)
                p, t, e = kasten((0.597, 0.03, 0.23 / c - 0.004), 0.012, 9, q, 0.004, 0.02, 0.004)
                hoch = 0.08 + 0.032
                ort = (x, hoehe(u) + c * hoch, (u + si * hoch) * s)
                o += rueck([teil(ZIEGEL, p, t, e, None, 0.3 + 0.4 * (q * 0.37 % 1), 0.0)], (0, w * s, 0), ort)
    return o


def steg():
    """Steg entlang x, 8 m lang, 2,6 m hoch, auf vier Böcken"""
    o, n = [], 8000
    for x in (-3.0, -1.0, 1.0, 3.0):
        for z in (-1, 1):
            n += 1
            o.append(stab((x, 0, 0.8 * z), (x, 2.2, 0.55 * z), 0.09, n))
        n += 2
        o.append(balken((x, 2.29, -0.85), (x, 2.29, 0.85), 0.16, 0.18, n - 1))
        o.append(balken((x + 0.12, 0.5, -0.78), (x + 0.12, 1.75, 0.66), 0.06, 0.12, n))
    for z in (-0.5, 0.5):
        for a, b in ((-4.0, -1.003), (-1.0, 0.997), (1.0, 4.0)):
            n += 1
            o.append(balken((a, 2.47, z), (b, 2.47, z), 0.14, 0.18, n))
    for i, x in enumerate(np.linspace(-3.86, 3.86, 27)):
        o.append(balken((x, 2.585, -0.8), (x, 2.585, 0.8), 0.272, 0.05, 8100 + i, fein=5))
    return o
