"""Die Arena: ein verlassenes Ausbesserungswerk für Loks. Gespiegelt an x = 0, damit keine Seite einen Vorteil hat.
Schreibt pvp_halle.skraw und die unsichtbare Hülle pvp_halle_<art>.skraw. Maße in Metern, siehe PLAN unten.
python art/labor/pvp/halle.py [--blick]"""

import sys

import numpy as np

from bauklotz import Bau, dreh_y
from sdf import noise

F = np.float32
# Länge halb, Rückwand, Stützenreihe, Außenwand des Seitenschiffs, Traufe, First
X, ZR, ZS, ZA, TRAUFE, FIRST = 22.0, -13.0, 8.5, 13.0, 8.7, 11.7
ACHSEN = [-16.5, -11.0, -5.5, 0.0, 5.5, 11.0, 16.5]
GRUBE = (-7.0, 1.7, 7.0, 3.1, 1.25)
rng = np.random.default_rng(7)


def putzmaske(hoehe, saat):
    """Alpha der Ecken: wie viel Putz über den Ziegeln hängt. Unten ganz, zum Rand hin abgeplatzt"""

    def f(P, a, b):
        n = noise((P + saat).astype(F), 0.8, 4, seed=saat)
        m = np.clip((hoehe - b) / 0.6 + n * 2.6, 0, 1) * np.clip(0.9 + n * 3.0, 0, 1)
        c = np.zeros((len(P), 4), F)
        c[:, 0] = 1
        c[:, 2] = 0.45 + 0.25 * noise(P.astype(F), 2.5, 2, seed=saat + 1)
        c[:, 3] = m
        return c

    return f


def fenster(b, o, u, n, breit, hoch, sp, ze, dreck, saat, glas="pvp_scheibe"):
    """Eisenfenster mit Sprossen. o: untere Ecke, u: Richtung, n: nach innen. dreck: Anteil heiler Scheiben"""
    r = np.random.default_rng(saat)
    o, u, n = (np.asarray(x, float) for x in (o, u, n))
    y = np.array([0, 1.0, 0])
    pb, ph = breit / sp, hoch / ze
    for i in range(sp + 1):
        d = 0.05 if i % 4 == 0 else 0.028
        b.balken("pvp_rahmen", o + u * pb * i, o + u * pb * i + y * hoch, d, 0.05, 0.003, n)
    for i in range(ze + 1):
        d = 0.05 if i in (0, ze) or i == ze // 2 else 0.028
        b.balken("pvp_rahmen", o + y * ph * i, o + y * ph * i + u * breit, 0.05, d, 0.003)
    for i in range(sp):
        for j in range(ze):
            w = r.random()
            lo = o + u * (pb * i + 0.014) + y * (ph * j + 0.014)
            a, c = pb - 0.028, ph - 0.028
            var = 0.25 + 0.5 * r.random()
            col = np.tile(np.array([1, 0, var, r.random()], F), (4, 1))
            if w < dreck:
                k = (r.random(2) - 0.5) * 0.02
                p = np.array([lo, lo + u * a + n * k[0], lo + u * a + y * c + n * k[0], lo + y * c + n * k[1]])
                q = np.array([[0, 1, 2], [0, 2, 3]])
                if np.cross(u, y) @ n < 0:
                    q = q[:, ::-1]
                b.netz(glas, p, np.tile(n, (4, 1)), q, col)
                b.netz(glas, p - n * 0.003, np.tile(-n, (4, 1)), q[:, ::-1], col)
            elif w < dreck + 0.16:
                # Zerbrochen: Zacken am Rand
                e = np.array([[0, 0], [a, 0], [a, c], [0, c]])
                m = np.array([a, c]) * (0.35 + 0.3 * r.random(2))
                for k in range(4):
                    if r.random() < 0.8:
                        p0, p1 = e[k], e[(k + 1) % 4]
                        s = p0 + (m - p0) * (0.35 + 0.55 * r.random())
                        s2 = p1 + (m - p1) * (0.15 + 0.5 * r.random())
                        for tri in ((p0, p1, s), (p1, s2, s)):
                            P = np.array([lo + u * t[0] + y * t[1] for t in tri])
                            q = np.array([[0, 1, 2]])
                            if np.cross(P[1] - P[0], P[2] - P[0]) @ n < 0:
                                q = q[:, ::-1]
                            b.netz(glas, P, np.tile(n, (3, 1)), q, col[:3])
                            b.netz(glas, P - n * 0.003, np.tile(-n, (3, 1)), q[:, ::-1], col[:3])
    # Bank und Sturz
    m = o + u * breit / 2
    q = np.abs(u) * (breit / 2 + 0.12) + np.abs(n) * 0.20
    b.kasten("pvp_beton", m - q - [0, 0.12, 0], m + q, 0.012)
    b.kasten("pvp_stahl", m - q + [0, hoch, 0], m + q + [0, hoch + 0.18, 0], 0.006)


