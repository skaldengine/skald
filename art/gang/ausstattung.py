"""Was im Gang steht, hängt und leuchtet: eine Liste für beide Szenen, in den Achsen der Höhle, jeder Eintrag mit seinen
Metern ab dem Mund. szene.py schreibt daraus die Einträge der Klamm und der Höhle."""

import numpy as np

from hoehle_szene.buch import JADE, gier
from .form import SINTER, bodenhoehe
from .linie import NAHT, bei, punkt
from .liste import DAEMMER, WARM, Liste, kristall, lampe, oben, schlot, stein, unten, wand


def eingang(L, r):
    """Hinter dem Fall: Tageslicht, Farne, Wurzeln, eine Laterne, die jemand stehen ließ"""
    p = unten(3.4, -0.82)
    L.ding(3.4, "wooden_lantern_01", p + [0, 0.02, 0], 40, 1.25, glow=1)
    L.licht(3.4, p + [0, 0.30, 0], WARM, 2.4, 0.06, 9, 0.3, "lampenlicht")
    # Das Licht liegt im Schaum am Fuß des Falls und wirft durch sein Netz Wellenlicht an Wand und Decke. 7 = in beiden
    p = np.array([-3.7, 1.30, 126.7])
    L.ding(7.0, "gang_wassernetz", p, 0, 0.8, name="wassernetz")
    L.licht(7.0, p, [0.62, 0.86, 1.0], 60, 0.03, 18, 0, "wellenlicht")
    L.ding(4.6, "gang_steinmann0", unten(4.6, 0.80), 20, 1.0)
    L.ding(5.1, "gang_steinmann1", unten(5.1, 0.93), 200, 0.9)
    a, _ = wand(2.6, -1, 2.75)
    b, _ = wand(3.5, 1, 2.95)
    v = b - a
    lang = np.linalg.norm(v)
    L.ding(
        3.0,
        "gang_fahnen",
        a,
        np.degrees(np.arctan2(-v[2], v[0])),
        lang / 4.4,
        0,
        np.degrees(np.arcsin(v[1] / lang)),
        wind=True,
        rt=False,
    )
    for _ in range(34):
        s = r.uniform(0.2, 7) * r.uniform(0.4, 1)
        p, n = wand(s, r.choice([-1, 1]), r.uniform(0.2, 3.0))
        k = r.uniform(0.5, 1.15)
        L.ding(
            s,
            f"fern_02_{r.choice(list('abcd'))}",
            p - n * 0.04,
            r.uniform(0, 360),
            k,
            *_neig(n, 0.75),
            wind=True,
            rt=False,
            far=26,
        )
    for s, u, m, k in (
        (1.2, -0.5, 0, 0.42),
        (2.2, 0.4, 1, 0.6),
        (4.4, 0.1, 2, 0.45),
        (6.6, -0.5, 1, 0.5),
        (9.6, 0.3, 0, 0.42),
    ):
        p, n, _ = oben(s, u)
        L.ding(s, f"hoehle_wurzel{m}", p + [0, 0.05, 0], r.uniform(0, 360), k, tags=["wurzel"])


def _neig(n, wie=1.0):
    """Nicken und Rollen, damit das Ding aus der Fläche mit Normale n wächst"""
    n = np.asarray(n) * wie + np.array([0, 1 - wie, 0])
    n = n / np.linalg.norm(n)
    return np.degrees(np.arctan2(n[2], n[1])), -np.degrees(np.arcsin(np.clip(n[0], -1, 1)))


def sinterkammer(L, r):
    """Der erste große Raum: Becken, Säulen, Halme, Jadelicht im Wasser. Hier wechselt die Szene"""
    for (s, seite, *_), m, k in ((SINTER[1], 0, 1.0), (SINTER[2], 1, 1.0)):
        p, n = wand(s, seite, 0.35)
        yaw = np.degrees(np.arctan2(n[0], n[2]))
        q = p + n * [1, 0, 1] * 0.10
        q[1] = float(bodenhoehe(q[0] + n[0] * 0.7, q[2] + n[2] * 0.7)[0]) - 0.02
        L.ding(s, f"gang_becken{m}", q, yaw, k)
    for s, u, m, k in (
        (NAHT - 5.2, 0.80, 0, 0.92),
        (NAHT + 1.1, 0.96, 1, 1.0),
        (NAHT + 5.1, -0.90, 2, 0.8),
        (NAHT - 1.2, -1.02, 1, 0.9),
    ):
        p = unten(s, u)
        _, _, h = oben(s, u * 0.9)
        L.ding(
            s, f"gang_saeule{m}", p - [0, 0.1, 0], r.uniform(0, 360), (k, max(h, 2.6) / (5.4, 4.6, 6.2)[m] * 1.04, k)
        )
    kristall(L, r, NAHT + 2.2, -1, 0.93, 0.62, 4.5, "kristall_s1")
    kristall(L, r, NAHT - 6.4, -1, 0.95, 0.42, 1.6)
    lampe(L, r, 29.8, 1, 0.84, 1, 4.0, 0.8)
    lampe(L, r, NAHT + 5.6, 1, 0.80, 2, 2.4, 1.0)
    schlot(L, NAHT - 0.5, 0.45, 60)


