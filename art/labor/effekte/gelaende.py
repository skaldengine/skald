"""Laborszene „effekte_schau“: ein Prüfgelände mit Zielen aus sechs Stoffen, Teerbahn, Schotter und einem Wagen.
-> games/labor/models/effekte_{platz,ziel_stein,ziel_holz,ziel_stahl,ziel_glas,ziel_erde,wagen}.skraw
python art/labor/effekte/gelaende.py"""

import os, sys
import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path[:0] = [os.path.join(WURZEL, "art", "labor", "einstellungen"), os.path.join(WURZEL, "art")]
import maserung, skraw
from formen import drehen, gitter, glatt, kippen, quader, zusammen

ZIEL = os.path.join(WURZEL, "games", "labor", "models")
rng = np.random.default_rng(5)
maserung.DRAUSSEN |= {"effekte_teer", "effekte_feld", "effekte_beton", "effekte_latte", "effekte_stahl"}


def teil(stoff, t):
    return skraw.Part(stoff, *t, uv=t[0][:, [0, 1]])


def schreibe(name, *teile):
    skraw.write(os.path.join(ZIEL, f"effekte_{name}.skraw"), list(teile))


def flaeche(x0, x1, z0, z1, schritt, hoehe):
    x, z = np.meshgrid(np.arange(x0, x1 + 1e-6, schritt), np.arange(z0, z1 + 1e-6, schritt), indexing="ij")
    p = np.stack([x, hoehe(x, z), z], -1)
    t = gitter(p)[:, ::-1]
    p = p.reshape(-1, 3)
    return p, glatt(p, t), t


def platz():
    wellen = lambda x, z: 0.012 * np.sin(x * 0.31 + z * 0.2) + 0.008 * np.sin(z * 0.9 - x * 0.13)
    rand = lambda z: np.clip((np.abs(z - 5) - 10.5) / 2, 0, 1)
    feld = lambda x, z: wellen(x, z) - 0.03 + 0.05 * np.sin(x * 1.7) * np.sin(z * 2.1) * rand(z) + 0.12 * rand(z)
    teer = lambda x, z: wellen(x, z)
    schreibe(
        "platz",
        teil("effekte_teer", flaeche(-60, 60, -6, 7, 0.5, teer)),
        teil("effekte_feld", flaeche(-60, 60, 7, 60, 0.5, feld)),
        teil("effekte_feld", flaeche(-60, 60, -60, -6, 0.5, feld)),
    )


def ziele():
    q = lambda m, h, f=0.012, w=0.0: quader(m, h, f, rng, w)
    fuss = [q((s * 0.75, 0.05, 0), (0.12, 0.05, 0.34)) for s in (-1, 1)]
    stein = [q((0, 0.45, 0), (1.0, 0.45, 0.16), 0.02, 0.012), q((0.1, 1.31, 0.01), (0.9, 0.4, 0.15), 0.02, 0.02)]
    schreibe("ziel_stein", teil("effekte_beton", zusammen(stein)))
    latten = [q((0, 0.17 + i * 0.262, 0), (1.0, 0.125, 0.03), 0.006, 0.006) for i in range(6)]
    holme = [q((s * 0.8, 0.85, -0.06), (0.05, 0.85, 0.03), 0.006, 0.004) for s in (-1, 1)]
    schreibe("ziel_holz", teil("effekte_latte", zusammen(latten + holme)))
    platte = [q((0, 0.92, 0), (0.95, 0.78, 0.012), 0.004)] + [
        q((s * 0.75, 0.5, -0.12), (0.04, 0.5, 0.04), 0.005) for s in (-1, 1)
    ]
    schreibe("ziel_stahl", teil("effekte_stahl", zusammen(platte + fuss)))
    rahmen = [q((s * 0.95, 0.9, 0), (0.05, 0.9, 0.05)) for s in (-1, 1)] + [
        q((0, y, 0), (0.9, 0.05, 0.05)) for y in (0.12, 1.75)
    ]
    scheibe = q((0, 0.93, 0), (0.9, 0.77, 0.006), 0.002)
    schreibe("ziel_glas", teil("effekte_latte", zusammen(rahmen)), teil("effekte_scheibe", scheibe))
    # Sandsäcke zählen als Erde
    saecke = []
    for reihe in range(5):
        for k in range(4):
            x = (k - 1.5) * 0.5 + (reihe % 2) * 0.22
            p, n, t = drehen([(0.0, -0.3), (0.12, -0.28), (0.17, -0.12), (0.18, 0.1), (0.13, 0.27), (0.0, 0.3)], 18)
            p = p * [1, 0.95, 1]
            p, n, t = kippen((p, n, t), rng.uniform(-6, 6), 0, 90, (0, 0, 0))
            p = p * [1, 0.62, 1.25] + [x, 0.11 + reihe * 0.2, rng.uniform(-0.03, 0.03)]
            p = p + n * rng.normal(0, 0.004, (len(p), 1))
            saecke.append((p, glatt(p, t), t))
    schreibe("ziel_erde", teil("effekte_sack", zusammen(saecke)))


def wagen():
    """Nur ein Klotz auf Rädern: Er soll Reifen, Auspuff und Funken tragen, nicht schön sein"""
    k = [
        quader((0, 0.52, 0), (0.86, 0.22, 2.05), 0.07),
        quader((0, 0.86, 0.25), (0.70, 0.22, 1.05), 0.12),
        quader((0, 0.40, -2.0), (0.80, 0.14, 0.12), 0.04),
        quader((0, 0.40, 2.0), (0.80, 0.14, 0.12), 0.04),
    ]
    raeder = []
    for x in (-0.80, 0.80):
        for z in (-1.3, 1.3):
            halb = [(0, 0.11), (0.2, 0.11), (0.3, 0.11), (0.33, 0.08)]
            profil = [(r, -y) for r, y in halb] + halb[::-1]
            raeder.append(kippen(drehen(profil, 40), 0, 0, 90, (x, 0.33, z)))
    schreibe("wagen", teil("effekte_lack", zusammen(k)), teil("effekte_reifen", zusammen(raeder)))


if __name__ == "__main__":
    for tun in (platz, ziele, wagen):
        tun()
        print(tun.__name__, flush=True)