def boden(b):
    gx0, gz0, gx1, gz1, t = GRUBE

    def farbe(P, a, c):
        k = np.zeros((len(P), 4), F)
        k[:, 0] = 1
        # Rot bleibt Verdeckung, Alpha: wo Wasser steht. Unter den Löchern im Dach und längs der Schienen
        w = noise(P.astype(F), 0.30, 3, seed=21) + 0.35 * np.exp(-(((P[:, 2] - 1.2) / 2.2) ** 2)) - 0.12
        k[:, 3] = np.clip(w * 2.2 + 0.1, 0, 1)
        k[:, 2] = 0.45 + 0.3 * noise(P.astype(F), 1.1, 3, seed=22)
        return k

    tief = lambda P, a, c: 0.012 * noise(P.astype(F), 0.5, 3, seed=23) * (np.abs(P[:, 2] - 2.4) > 0.9)
    b.gitter("pvp_boden", (-X, 0, ZA), (2 * X, 0, 0), (0, 0, ZR - ZA), (0, 1, 0), 0.33,
             [(gx0 + X, ZA - gz1, gx1 + X, ZA - gz0)], farbe, tief)  # fmt: skip
    for lo, hi in (((-X, ZR), (X, gz0)), ((-X, gz1), (X, ZA)), ((-X, gz0), (gx0, gz1)), ((gx1, gz0), (X, gz1))):
        b.fest("stein", (lo[0], -1.6, lo[1]), (hi[0], 0, hi[1]))
    # Grube: Wände, Boden, Stufen
    b.gitter("pvp_beton", (gx0, -t, gz0), (gx1 - gx0, 0, 0), (0, t, 0), (0, 0, 1), 0.3)
    b.gitter("pvp_beton", (gx1, -t, gz1), (gx0 - gx1, 0, 0), (0, t, 0), (0, 0, -1), 0.3)
    b.beides("pvp_beton", "stein", (gx0, -t - 0.4, gz0 - 0.3), (gx1, -t, gz1 + 0.3), 0.01)
    for m in (-1, 1):
        for i in range(5):
            h = -t + (i + 1) * t / 6
            x = m * (gx1 - 1.75 + i * 0.35)
            b.beides("pvp_beton", "stein", (x, -t, gz0), (m * gx1, h, gz1), 0.012)
        b.gitter("pvp_beton", (m * gx1, -t, gz0 if m < 0 else gz1), (0, 0, (gz1 - gz0) * -m), (0, t, 0), (-m, 0, 0), 0.3)
    # Schienen neben der Grube und bis zu den Toren, Winkel an der Kante
    for z in (gz0 - 0.10, gz1 + 0.10):
        b.kasten("pvp_schiene", (-X, -0.05, z - 0.036), (X, 0.022, z + 0.036), 0.008)
        for s in (-1, 1):
            b.kasten("pvp_spalt", (-X, -0.03, z + s * 0.055 - 0.016), (X, 0.004, z + s * 0.055 + 0.016), 0.002)
    for z in (gz0, gz1):
        b.kasten("pvp_gelb", (gx0, -0.09, z - 0.028), (gx1, 0.007, z + 0.008), 0.003)
    # zweites Gleis unter der Galerieseite
    for z in (-8.9, -7.46):
        b.kasten("pvp_schiene", (-X, -0.05, z - 0.036), (X, 0.020, z + 0.036), 0.008)