def kluften(L, r):
    """Enge Stellen: Zeichen an der Wand, wenig Licht, das nächste schon zu sehen"""
    lampe(L, r, 18.9, 1, 0.86, 2, 2.6, 1.0)
    schlot(L, 15.0, -0.2, 34)
    for s in (7.5, 12.0, 24.5, 38.0, 44.5, 56.0):
        L.licht(s, punkt(s, 0.0, float(bei(np.array(s))[4]) * 0.66), DAEMMER, 1.5, 0.7, 9)
    lampe(L, r, 22.8, -1, 0.85, 0, 2.2, 0.8)
    kristall(L, r, 42.6, 1, 0.92, 0.45, 2.2)
    schlot(L, 47.0, -0.25, 34)
    lampe(L, r, 49.6, -1, 0.80, 2, 2.6, 1.0)
    L.ding(50.6, "gang_steinmann1", unten(50.6, 0.86), 100, 1.0)
    kristall(L, r, 53.4, 1, 0.92, 0.5, 2.6)


def niedrig(L, r):
    """Breit und niedrig, die Decke hängt voller Halme"""
    lampe(L, r, 58.6, 1, 0.82, 1, 4.0, 0.8)
    lampe(L, r, 63.0, 1, 0.84, 0, 3.0, 0.9)
    kristall(L, r, 66.8, -1, 0.95, 0.55, 3.0, "kristall_s2")
    nische(L, 67.8, 1, "hoehle_buddha_ganz", 0.98)


def nische(L, s, seite, figur, k):
    p, n = wand(s, seite, 1.2)
    v = n * [1, 0, 1]
    v = v / np.linalg.norm(v)
    yaw = gier(v)
    q = np.array([p[0], float(bei(np.array(s))[2]) + 0.45, p[2]])
    L.ding(s, "hoehle_nische", q - v * 0.62 - [0, 0.75, 0], yaw, 0.52)
    L.ding(s, figur, q - v * 0.50 - [0, 0.1 if k < 1 else 0, 0], yaw, k)
    L.ding(s, "hoehle_lampen1", q + v * 0.10 - [0, 0.43, 0], yaw, 0.8, glow=1, tags=["lampen"], rt=False)
    L.licht(s, q + v * 0.60 + [0, 0.45, 0], WARM, 4.5, 0.12, 12, 0.12, "lampenlicht")


def schrein(L, r):
    """Schreinkammer: großes Relief, Räuchergefäß, Lampen am Wasser"""
    s = 81.0
    p, n = wand(s, 1, 2.4)
    v = n * [1, 0, 1]
    v = v / np.linalg.norm(v)
    q = np.array([-v[2], 0, v[0]])
    yaw, y = gier(v), -0.62
    p = p * [1, 0, 1]
    for m in ("hoehle_paradies", "hoehle_rahmen"):
        L.ding(s, m, p + v * 0.15 + [0, y + 0.75, 0], yaw, 1.6)
    L.ding(s, "hoehle_raeucher", p + v * 1.7 + [0, y, 0], yaw, 0.8, glow=0)
    for e in (-2.2, -1.2, 1.3, 2.4):
        o = p + v * r.uniform(0.8, 1.2) + q * e
        o[1] = float(bodenhoehe(o[0], o[2])[0])
        L.ding(s, f"hoehle_lampen{r.integers(0, 3)}", o, yaw, 1.1, glow=1, tags=["lampen"], rt=False)
    L.licht(s, p + v * 1.4 + [0, y + 1.3, 0], WARM, 6.5, 0.25, 13, 0.1, "lampenlicht")
    s = 77.0
    p, n = wand(s, -1, 1.6)
    v = n * [1, 0, 1]
    v = v / np.linalg.norm(v)
    for m, k in (("hoehle_versammlung", 1.35), ("hoehle_rahmen", (1.35, 1.02, 1.2))):
        L.ding(s, m, p + v * 0.05 - [0, 0.6, 0], gier(v), k)
    L.licht(s, p + v * 1.1 - [0, 0.9, 0], WARM, 4, 0.2, 10, 0.1, "lampenlicht")
    kristall(L, r, 86.0, -1, 0.95, 0.6, 3.5, "kristall_s3")
    L.L.append(
        (
            s,
            "water",
            dict(
                name="lache",
                pos=np.array([6.0, -0.55, 65.0]),
                size=[13, 12],
                waves=0.03,
                clear=2.5,
                color=[0.02, 0.035, 0.03],
                foam=0,
            ),
        )
    )
    L.dunst(s, (5, 1.0, 65), [8, 3.5, 8], 0.010)


