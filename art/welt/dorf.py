"""Das Dorf: Tal, Häuser, Laternen, Platz, Kram an den Wänden und Zäune"""

import numpy as np
from plan import HAEUSER, WEG, spline

from .lage import GR, LA, bl, bx, bz, dreh, px, pz
from .schreiber import block, ent, titel

R = np.random.RandomState(12)


def tal():
    """Gelände, Eis, Berge und die Brücke"""
    titel("Tal")
    for n, m in (("boden", "tal"), ("eis", "flusseis"), ("berge", "talberge")):
        block("entity", name=n, model=m, snow=0.02 if m == "flusseis" else None)
    block("entity", name="bruecke", model="bruecke", pos=[bx, 0, bz], snow=0.55)


def haeuser():
    """Die Häuser mit Licht aus den Fenstern"""
    titel("Dorf")
    for i, (m, x, z, a) in enumerate(HAEUSER):
        L, W, H, t = GR[m]
        lx = {"haus0": 1.5, "haus1": -1.2, "haus2": -3.0}[m]
        ent(
            m,
            x,
            z,
            a,
            y=0.10,
            name="haus_%d" % i,
            glow=1,
            tags=["haus"],
            collider=dict(shape="box", size=[L / 2, H / 2 + 0.8, W / 2], offset=[0, H / 2 + 0.8, 0]),
            light=dict(
                pos=[lx, 1.6, W / 2 + (1.1 if m != "haus2" else 2.0)], power=3.2, range=8, **{**LA, "radius": 0.35}
            ),
        )


def lampe(x, z, a, p=6.0):
    ent("laterne", x, z, a, glow=1, tags=["laterne"], light=dict(pos=[0.62, 2.06, 0], power=p, range=13, **LA))


def laternen():
    """Laternen am Weg, an der Brücke und an den Häusern"""
    W = spline(WEG, 0.5)
    T = np.gradient(W, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    for k, zz in enumerate((37, 19, 1, -10, -24, -38, -54, -70)):
        i = np.argmin(np.abs(W[:, 1] - zz) + (W[:, 0] > 14) * 99)
        s = 1 if k % 2 else -1
        p = W[i] + np.array([-T[i, 1], T[i, 0]]) * 2.7 * s
        to = W[i] - p
        lampe(p[0], p[1], np.degrees(np.arctan2(-to[1], to[0])))
    for sx, sz in ((-1, -1), (-1, 1), (1, -1), (1, 1)):
        lampe(bx + sx * (bl + 2.6), bz + sz * 2.9, 90 * sz, 5)
    lampe(-17, 12.9, 90)
    lampe(-33.2, 8.0, -90)
    lampe(14.6, -1.6, 90)


def platz():
    """Feuer, Brunnen, Stände und Karren"""
    ent("campfire", px, pz, 20, name="feuer", glow=1, snow=0, fire=dict(pos=[0, 0.05, 0], scale=1.15, power=15))
    for a, d in ((25, 2.5), (150, 2.4), (262, 2.6)):
        ent("sitzstamm", px + d * np.cos(np.radians(a)), pz + d * np.sin(np.radians(a)), 90 - a, snow=0.4)
    ent("brunnen", 2.2, 14.6, 25, collider=dict(shape="cylinder", size=[1.1, 0.5], offset=[0, 0.5, 0]))
    ent("stand0", -11.4, 3.6, 62, name="stand_0")
    ent("stand1", 1.9, 1.2, -100, name="stand_1")
    ent("karren", -8.0, 16.6, [38, 0, 0])
    ent("karren", 6.6, -4.4, [200, 0, 0])
    ent("karren", 45.5, 59.6, [15, 0, 0])


def kram():
    """Fässer, Kisten und Brennholz an den Hauswänden"""
    KRAM = [
        ("fass", -9.0, 4.9),
        ("fass", -9.6, 4.4),
        ("kiste", -10.0, 1.6),
        ("kiste", 3.8, 3.0),
        ("fass", 4.0, -0.5),
        ("kiste", 3.6, -0.9),
    ]
    for i, (m, x, z, a) in enumerate(HAEUSER):
        L, WW, H, t = GR[m]
        for _ in range(3 + i % 3):
            s = R.choice([-1, 1])
            u = R.uniform(-0.38, 0.45) * L
            q = R.rand()
            if abs(u - t) < 1.3:
                u = t + 1.9
            lx, lz = (u, WW / 2 + 0.62) if q < 0.5 and m != "haus2" else (s * (L / 2 + 0.68), R.uniform(-0.4, 0.4) * WW)
            dx, dz = dreh(lx, lz, a)
            KRAM.append((R.choice(["fass", "kiste", "fass"]), x + dx, z + dz))
        dx, dz = dreh(-L / 2 - 1.0, -0.4, a)
        ent("woodpile", x + dx, z + dz, a + 90, snow=0.3) if i % 2 == 0 else None
    for m, x, z in KRAM:
        ent(m, x, z, R.uniform(0, 360), scale=R.uniform(0.85, 1.1))


def zaun(P, luecke=()):
    q = spline(P, 3.2)
    for i in range(len(q) - 1):
        if i in luecke:
            continue
        c, d = (q[i] + q[i + 1]) / 2, q[i + 1] - q[i]
        ent(
            "zaun%d" % (i % 2),
            c[0],
            c[1],
            np.degrees(np.arctan2(-d[1], d[0])) + R.uniform(-2, 2),
            scale=np.linalg.norm(d) / 3.2,
        )


def zaeune():
    """Zäune: am Weg entlang, an den Höfen und am Ufer"""
    zaun([(17, 47.5), (9, 44.5), (6.8, 38), (3.6, 32)])
    zaun([(15.5, 22), (18, 12), (18.4, 3)])
    zaun([(-20.5, 24.5), (-28, 25.5), (-36, 24)])
    zaun([(-5.5, -9), (-6.2, -20), (-3.8, -29)])
    zaun([(4.2, -20), (6.0, -29), (7.6, -40), (7.5, -52)], (2,))
    zaun([(-46, 12), (-45, -4), (-36, -7)])
    zaun([(44, 63), (52, 72), (53, 90), (55.5, 108)])