def waende(b):
    # Rückwand mit hohen Fenstern
    auf = [(x + 1.15 + X, 5.0, x + 4.35 + X, 8.3) for x in ACHSEN[:-1]] + [(1.2, 5.0, 4.4, 8.3), (39.6, 5.0, 42.8, 8.3)]
    b.gitter("pvp_ziegel", (-X, 0, ZR), (2 * X, 0, 0), (0, TRAUFE, 0), (0, 0, 1), 0.22, auf, putzmaske(2.6, 3))
    for i, a in enumerate(auf):
        fenster(b, (a[0] - X, a[1], ZR - 0.1), (1, 0, 0), (0, 0, 1), 3.2, 3.3, 8, 7, 0.70, 30 + i)
    b.fest("ziegel", (-X, -1, ZR - 0.5), (X, 12, ZR))
    # Obergaden über dem Seitenschiff: hier kommt die Sonne herein
    auf = [(X - x - 4.35, 0.5, X - x - 1.15, 3.8) for x in ACHSEN[:-1]] + [(1.2, 0.5, 4.4, 3.8), (39.6, 0.5, 42.8, 3.8)]
    b.gitter("pvp_ziegel", (X, 4.7, ZS), (-2 * X, 0, 0), (0, TRAUFE - 4.7, 0), (0, 0, -1), 0.3, auf, putzmaske(-3, 5))
    b.gitter("pvp_ziegel", (-X, 4.7, ZS + 0.4), (2 * X, 0, 0), (0, TRAUFE - 4.7, 0), (0, 0, 1), 1.0,
             [(2 * X - a[2], a[1], 2 * X - a[0], a[3]) for a in auf])  # fmt: skip
    for i, a in enumerate(auf):
        fenster(b, (X - a[0], 5.2, ZS + 0.12), (-1, 0, 0), (0, 0, -1), 3.2, 3.3, 8, 7, 0.38, 50 + i)
        for s in (a[0], a[2]):
            b.kasten("pvp_ziegel", (X - s - 0.01, 5.2, ZS), (X - s + 0.01, 8.5, ZS + 0.4), 0.002)
    b.kasten("pvp_stahl", (-X, 4.35, ZS - 0.12), (X, 4.75, ZS + 0.42), 0.01)
    b.fest("ziegel", (-X, 4.35, ZS), (X, 12, ZS + 0.4))
    # Außenwand des Seitenschiffs mit niedrigen Fenstern
    auf = [(X - x - 4.1, 1.5, X - x - 1.4, 3.0) for x in ACHSEN[:-1]]
    b.gitter("pvp_ziegel", (X, 0, ZA), (-2 * X, 0, 0), (0, 3.9, 0), (0, 0, -1), 0.22, auf, putzmaske(1.5, 9))
    for i, a in enumerate(auf):
        fenster(b, (X - a[0], 1.5, ZA + 0.1), (-1, 0, 0), (0, 0, -1), 2.7, 1.5, 6, 3, 0.80, 70 + i)
    b.fest("ziegel", (-X, -1, ZA), (X, 5, ZA + 0.5))
    # Stirnwände mit Rolltor und einem Fensterband darüber
    for m in (-1, 1):
        u = (0, 0, (ZA - ZR) * m)
        o = (m * X, 0, ZR if m > 0 else ZA)
        w = lambda z0, z1: sorted(((z0 - ZR) if m > 0 else (ZA - z0), (z1 - ZR) if m > 0 else (ZA - z1)))
        band = [(w(z, z + 3.2)[0], 5.6, w(z, z + 3.2)[1], 8.3) for z in (-10.6, -6.4, -2.2, 2.0)]
        b.gitter("pvp_ziegel", o, u, (0, FIRST, 0), (-m, 0, 0), 0.25, band, putzmaske(2.9, 11 + m))
        for i, a in enumerate(band):
            p = np.array(o, float) + np.array([m * 0.1, 5.6, m * a[0]])
            fenster(b, p, (0, 0, m), (-m, 0, 0), 3.2, 2.7, 8, 6, 0.75, 90 + i + 10 * m)
        b.fest("ziegel", (m * X, -1, ZR), (m * (X + 0.5), 12.5, ZA))
        # Tor: waagerechte Lamellen
        for i in range(38):
            y = i * 0.115
            b.kasten("pvp_tor", (m * (X - 0.10), y, -0.2), (m * (X - 0.055), y + 0.108, 5.0), 0.012, var=0.35 + 0.2 * rng.random())
        for z in (-0.32, 5.0):
            b.kasten("pvp_stahl", (m * (X - 0.2), 0, z), (m * X, 4.6, z + 0.12), 0.006)
        b.kasten("pvp_stahl", (m * (X - 0.55), 4.35, -0.4), (m * X, 5.0, 5.2), 0.02)
        # Trennwand vor dem Startraum
        tuer = [(1.1, 0, 3.1, 2.6), (11.7, 0, 14.7, 2.8), (22.4, 0, 24.9, 2.6)]
        glas = [(4.2, 3.0, 7.4, 4.6), (8.0, 3.0, 11.2, 4.6), (15.2, 3.0, 18.4, 4.6)]
        for s in (0, 1):
            x = m * (17.0 + s * 0.34)
            n = (m * (1 if s else -1), 0, 0)
            b.gitter("pvp_ziegel", (x, 0, ZR), (0, 0, ZA - ZR), (0, 5.2, 0), n, 0.22, tuer + glas, putzmaske(2.0, 15 + s + 2 * m))
        b.gitter("pvp_beton", (m * 17.0, 5.2, ZR), (m * 0.34, 0, 0), (0, 0, ZA - ZR), (0, 1, 0), 0.5)
        for a in glas:
            fenster(b, (m * 17.17, a[1], ZR + a[0]), (0, 0, 1), (-m, 0, 0), 3.2, 1.6, 8, 4, 0.72, int(120 + a[0]))
        for a in tuer:
            for z in (a[0], a[2]):
                k = -1 if z == a[0] else 1
                b.kasten("pvp_stahl", (m * 16.96, 0, ZR + z - 0.05 * (k > 0) - 0.0), (m * 17.38, a[3], ZR + z + 0.05 * (k < 0)), 0.006)
            b.kasten("pvp_stahl", (m * 16.96, a[3] - 0.02, ZR + a[0] - 0.15), (m * 17.38, a[3] + 0.18, ZR + a[2] + 0.15), 0.006)
        z = [0] + [v for a in tuer for v in (a[0], a[2])] + [ZA - ZR]
        for i in range(0, len(z), 2):
            b.fest("ziegel", (m * 17.0, 0, ZR + z[i]), (m * 17.34, 5.2, ZR + z[i + 1]))
        for a in tuer:
            b.fest("ziegel", (m * 17.0, a[3], ZR + a[0]), (m * 17.34, 5.2, ZR + a[2]))


