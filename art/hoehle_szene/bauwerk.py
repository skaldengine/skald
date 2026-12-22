"""Fels, Tor, Thron, Brüstung, Feuerschalen und Tageslicht"""

import glob
import os

import numpy as np

from hoehle_form import SONNE
from orte import ROOT
from .buch import JADE, KALT


def rohbau(ding):
    """Fels, Boden, Treppe, Brücke, Tor und Thron"""
    # ---------------------------------------------------------------- Rohbau
    for m, tag in (("fels", "fels"), ("grund", "stollen"), ("arena", "arena"), ("ring", "arena"), ("siegel", "arena")):
        for f in sorted(glob.glob(ROOT + f"/games/hoehle/models/hoehle_{m}[0-9]*.skraw")):
            ding(os.path.basename(f)[:-6], (0, 0, 0), tags=[tag])
    for m in ("treppe", "mantel"):
        ding("hoehle_" + m, (0, 0, 0), name=m)
    ding("hoehle_himmel", SONNE * 78, 0, 44, rt=False, glow=1, name="himmel")
    ding("hoehle_bruecke", (0, 0, -24.9))
    ding("hoehle_tor", (0, 3, 27.4), 180, name="tor")
    ding("hoehle_thron", (0, 1, -39), 180, name="thron")


def tageslicht(licht):
    """Licht: kalter Tag durch die Öffnung (erstes Licht = Schatten im Dunst)"""
    licht(SONNE * 46, KALT, 900, 5.0, 95)
    licht((-19 + SONNE[0] * 40, 37, -4 + SONNE[2] * 40), KALT, 90, 2.0, 60)
    licht((0, 9.5, -44), JADE, 46, 1.2, 26)
    licht((-7, 4.5, 99.5), KALT, 60, 1.6, 26)


def feuerschalen(r, ding, huelle):
    """Feuerschalen am Rand der Arena, vom Tor aus paarweise nach hinten"""
    for i, w in enumerate((66, 114, 24, 156, -20, 200, -62, 242)):
        a = np.radians(w)
        p = (19.4 * np.cos(a), 0, 19.4 * np.sin(a))
        ding("hoehle_sockel", p, -w - 90, 1.15)
        huelle("cylinder", (0.9, 1.6), (p[0], 1.6, p[2]))
        ding(
            "schale",
            (p[0], 1.18, p[2]),
            r.uniform(0, 360),
            1.25,
            name=f"feuer{i + 1}",
            tags=["feuerschale"],
            glow=1,
            fire=dict(pos=[0, 1.2, 0], scale=1.9, power=22),
        )
    for i, s in enumerate((-1, 1)):
        ding("hoehle_sockel", (s * 6.6, 1, -31.2), 0, 1.25)
        ding(
            "schale",
            (s * 6.6, 2.3, -31.2),
            r.uniform(0, 360),
            1.35,
            name=f"feuer_thron{i + 1}",
            tags=["feuer", "thronfeuer"],
            glow=1,
            fire=dict(pos=[0, 1.2, 0], scale=2.1, power=30),
        )


def bruestung(r, ding, huelle):
    """Brüstung um die Arena, an Treppe und Brücke offen, stellenweise gebrochen"""
    n = 31
    for i in range(n):
        w = (i + 0.5) / n * 360
        a = np.radians(w)
        x, z = 20.25 * np.cos(a), 20.25 * np.sin(a)
        if (z > 0 and abs(x) < 5.4) or (z < 0 and abs(x) < 4.6):
            continue
        huelle("box", (2.1, 1.6, 0.3), (x, 1.6, z), 90 - w)
        if abs(x) > 8 and i % 5 in (1, 2, 3):
            if r.random() < 0.55:
                ding(
                    "hoehle_truemmer1",
                    (x + r.normal(0, 0.5), -0.05, z + r.normal(0, 0.3)),
                    r.uniform(0, 360),
                    r.uniform(0.45, 0.9),
                )
            continue
        if abs(w - 228) < 14:  # hier schlug der Kopf auf
            for _ in range(2):
                ding(
                    "hoehle_truemmer1",
                    (x + r.normal(0, 0.5), -0.05, z + r.normal(0, 0.5)),
                    r.uniform(0, 360),
                    r.uniform(0.35, 0.8),
                )
            continue
        if r.random() < 0.16:
            ding(
                "hoehle_truemmer1",
                (x + r.normal(0, 0.4), -0.05, z + r.normal(0, 0.3)),
                r.uniform(0, 360),
                r.uniform(0.6, 0.9),
            )
            continue
        ding("hoehle_bruestung", (x, -0.03, z), 90 - w + r.normal(0, 0.8), 1.0, r.normal(0, 0.7), r.normal(0, 0.5))
    for s in (-1, 1):
        huelle("box", (0.45, 2.5, 3.6), (s * 4.35, 2.6, 23.8))
        huelle("box", (0.35, 1.4, 4.4), (s * 3.35, 1.4, -24.8))
        huelle("box", (1.2, 5, 1.4), (s * 4.5, 8, 27.4))
