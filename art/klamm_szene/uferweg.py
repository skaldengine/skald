"""Was am Weg liegt und steht: Totholz, Laternen, Inschriften"""

import numpy as np

from klamm import UFER_N, UFER_P, breite, fluss_x, pfad_x, spiegel
from .bausteine import M1, M2, by


def totholz(r, ding):
    """Totholz, Wurzeln, alte Bäume am Weg"""
    z = 9.0
    ding("dead_tree_trunk_02", (float(fluss_x(z)) + 0.6, float(spiegel(z)) + 0.55, z), 12, 2.1, 0, 4, tags='["holz"]')
    for m, z, s, k in (
        ("tree_stump_01", 14, -4.6, 1.5),
        ("tree_stump_02", 26, -5, 1.3),
        ("tree_stump_02", -14, -4.4, 1.6),
        ("tree_stump_01", 41, 4.2, 1.4),
    ):
        x = float(pfad_x(z)) + (s if s < 0 else 3)
        ding(m, (x, by(x, z) - 0.05, z), r.uniform(0, 360), k, tags='["holz"]')
    for m, z, dx, k, y in (
        ("island_tree_01", 20.5, -4.2, 1.75, 40),
        ("island_tree_02", -6, -5.2, 2.0, 200),
        ("island_tree_01", 47, -4.5, 1.9, 120),
        ("island_tree_02", 33, -4.4, 1.7, 300),
    ):
        x = float(pfad_x(z)) + dx
        ding(m, (x, by(x, z) - 0.12, z), y, k, wind="true", tags='["baum"]')
    for m, z, dx, k, y in (("island_tree_02", 13, 2.6, 2.1, 80), ("island_tree_02", 38, 3.0, 2.2, 150)):
        x = float(fluss_x(z)) + breite(z) / 2 + dx
        ding(m, (x, by(x, z) - 0.12, z), y, k, wind="true", tags='["baum"]')


def laternen(r, ding):
    """Laternen am Weg"""
    # ---------------- Laternen am Weg
    for n, z in enumerate((-16.0, -3.0, 10.5, 24.0)):
        x = float(pfad_x(z)) + (1.75 if n % 2 else -1.85)
        y = by(x, z)
        ding(M2[(n * 2) % 7], (x, y - 0.12, z), n * 77, 0.62, tags='["block"]')
        ding(
            "wooden_lantern_01",
            (x, y + 0.27 + (0.06 if n % 2 else 0.0), z),
            r.uniform(0, 360),
            1.25,
            glow=1,
            light="{ pos = [0, 0.22, 0], color = [1.0, 0.50, 0.17], power = 2.2, radius = 0.06, "
            "range = 9, flicker = 0.3 }",
        )
    for l, u in ((9.5, -1.35), (20.5, -1.3)):
        j = int(l / 0.1)
        n = UFER_N[j]
        x, z = UFER_P[j, 0] - n[1] * u, UFER_P[j, 1] + n[0] * u
        y = by(x, z)
        ding(
            "wooden_lantern_01",
            (x, y + 0.02, z),
            r.uniform(0, 360),
            1.25,
            glow=1,
            light="{ pos = [0, 0.22, 0], color = [1.0, 0.50, 0.17], power = 2.4, radius = 0.06, "
            "range = 9, flicker = 0.3 }",
        )
    r.uniform(size=4)  # hier standen vier weitere, was danach gewürfelt wird, soll bleiben


def inschriften(ding):
    """Steine mit Inschrift am Weg, Texte in werte/klamm.toml"""
    for k, (x, z, w, nick) in enumerate(
        ((-5.05, 37.07, 46.4, -3), (-4.78, 13.4, 56.8, 2.5), (-10.49, -19.06, 48.2, -4))
    ):
        ding(f"stele{k}", (x, by(x, z) - 0.04, z), w, 1, nick, (4, -5, 2)[k], collider='{ shape = "mesh" }')


def wegsaum(r, ding):
    """Bruchsteine und Farne säumen den Uferweg"""
    for _ in range(46):
        l = r.uniform(3, 28)
        u = r.choice([-1, 1]) * r.uniform(1.2, 1.75)
        j = int(l / 0.1)
        n = UFER_N[j]
        x, z = UFER_P[j, 0] - n[1] * u, UFER_P[j, 1] + n[0] * u
        k = r.uniform(0.16, 0.5)
        ding(
            r.choice(M1 + M2),
            (x, by(x, z) - 0.12 * k, z),
            r.uniform(0, 360),
            k,
            r.uniform(-20, 20),
            r.uniform(-20, 20),
            tags='["block"]',
        )