def tragwerk(b):
    for i, x in enumerate(ACHSEN):
        # Stützen: hinten vor der Wand, vorn frei auf einem Sockel
        for z in (ZR + 0.22, ZS + 0.15):
            b.traeger("pvp_stahl", (x, 0, z), (x, TRAUFE, z), 0.26, 0.34, 0.02, (0, 0, 1))
            for y in np.arange(0.6, TRAUFE, 0.55):
                b.kasten("pvp_stahl", (x - 0.13, y, z - 0.175), (x + 0.13, y + 0.018, z + 0.175), 0.002)
        z = ZS + 0.15
        b.beides("pvp_beton", "stein", (x - 0.34, -0.2, z - 0.34), (x + 0.34, 1.05, z + 0.34), 0.025)
        for y in (0.3, 0.6, 0.9):
            b.kasten("pvp_gelb", (x - 0.343, y - 0.06, z - 0.343), (x + 0.343, y + 0.06, z + 0.343), 0.025)
        b.fest("metall", (x - 0.13, 0, z - 0.17), (x + 0.13, 4.4, z + 0.17))
        b.fest("metall", (x - 0.13, 0, ZR), (x + 0.13, TRAUFE, ZR + 0.4))
        # Binder: Obergurt, Untergurt, Pfosten, Streben
        zm = (ZR + ZS) / 2
        links, rechts, spitze = np.array([x, TRAUFE, ZR]), np.array([x, TRAUFE, ZS + 0.3]), np.array([x, FIRST - 0.15, zm])
        for k in (-0.05, 0.05):
            v = np.array([k, 0, 0])
            b.balken("pvp_stahl", links + v, rechts + v, 0.012, 0.14, 0.002)
            b.balken("pvp_stahl", links + v, spitze + v, 0.012, 0.14, 0.002)
            b.balken("pvp_stahl", rechts + v, spitze + v, 0.012, 0.14, 0.002)
        n = 5
        for a, c in ((links, spitze), (rechts, spitze)):
            fuss = np.array([x, TRAUFE, zm])
            for j in range(1, n):
                o = a + (c - a) * j / n
                u = a + (fuss - a) * j / n
                b.balken("pvp_stahl", u, o, 0.06, 0.06, 0.003)
                b.balken("pvp_stahl", a + (fuss - a) * (j - 1) / n if j > 1 else a, o, 0.05, 0.05, 0.003)
                b.kasten("pvp_stahl", u - [0.07, 0.10, 0.12], u + [0.07, 0.12, 0.12], 0.003)
            b.balken("pvp_stahl", a + (fuss - a) * (n - 1) / n, c, 0.05, 0.05, 0.003)
        b.balken("pvp_stahl", (x, TRAUFE, zm), spitze, 0.07, 0.07, 0.003)
        # Kranbahn
        for z in (ZR + 0.75, ZS - 0.55):
            b.kasten("pvp_stahl", (x - 0.12, 7.05, min(z, z + np.sign(z) * 0.4)), (x + 0.12, 7.25, max(z, z + np.sign(z) * 0.5)), 0.005)
        # Sparren des Seitenschiffs
        b.traeger("pvp_stahl", (x, 4.45, ZS + 0.3), (x, 3.75, ZA), 0.12, 0.22, 0.012)
    for z in (ZR + 0.75, ZS - 0.55):
        b.traeger("pvp_stahl", (-X, 7.45, z), (X, 7.45, z), 0.22, 0.40, 0.02)
        b.kasten("pvp_schiene", (-X, 7.65, z - 0.03), (X, 7.70, z + 0.03), 0.005)


