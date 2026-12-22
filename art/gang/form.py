"""Form des Gangs als Abstandsfunktion: Kluft, Gewölbe, Absätze nach der Schichtung, Sinterkaskaden, Schlote, dazu der
Boden mit Rinnsal und Pfützen. < 0 = Luft."""

import numpy as np

from sdf import F, noise, smax, smin, st
from .linie import NAHT, S, bei, lage

# Sinterkaskaden: Meter, Seite (−1 links, 1 rechts), Mitte über dem Boden, Breite entlang, Höhe, Tiefe
SINTER = (
    (6.5, -1, 1.6, 1.5, 2.3, 0.85),
    (NAHT - 3.5, -1, 1.9, 1.9, 2.7, 1.15),
    (NAHT + 3.0, 1, 1.5, 1.6, 2.3, 1.0),
    (45.5, -1, 1.9, 1.2, 2.2, 0.55),
    (57.5, 1, 1.1, 1.8, 1.7, 1.0),
    (68.0, -1, 1.5, 1.5, 2.2, 0.9),
    (93.5, 1, 1.9, 1.3, 2.5, 0.7),
    (106.0, -1, 2.0, 1.4, 2.6, 0.6),
    (112.0, 1, 1.7, 1.7, 2.6, 1.0),
)
# Schlote und Klüfte in der Decke: Meter, seitlich, Länge, Breite, Höhe über dem Boden
SCHLOTE = (
    (4.6, 0.5, 1.5, 0.55, 9.0),
    (15.0, 0.1, 3.0, 0.42, 10.5),
    (NAHT - 0.5, 0.7, 1.7, 0.9, 10.0),
    (47.0, 0.0, 3.2, 0.45, 9.5),
    (63.0, -0.5, 1.2, 0.7, 7.5),
    (98.0, 0.1, 3.4, 0.5, 10.5),
)
# Pfützen: Meter, seitlich, halbe Länge, halbe Breite
PFUETZEN = (
    (3.4, -0.7, 1.5, 0.7),
    (8.8, 0.6, 1.3, 0.55),
    (19.0, -0.15, 1.8, 0.45),
    (NAHT - 2.6, 1.0, 1.7, 0.9),
    (NAHT + 1.4, -0.9, 2.1, 1.0),
    (41.0, 0.2, 1.4, 0.5),
    (50.4, -0.1, 1.9, 0.5),
    (59.5, -0.4, 2.3, 1.2),
    (66.5, 0.7, 1.7, 0.8),
    (93.8, -0.2, 1.6, 0.6),
    (103.0, 0.15, 1.9, 0.55),
    (112.5, -0.8, 1.9, 1.1),
)
# Fenster: ein schräger Spalt vom Gang in die Halle, durch ihn sieht man zum ersten Mal, was wartet
FENSTER = dict(von=(-8.4, 4.7, 40.0), nach=(-11.8, 5.8, 25.0), breit=0.52, neigung=0.30)


def _blob(s, u, i):
    m, q, a, b = PFUETZEN[i]
    r = np.sqrt(((s - m) / a) ** 2 + ((u - q) / b) ** 2)
    return r


def bodenhoehe(x, z):
    """Worauf Füße stehen und was man sieht: Lehm und Kies, zum Rand hin ansteigend, Rinnsal und Pfützen eingetieft"""
    x, z = np.asarray(x, float), np.asarray(z, float)
    s, u, i = lage(x, z)
    a = bei(s)
    w = a[..., 3]
    p = lambda f, o, k: noise(np.stack([x, 0 * x + k, z], -1).reshape(-1, 3).astype(F), f, o).reshape(x.shape)
    d = np.abs(u) / w
    y = a[..., 2] + 0.07 * p(0.35, 3, 1) + 0.05 * p(1.3, 3, 2) + 0.010 * p(5.0, 3, 4)
    y = y + 0.26 * st(0.60, 1.10, d) * (1 + 0.7 * p(0.6, 3, 6))
    # Stufen aus Sinter und Lehm: kleine Absätze quer zum Weg
    q = u - 0.42 * w * np.sin(s * 0.33 + 0.8)
    y = y - 0.075 * np.exp(-((q / 0.17) ** 2)) * st(0, 3, s)
    tief = 0 * y
    for k in range(len(PFUETZEN)):
        r = _blob(s, u, k) + 0.35 * p(0.9, 3, 11 + k)
        nah = np.abs(s - PFUETZEN[k][0]) < 6
        g = st(1.15, 0.45, r) * nah
        y = y + (np.minimum(y, spiegel_y(k) - 0.055) - y) * g
        tief = np.maximum(tief, g)
        # Ufer: ringsum liegt der Boden über dem Spiegel, sonst liefe die Pfütze aus
        g = st(0.8, 1.2, r) * st(2.6, 2.1, _blob(s, u, k)) * nah
        y = y + np.maximum(spiegel_y(k) + 0.03 - y, 0) * g
    return y - 0.02, tief, q


def spiegel_y(k):
    """Höhe des Wassers in Pfütze k: knapp unter dem umgebenden Boden"""
    m, q, a, b = PFUETZEN[k]
    return float(min(bei(np.array(m - 0.8 * a))[2], bei(np.array(m + 0.8 * a))[2])) - 0.045


