"""Die Arena: ein verlassenes Ausbesserungswerk für Loks. Gespiegelt an x = 0, damit keine Seite einen Vorteil hat.
Schreibt pvp_halle.skraw und die unsichtbare Hülle pvp_halle_<art>.skraw. Maße in Metern, siehe PLAN unten.
python art/labor/pvp/halle.py [--blick]"""

import sys

import numpy as np

from bauklotz import Bau
from halle_innen import container, galerie, leitungen
from halle_plan import ACHSEN, FIRST, GRUBE, TRAUFE, X, ZA, ZR, ZS, F, fenster, putzmaske, rng
from sdf import noise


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
        b.gitter(
            "pvp_beton", (m * gx1, -t, gz0 if m < 0 else gz1), (0, 0, (gz1 - gz0) * -m), (0, t, 0), (-m, 0, 0), 0.3
        )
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
            b.kasten(
                "pvp_tor",
                (m * (X - 0.10), y, -0.2),
                (m * (X - 0.055), y + 0.108, 5.0),
                0.012,
                var=0.35 + 0.2 * rng.random(),
            )
        for z in (-0.32, 5.0):
            b.kasten("pvp_stahl", (m * (X - 0.2), 0, z), (m * X, 4.6, z + 0.12), 0.006)
        b.kasten("pvp_stahl", (m * (X - 0.55), 4.35, -0.4), (m * X, 5.0, 5.2), 0.02)
        # Trennwand vor dem Startraum
        tuer = [(1.1, 0, 3.1, 2.6), (11.7, 0, 14.7, 2.8), (22.4, 0, 24.9, 2.6)]
        glas = [(4.2, 3.0, 7.4, 4.6), (8.0, 3.0, 11.2, 4.6), (15.2, 3.0, 18.4, 4.6)]
        for s in (0, 1):
            x = m * (17.0 + s * 0.34)
            n = (m * (1 if s else -1), 0, 0)
            b.gitter(
                "pvp_ziegel",
                (x, 0, ZR),
                (0, 0, ZA - ZR),
                (0, 5.2, 0),
                n,
                0.22,
                tuer + glas,
                putzmaske(2.0, 15 + s + 2 * m),
            )
        b.gitter("pvp_beton", (m * 17.0, 5.2, ZR), (m * 0.34, 0, 0), (0, 0, ZA - ZR), (0, 1, 0), 0.5)
        for a in glas:
            fenster(b, (m * 17.17, a[1], ZR + a[0]), (0, 0, 1), (-m, 0, 0), 3.2, 1.6, 8, 4, 0.72, int(120 + a[0]))
        for a in tuer:
            for z in (a[0], a[2]):
                k = -1 if z == a[0] else 1
                b.kasten(
                    "pvp_stahl",
                    (m * 16.96, 0, ZR + z - 0.05 * (k > 0) - 0.0),
                    (m * 17.38, a[3], ZR + z + 0.05 * (k < 0)),
                    0.006,
                )
            b.kasten(
                "pvp_stahl",
                (m * 16.96, a[3] - 0.02, ZR + a[0] - 0.15),
                (m * 17.38, a[3] + 0.18, ZR + a[2] + 0.15),
                0.006,
            )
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
        links, rechts, spitze = (
            np.array([x, TRAUFE, ZR]),
            np.array([x, TRAUFE, ZS + 0.3]),
            np.array([x, FIRST - 0.15, zm]),
        )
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
            b.kasten(
                "pvp_stahl",
                (x - 0.12, 7.05, min(z, z + np.sign(z) * 0.4)),
                (x + 0.12, 7.25, max(z, z + np.sign(z) * 0.5)),
                0.005,
            )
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