def dach(b):
    zm = (ZR + ZS) / 2
    for seite, z0 in ((-1, ZR - 0.4), (1, ZS + 0.8)):
        o = np.array([-X - 0.3, TRAUFE - 0.05, z0])
        v = np.array([0, FIRST + 0.05, zm]) - np.array([0, TRAUFE - 0.05, z0])
        l = np.linalg.norm(v)
        n = np.array([0, abs(v[2]), abs(v[1]) * seite]) / l
        for i in range(9):
            p = o + v * (i + 0.02) / 8.2 - n * 0.07
            b.kasten("pvp_stahl", p - [0, 0.05, 0.03], p + [2 * X + 0.6, 0.05, 0.03], 0.004)
        reihen, spalten = 5, 52
        for i in range(spalten):
            for j in range(reihen):
                w = rng.random()
                loch = noise(np.array([[i * 0.21, j * 0.5, seite * 3]], F), 1, 2, seed=31)[0]
                licht = i % 9 in (4,) and j in (1, 2, 3)
                if loch > 0.30 or w < 0.03:
                    continue
                q = o + np.array([i * 0.85, 0, 0]) + v * j / reihen + n * (0.012 * ((i + j) % 2) + 0.004 * rng.random())
                kipp = (rng.random() - 0.5) * (0.10 if w > 0.93 else 0.01)
                b.blech("pvp_licht" if licht else "pvp_dach", q, (0.93, kipp, 0), v / reihen * 1.05, n, 0.13, 0.03, 2,
                        0.2 + 0.6 * rng.random(), 0.02, i * 7 + j)  # fmt: skip
    b.kasten("pvp_dach", (-X - 0.3, FIRST - 0.02, zm - 0.3), (X + 0.3, FIRST + 0.05, zm + 0.3), 0.02)
    # Seitenschiff
    o = np.array([-X, 3.95, ZA + 0.3])
    v = np.array([0, 4.72, ZS + 0.4]) - np.array([0, 3.95, ZA + 0.3])
    n = np.array([0, abs(v[2]), v[1]]) / np.linalg.norm(v)
    for i in range(52):
        for j in range(2):
            if rng.random() < 0.05:
                continue
            q = o + np.array([i * 0.85, 0, 0]) + v * j / 2 + n * 0.008 * ((i + j) % 2)
            stoff = "pvp_licht" if i % 6 == 3 and j == 1 else "pvp_dach"
            b.blech(stoff, q, (0.93, 0, 0), v / 2 * 1.04, n, 0.13, 0.03, 1, 0.2 + 0.6 * rng.random(), 0.01, i + 90 * j)
    b.fest("metall", (-X, 12.5, ZR), (X, 13, ZA))


