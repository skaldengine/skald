"""Kleine Dinge: Boote, Eiszapfen, Efeu, Besen, Stroh, Schafe"""

import numpy as np
from plan import EIS_Y, HAEUSER

from .gelaende import RU, hoehe, u_
from .lage import GR, bx, bz, dreh, nach, tx, tz
from .schreiber import ent, frei, titel


def am_ufer():
    """Boote, Fischgestell, Schlitten, Hackklötze"""
    frei("boot", 18.6, EIS_Y - 0.05, -7.6, [64, 0, 5], snow=0.5, name="boot")
    frei("boot", 29.2, EIS_Y - 0.08, 38.5, [-30, 0, -6], snow=0.6)
    ent("fischgestell", 14.4, -7.6, 74, snow=0.4)
    ent("schlitten", 6.4, 1.6, 205, snow=0.4)
    ent("schlitten", -19.5, 11.6, 78, snow=0.45)
    ent("stumpf", -8.0, -13.6, 40, snow=0.6)
    ent("stumpf", 12.8, 20.2, 210, snow=0.6)


TRA = {
    "haus0": [(3.62, 2.16, 4.4), (-3.62, 2.16, 4.4)],
    "haus1": [(3.08, 1.86, 3.0), (-3.08, 1.86, 3.0)],
    "haus2": [(5.68, 2.42, 3.3), (-4.38, 2.52, 5.6)],
}


def an_haeusern():
    """Eiszapfen, Efeu, Besen, Stroh und Schafe"""
    titel("Häuser: Eiszapfen, Leitern, Efeu, Kram")
    for i, (m, x, z, a) in enumerate(HAEUSER):
        L, WW, H_, t = GR[m]
        y0 = hoehe(x, z) + 0.10
        for lz, ly, half in TRA[m]:
            for lx in np.arange(-half + 1.1, half, 2.35):
                if RU.rand() < 0.78:
                    dx, dz = dreh(lx + u_(-0.1, 0.1), lz, a)
                    frei(
                        "traufe%d" % RU.randint(2),
                        x + dx,
                        y0 + ly + 0.03,
                        z + dz,
                        a + 180 * RU.randint(2),
                        scale=u_(0.7, 1.1),
                    )
        s = RU.choice([-1, 1])
        dx, dz = dreh(s * (L / 2 + 0.12), u_(-0.25, 0.1) * WW, a)
        frei(
            "efeu%d" % RU.choice([0, 2]),
            x + dx,
            y0 - 0.1,
            z + dz,
            a + 90 * s,
            scale=u_(0.75, 0.95),
            snow=0.8,
            wind=True,
        )
        dx, dz = dreh(-np.sign(t or 1) * L * 0.30, WW / 2 + 0.02, a)
        ent("besen", x + dx, z + dz, a, snow=0.3) if i % 2 == 0 and m != "haus2" else None
        dx, dz = dreh(u_(-0.3, 0.3) * L, -WW / 2 - 1.5, a)
        ent("zeug", x + dx, z + dz, u_(0, 360), y=-0.07, snow=0.5) if i % 3 != 1 else None
        dx, dz = dreh((t or 0) + u_(-0.6, 0.6), WW / 2 + 2.0 + (1.6 if m == "haus2" else 0), a)
        ent("stroh0", x + dx, z + dz, u_(0, 360), scale=u_(0.6, 1.0), rt=False, snow=0.1)
    for x, z, a in ((-9.6, 6.3, 20), (4.3, 2.3, 190), (-1.0, 15.8, 80)):
        ent("zeug", x, z, a, y=-0.07, snow=0.4)
    for x, z in ((-11.8, 5.4), (-10.6, 2.5), (1.4, 2.9), (2.9, 0.6), (-7.4, 15.4), (6.0, -3.2), (13.4, 6.2)):
        ent("stroh0", x, z, u_(0, 360), scale=u_(0.7, 1.15), rt=False, snow=0.1)
    for i, (x, z, a) in enumerate(
        (
            (12.6, 5.0, 30),
            (14.2, 6.6, 200),
            (13.0, 8.0, 110),
            (15.0, 4.4, 290),
            (11.9, 6.6, 160),
            (-33.5, -9.5, 40),
            (-35.2, -8.2, 200),
        )
    ):
        ent("schaf%d" % (i % 2), x, z, a, y=-0.05, scale=u_(0.9, 1.08), snow=0.35, name="schaf_%d" % i)


def efeu():
    """Efeu an Turm und Brücke"""
    titel("Bewuchs an Turm und Brücke")
    for i, g in enumerate((10, 62, 118, 170, 205, 262, 318)):
        g = np.radians(g)
        frei(
            "efeu%d" % (i % 3),
            tx + 3.48 * np.cos(g),
            hoehe(tx, tz) - 0.4,
            tz + 3.48 * np.sin(g),
            nach(np.cos(g), np.sin(g)),
            scale=u_(1.2, 1.9),
            snow=0.8,
            wind=True,
        )
    for sx, sz, m, k in (
        (-8.4, 1, 2, 1.0),
        (8.0, 1, 0, 0.9),
        (-7.6, -1, 0, 1.0),
        (8.8, -1, 2, 1.1),
        (-5.6, 1, 2, 0.8),
        (5.4, -1, 2, 0.8),
    ):
        frei("efeu%d" % m, bx + sx, EIS_Y - 0.1, bz + sz * 2.42, 0 if sz > 0 else 180, scale=k, snow=0.7, wind=True)