def kammer(p):
    """Hohlraum des Gangs ohne Boden. Rau genug, dass keine runde Röhre bleibt"""
    x, y, z = p.T
    s, u, i = lage(x, z)
    s = np.clip(s, S[0] + 0.3, S[-1] - 0.3)
    a = bei(s)
    w, h, kl = a[:, 3], a[:, 4], a[:, 5]
    v = y - a[:, 2]
    n1 = noise(p, 0.42, 3, 0.5, 11)
    n2 = noise(p, 1.15, 3, 0.55, 12)
    sv = np.stack([s * 0.10, v * 0.9, 0 * s + 3.0 * np.sign(u)], 1).astype(F)
    # Die Kluft lehnt sich und windet sich mit der Höhe
    u = u - kl * (0.34 * np.sin(s * 0.21 + 1.3) * (v - 1.3) * 0.5 + 0.28 * np.sin(v * 1.05 + s * 0.17) * st(1.4, 3, v))
    t = np.clip(v / h, 0, 1.2)
    prof = (1 - kl) * (1 + 0.10 * np.sin(t * 5.0 + s * 0.3)) + kl * (1.12 - 0.72 * st(0.22, 0.95, t))
    # Schichtung: weiche Bänke sind zurückgewittert, harte stehen als Gesims vor. Fällt leicht ein
    lag = v + 0.10 * s * 0.35 + 0.5 * noise(p, 0.12, 2, 0.5, 21)
    band = noise(np.stack([0 * lag, lag * 1.25, 0 * lag], 1).astype(F), 1.0, 2, 0.6, 5)
    bank = st(-0.12, 0.22, band) - 0.5
    q = np.abs(u) / np.maximum(w * prof, 0.2)
    b = (v - h * 0.42) / (h * 0.58)
    d = ((q**2.6 + np.abs(b) ** 2.6 + 1e-9) ** (1 / 2.6) - 1) * np.minimum(w * np.maximum(prof, 0.45), h * 0.5) * 0.85
    d = d - 0.20 * bank * st(0.2, 0.9, v) + 0.34 * n1 + 0.17 * n2 + 0.10 * np.abs(noise(p, (2.4, 1.3, 2.4), 3, 0.5, 5))
    # Ausgewaschene Nischen in den Wänden
    d = d - 0.45 * st(0.22, 0.55, noise(sv, 1.0, 3, 0.5, 31)) * st(0.3, 1.0, v)
    # Schlote
    for m, q0, la, br, ho in SCHLOTE:
        nah = np.abs(s - m) < la + 3
        if not nah.any():
            continue
        r = np.sqrt(((s - m) / la) ** 2 + ((u - q0 * 0.6) / br) ** 2) - 1 + 0.45 * n1
        r = np.maximum(r * min(br, la) * 0.8, np.maximum(v - ho, 2.0 - v))
        d = np.where(nah, smin(d, r, 0.7), d)
    # Sinter: Fels fließt als Kaskade in den Raum, senkrecht gerieft, waagrecht gestuft
    sint = 0 * d
    for m, seite, mitte, la, ho, ti in SINTER:
        nah = np.abs(s - m) < la + 2
        if not nah.any():
            continue
        e = (s - m) / la
        f = (v - mitte) / ho
        rand = w * prof * seite
        g = (u - rand) * -seite  # so weit in den Raum hinein
        fuss = 1 + 0.35 * st(0.2, -0.9, f)
        rief = 0.055 * np.sin(e * la * 9 + 2.5 * noise(p, 0.8, 2, 0.5, 9)) + 0.05 * np.abs(np.sin(v * 3.6 + n2 * 2.2))
        r = (np.sqrt((e / fuss) ** 2 + np.maximum(np.abs(f), 0) ** 2 + (np.maximum(g, 0) / ti / fuss) ** 2) - 1) * 0.7
        r = r * min(ti, 1.0) + rief + 0.06 * n2
        d = np.where(nah, smax(d, -r, 0.35), d)
        sint = np.where(nah, np.maximum(sint, st(0.25, -0.05, r)), sint)
    # Der Weg selbst bleibt frei
    frei = np.maximum(0.93, 0.55 * w)
    u0 = lage(x, z)[1]
    k = np.maximum(np.maximum(np.abs(u0) - frei + 0.10 * n2, v - 2.35 + 0.12 * n1), -0.5 - v)
    return smin(d, k, 0.35), sint


def fenster(p):
    """Schräger Spalt in die Halle"""
    a, b = np.array(FENSTER["von"], F), np.array(FENSTER["nach"], F)
    r = b - a
    L = np.linalg.norm(r)
    r = r / L
    q = p - a
    t = q @ r
    quer = np.array([-r[2], 0, r[0]], F)
    quer /= np.linalg.norm(quer)
    hoch = np.cross(quer, r)
    hoch *= np.sign(hoch[1])
    c, o = q @ quer, q @ hoch
    c = c - FENSTER["neigung"] * o
    n = noise(p, 0.7, 3, 0.5, 17)
    weit = 1 + 0.5 * st(L * 0.45, L, t)
    d = np.maximum(np.abs(c) - FENSTER["breit"] * weit * (1 - 0.35 * np.clip(o / 2, -1, 1)), np.abs(o) - 1.7 * weit)
    return np.maximum(d + 0.22 * n, np.maximum(-t - 1.6, t - L)) * 0.85