def galerie(b):
    y, z0, z1, xe = 3.6, ZR + 0.05, -9.7, 10.4
    b.fest("metall", (-xe, y - 0.12, z0), (xe, y, z1))
    b.kasten("pvp_gitter", (-xe, y - 0.035, z0), (xe, y, z1), 0.004)
    for z in (z0 + 0.25, (z0 + z1) / 2, z1 - 0.08):
        b.traeger("pvp_stahl", (-xe, y - 0.15, z), (xe, y - 0.15, z), 0.12, 0.22, 0.012)
    for x in np.arange(-xe + 0.1, xe, 1.3):
        b.balken("pvp_stahl", (x, y - 0.09, z0), (x, y - 0.09, z1), 0.06, 0.10, 0.003)
    for x in (-10.25, -5.5, 0, 5.5, 10.25):
        b.traeger("pvp_stahl", (x, 0, z1 - 0.12), (x, y - 0.2, z1 - 0.12), 0.18, 0.18, 0.014, (1, 0, 0))
        b.kasten("pvp_stahl", (x - 0.17, 0, z1 - 0.29), (x + 0.17, 0.02, z1 + 0.05), 0.003)
        b.fest("metall", (x - 0.1, 0, z1 - 0.22), (x + 0.1, y, z1 - 0.02))
        for m in (-1, 1):
            if abs(x + m * 0.8) < xe:
                b.balken("pvp_stahl", (x, y - 1.0, z1 - 0.12), (x + m * 0.8, y - 0.26, z1 - 0.12), 0.06, 0.06, 0.003)

    def gelaender(p, q, tafeln=()):
        p, q = np.asarray(p, float), np.asarray(q, float)
        l = np.linalg.norm(q - p)
        k = max(2, int(np.ceil(l / 1.3)) + 1)
        for t in np.linspace(0, 1, k):
            f = p + (q - p) * t
            b.balken("pvp_gelaender", f, f + [0, 1.08, 0], 0.045, 0.045, 0.004)
        for h in (1.08, 0.72, 0.38):
            b.rohr("pvp_gelaender", [p + [0, h, 0], q + [0, h, 0]], 0.021 if h > 1 else 0.014, 8)
        b.balken("pvp_gelaender", p + [0, 0.07, 0], q + [0, 0.07, 0], 0.006, 0.13, 0.001)

    gelaender((-xe, y, z1 + 0.0), (xe, y, z1 + 0.0))
    b.fest("metall", (-xe, y, z1 - 0.03), (xe, y + 0.12, z1 + 0.03))
    b.fest("metall", (-xe, y + 1.03, z1 - 0.03), (xe, y + 1.10, z1 + 0.03))
    for m in (-1, 1):
        for x0, x1 in ((2.4, 5.2), (7.4, 9.4)):
            b.beides("pvp_blech", "metall", (m * x0, y + 0.10, z1 - 0.045), (m * x1, y + 1.0, z1 - 0.030), 0.003)
        gelaender((m * xe, y, -10.9), (m * xe, y, z1))
        b.fest("metall", (m * xe - 0.03, y, -10.9), (m * xe + 0.03, y + 1.1, z1))
        # Treppe
        n, x0, x1, za, zb = 18, 10.4, 15.6, -12.5, -11.0
        for i in range(n):
            h = y * (i + 1) / (n + 0)
            xa = x1 - (x1 - x0) * i / n
            xb = xa - (x1 - x0) / n - 0.03
            b.kasten("pvp_gitter", (m * xb, h - 0.04, za), (m * xa, h, zb), 0.004)
            b.kasten("pvp_gelb", (m * (xa - 0.04), h - 0.042, za + 0.01), (m * (xa + 0.003), h + 0.002, zb - 0.01), 0.002)
            b.fest("metall", (m * xb, h - 0.2, za), (m * xa, h, zb))
        for z in (za, zb):
            b.balken("pvp_stahl", (m * (x1 + 0.1), 0.02, z), (m * x0, y - 0.05, z), 0.014, 0.26, 0.003)
        for z in (zb,):
            for i in range(0, n + 1, 4):
                xa, h = x1 - (x1 - x0) * i / n, y * i / n
                b.balken("pvp_gelaender", (m * xa, h, z), (m * xa, h + 1.1, z), 0.04, 0.04, 0.004)
            for h in (1.1, 0.6):
                b.rohr("pvp_gelaender", [(m * x1, h, z), (m * x0, y + h, z)], 0.02, 8)