def aufstieg(L, r):
    """Hinter dem Schrein steigt der Gang, dann fällt durch einen Spalt grünes Licht aus der Halle"""
    nische(L, 91.0, -1, "hoehle_fluegelwesen", 1.7)
    schlot(L, 98.0, 0.05, 60)
    for s in (72.0, 88.0, 94.5, 104.0, 109.5, 116.0):
        L.licht(s, punkt(s, 0.0, float(bei(np.array(s))[4]) * 0.66), DAEMMER, 1.6, 0.7, 10)
    lampe(L, r, 100.2, -1, 0.80, 2, 2.6, 1.0)
    kristall(L, r, 107.2, 1, 0.92, 0.5, 3.0, "kristall_s4")
    L.licht(112.6, (-10.6, 5.3, 31.0), JADE, 16, 0.35, 15, 0, "jadelicht")
    L.dunst(112.6, (-9.4, 4.4, 35.5), [3.6, 3.4, 6.0], 0.045)
    lampe(L, r, 119.6, 1, 0.80, 1, 6.0, 1.1)
    lampe(L, r, 121.4, -1, 0.80, 1, 6.0, 1.1)
    # Die Pfosten des Tors: Bildplatten zum Gang hin und ein Licht, das über sie streicht
    for x, platte in ((4.3, "hoehle_paradies"), (-4.3, "hoehle_versammlung")):
        L.ding(123.0, platte, (x, 5.05, 29.02), 0, 0.52)
        L.licht(123.0, (x * 0.62, 4.5, 31.4), WARM, 5.0, 0.25, 7)


def saum(L, r):
    """Entlang des ganzen Gangs: Bruch am Wandfuß, Zapfen und Halme an der Decke, Pilze, Wurzeln an den Schloten"""
    s = 0.6
    while s < 122:
        s += r.uniform(0.22, 0.62)
        w = float(bei(np.array(s))[3])
        seite = r.choice([-1, 1])
        k = r.uniform(0.12, 0.42) * (1.35 if w > 2.2 else 0.85)
        p = unten(s, seite * r.uniform(0.94, 1.12))
        if 73 < s < 85 and seite > 0:
            continue
        m, farbe = stein(r, s)
        L.ding(s, m, p - [0, 0.20 * k, 0], r.uniform(0, 360), k, r.normal(0, 12), r.normal(0, 12), **farbe)
        for _ in range(r.integers(2, 6)):
            q = s + r.uniform(-0.6, 0.6)
            g = r.uniform(0.03, 0.10)
            p = unten(q, r.choice([-1, 1]) * r.uniform(0.62, 1.05))
            m, farbe = stein(r, s)
            L.ding(
                q,
                m,
                p - [0, 0.2 * g, 0],
                r.uniform(0, 360),
                g,
                r.normal(0, 25),
                r.normal(0, 25),
                rt=False,
                far=16,
                **farbe,
            )
        feucht = np.exp(-(((s - NAHT) / 6) ** 2)) + np.exp(-(((s - 60) / 7) ** 2)) + 0.25
        if s > 5 and r.random() < 0.65 * feucht:
            p, n, h = oben(s, r.uniform(-0.85, 0.85))
            if n[1] < -0.35:
                g = r.uniform(0.07, 0.20) * np.clip((h - 2.2) / 2, 0.25, 1.2)
                L.ding(
                    s,
                    f"hoehle_zapfen{r.integers(0, 5)}",
                    p + [0, 0.3 * g, 0],
                    r.uniform(0, 360),
                    (g, g * r.uniform(0.7, 1.3), g),
                )
        if s > 9 and r.random() < 0.7 * feucht:
            p, n, h = oben(s, r.uniform(-0.8, 0.8))
            if n[1] < -0.5 and h < 6.5:
                L.ding(
                    s,
                    f"gang_halme{r.integers(0, 3)}",
                    p,
                    r.uniform(0, 360),
                    r.uniform(0.7, 1.15) * np.clip((h - 1.9) / 1.6, 0.35, 1),
                    far=24,
                )
        if s > 12 and r.random() < 0.16:
            p, n = wand(s, r.choice([-1, 1]), r.uniform(0.05, 1.2))
            L.ding(
                s,
                f"hoehle_pilze{r.integers(0, 2)}",
                p - n * 0.03,
                r.uniform(0, 360),
                r.uniform(0.25, 0.7),
                *_neig(n, 0.4),
                glow=1,
                tags=["pilze"],
                rt=False,
                far=30,
            )
    for m in (4.8, 6.0, 15.0, 14.2, 16.0, NAHT - 0.6, 47.0, 46.0, 63.0, 98.0, 97.0, 99.2):
        p, n, h = oben(m, r.uniform(-0.6, 0.6))
        if h > 7:  # Schlot: die Wurzeln hängen an seiner Wand
            p, n = wand(m, r.choice([-1, 1]), 3.4)
        L.ding(m, f"gang_haarwurzel{r.integers(0, 3)}", p - n * 0.05, r.uniform(0, 360), r.uniform(0.7, 1.2), far=30)


def alles():
    r = np.random.default_rng(23)
    L = Liste()
    for f in (eingang, kluften, sinterkammer, niedrig, schrein, aufstieg, saum):
        f(L, r)
    return L.L
