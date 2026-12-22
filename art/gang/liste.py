"""Der Gang, Werkzeug für die Ausstattung: die Liste der Einträge, Punkte auf Boden, Wand und Decke, Lampen, Kristalle,
Licht aus Schloten"""

import numpy as np

from hoehle_szene.buch import JADE, KALT, gier, strahl
from .form import bodenhoehe
from .linie import bei, punkt, richtung

WARM = [1.0, 0.56, 0.24]  # Kerzen, etwas heller als die Feuer der Halle
DAEMMER = [0.42, 0.60, 0.80]
STEINE = [f"rock_moss_set_01_rock0{i}" for i in (1, 2, 4, 6)] + [
    f"rock_moss_set_02_rock{i:02}" for i in (7, 8, 9, 11, 12)
]


class Liste:
    def __init__(self):
        self.L = []

    def ding(self, s, model, pos, yaw=0.0, scale=1.0, nick=0.0, roll=0.0, **k):
        groesse = [float(a) for a in scale] if np.ndim(scale) else float(scale)
        rot = [float(yaw) % 360, float(nick), float(roll)]
        name = {"name": k.pop("name")} if "name" in k else {}
        self.L.append(
            (float(s), "entity", dict(**name, model=model, pos=np.asarray(pos, float), rot=rot, scale=groesse, **k))
        )

    def licht(self, s, pos, farbe, power, radius=0.15, weit=9, flacker=0.0, tag=None):
        k = dict(color=farbe, power=float(power), radius=float(radius), range=float(weit), flicker=float(flacker))
        pos = np.asarray(pos, float)
        if tag:
            self.L.append((float(s), "entity", dict(pos=pos, light=dict(pos=[0, 0, 0], **k), tags=[tag])))
        else:
            self.L.append((float(s), "light", dict(pos=pos, **k)))

    def dunst(self, s, pos, groesse, dichte, auf=0.05):
        self.L.append((float(s), "mist", dict(pos=np.asarray(pos, float), size=groesse, density=dichte, rise=auf)))


def stein(r, s):
    """Ein Bruchstein und wie er aussieht: vorn bemoost, im Gang kahl"""
    m = str(r.choice(STEINE))
    return m, ({} if s < 9 else dict(paint={m[:16]: "gang_kiesel"}))


def unten(s, u):
    """Punkt auf dem Boden, u nach rechts in halben Breiten"""
    p = punkt(s, u * float(bei(np.array(s))[3]))
    p[1] = float(bodenhoehe(p[0], p[2])[0])
    return p


def wand(s, seite, hoch):
    """Punkt an der Wand, seine Normale"""
    n = richtung(np.array(s))
    p, m, _ = strahl(punkt(s, 0.0, hoch), np.array([-n[1], 0, n[0]]) * seite)
    return p[0], m[0]


def oben(s, u):
    """Punkt an der Decke, seine Normale"""
    p, m, t = strahl(punkt(s, u * float(bei(np.array(s))[3]), 1.8), (0, 1, 0))
    return p[0], m[0], t[0] + 1.8


def lampe(L, r, s, seite, u, art, power=3.0, k=1.0, hoch=0.35):
    """Butterlampen am Wandfuß, ihr Licht sitzt über den Flammen"""
    p = unten(s, seite * u)
    n = richtung(np.array(s))
    L.ding(
        s,
        f"hoehle_lampen{art}",
        p - [0, 0.02, 0],
        gier([n[1] * seite, 0, -n[0] * seite]) + r.uniform(-20, 20),
        k,
        glow=1,
        tags=["lampen"],
        rt=False,
    )
    L.licht(s, p + [0, hoch + 0.25 * k, 0], WARM, power, 0.10, 11, 0.14, "lampenlicht")


def kristall(L, r, s, seite, u, k, power, name=None):
    """Jadekristalle am Wandfuß, ein großer trägt das Licht"""
    n = richtung(np.array(s))
    ein = np.array([n[1], 0, -n[0]]) * seite  # zum Gang hin
    p = unten(s, seite * u)
    q = dict(name=name) if name else {}
    a = -14 * ein[2], 14 * ein[0]
    L.ding(
        s,
        f"hoehle_kristall{r.integers(0, 3)}",
        p - [0, 0.12, 0],
        r.uniform(0, 360),
        k,
        *a,
        **q,
        tags=["gangkristall"],
        glow=1,
        light=dict(pos=[0, 0.8, 0], color=JADE, power=float(power), radius=0.22, range=9),
    )
    for _ in range(4):
        t = s + r.uniform(-0.9, 0.9)
        L.ding(
            t,
            f"hoehle_kristall{r.integers(0, 2)}",
            unten(t, seite * u * r.uniform(0.92, 1.12)) - [0, 0.05, 0],
            r.uniform(0, 360),
            k * r.uniform(0.18, 0.5),
            r.uniform(-24, 24),
            r.uniform(-24, 24),
            glow=0.7,
        )


def schlot(L, s, u, power):
    """Kaltes Licht von weit oben: hängt so hoch im Schlot, wie der Fels frei lässt"""
    p, _, t = strahl(punkt(s, u, 1.8), (0, 1, 0))
    L.licht(s, p[0] - [0, 0.45, 0], KALT, power, 0.18, float(t[0]) + 6)