def leitungen(b):
    r = np.random.default_rng(3)
    for y, rad, st in ((3.05, 0.055, "pvp_rohr"), (2.85, 0.035, "pvp_rohr"), (2.72, 0.022, "pvp_stahl")):
        p = [(x, y + 0.01 * np.sin(x), ZR + 0.42) for x in np.arange(-16.8, 16.9, 1.2)]
        b.rohr(st, p, rad, 14)
    for x in (-13.6, -3.1, 4.4, 14.2):
        b.rohr("pvp_rohr", [(x, 0.0, ZR + 0.2), (x, 2.0, ZR + 0.2), (x, 4.8, ZR + 0.2), (x, 8.5, ZR + 0.2)], 0.06, 14)
        for y in (0.9, 2.3, 4.2, 6.4):
            b.kasten("pvp_stahl", (x - 0.09, y, ZR), (x + 0.09, y + 0.05, ZR + 0.28), 0.006)
    # Kabel hängen durch
    for k in range(9):
        x0, x1 = sorted(r.choice(ACHSEN, 2, replace=False))
        z = -11 + 18 * r.random()
        t = np.linspace(0, 1, 24)
        h = 0.3 + 0.8 * r.random()
        p = np.stack([x0 + (x1 - x0) * t, TRAUFE - 0.1 - h * 4 * t * (1 - t), z + 0.4 * np.sin(t * 5)], 1)
        b.rohr("pvp_kabel", p, 0.012, 6)
    for x in (-8.3, 2.7, 8.3):
        p = [(x, TRAUFE - 0.1 - s, -1.8 + 0.1 * np.sin(s * 3)) for s in np.linspace(0, 2.6, 12)]
        b.rohr("pvp_kabel", p, 0.01, 6)


def container(name, farbe):
    """Seecontainer zum Durchgehen, beide Türen offen. Mitte unten im Ursprung, Länge entlang x"""
    b = Bau()
    L, B, H, d = 3.03, 1.22, 2.59, 0.05
    for x in (-1, 1):
        for z in (-1, 1):
            b.kasten(farbe, (x * (L - 0.09), 0.0, z * (B - 0.09)), (x * L, H, z * B), 0.012)
            for y in (0, H - 0.12):
                b.kasten("pvp_stahl", (x * (L - 0.17), y, z * (B - 0.165)), (x * (L + 0.004), y + 0.12, z * (B + 0.004)), 0.01)
        b.kasten(farbe, (x * (L - 0.08), H - 0.12, -B), (x * L, H, B), 0.01)
        b.kasten(farbe, (x * (L - 0.08), 0, -B), (x * L, 0.10, B), 0.01)
    for z in (-1, 1):
        b.kasten(farbe, (-L, H - 0.07, z * (B - 0.06)), (L, H, z * B), 0.008)
        b.kasten(farbe, (-L, 0, z * (B - 0.05)), (L, 0.16, z * B), 0.008)
        # Trapezblech
        n = 22
        for i in range(n):
            xa = -L + 0.09 + (2 * L - 0.18) * i / n
            w = (2 * L - 0.18) / n
            a = z * (B - 0.035)
            c = z * (B - 0.070)
            f = [(xa, a), (xa + 0.40 * w, a), (xa + 0.5 * w, c), (xa + 0.9 * w, c), (xa + w, a)]
            for (x0, z0), (x1, z1) in zip(f[:-1], f[1:]):
                n1 = np.array([-(z1 - z0), 0, x1 - x0])
                n1 = n1 / np.linalg.norm(n1) * np.sign(z)
                P = np.array([[x0, 0.15, z0], [x1, 0.15, z1], [x1, H - 0.06, z1], [x0, H - 0.06, z0]])
                q = np.array([[0, 1, 2], [0, 2, 3]])
                if np.cross(P[1] - P[0], P[2] - P[0]) @ n1 < 0:
                    q = q[:, ::-1]
                b.netz(farbe, P, np.tile(n1, (4, 1)), q)
                b.netz(farbe, P - n1 * 0.002, np.tile(-n1, (4, 1)), q[:, ::-1])
        b.fest("metall", (-L, 0, z * (B - 0.07)), (L, H, z * B))
    b.gitter("pvp_dielen", (-L + 0.05, 0.13, B - 0.05), (2 * L - 0.1, 0, 0), (0, 0, -2 * B + 0.1), (0, 1, 0), 0.4)
    b.gitter(farbe, (-L, H - 0.02, B), (2 * L, 0, 0), (0, 0, -2 * B), (0, 1, 0), 0.5)
    b.gitter(farbe, (-L, H - 0.06, -B), (2 * L, 0, 0), (0, 0, 2 * B), (0, -1, 0), 0.5)
    b.fest("holz", (-L, 0, -B), (L, 0.13, B))
    b.fest("metall", (-L, H - 0.08, -B), (L, H, B))
    # Türflügel, ganz aufgeschlagen an die Seiten
    for x in (-1, 1):
        for z, w in ((-1, 8), (1, 14)):
            R = dreh_y(x * z * w)
            um = np.array([x * L, 0, z * B])
            b.kasten(farbe, (x * (L - 1.18), 0.12, z * (B + 0.02)), (x * L, H - 0.1, z * (B + 0.07)), 0.01, R, um)
            for k in (0.25, 0.75):
                xs = x * (L - 1.18 * k)
                b.kasten("pvp_stahl", (xs - 0.015, 0.1, z * (B + 0.07)), (xs + 0.015, H - 0.08, z * (B + 0.10)), 0.006, R, um)
                b.kasten("pvp_stahl", (xs - 0.05, 1.0, z * (B + 0.09)), (xs + 0.12, 1.05, z * (B + 0.115)), 0.004, R, um)
            b.fest("metall", (x * (L - 1.18), 0.12, z * (B + 0.02)), (x * L, H - 0.1, z * (B + 0.08)), R, um)
    b.schreibe(name)
    return b


def alles():
    b = Bau()
    for f in (boden, waende, tragwerk, dach, galerie, leitungen):
        f(b)
    return b


if __name__ == "__main__":
    b = alles()
    b.schreibe("pvp_halle")
    container("pvp_container_a", "pvp_lack_a")
    container("pvp_container_b", "pvp_lack_b")
    if "--blick" in sys.argv:
        import netz

        t = [(p, q, (0.6, 0.5, 0.4)) for l in b.t.values() for p, _, q, _, _ in l]
        netz.blick("cache/pvp_blick.png", t, ("vorn", "oben", "schraeg"), 900)
