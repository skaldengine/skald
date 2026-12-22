"""Klippen, Wurzeln und Eis: Burgfelsen, Turmfelsen, Hänge, Ufer und Schlucht"""

import numpy as np
from plan import BRUECKE, EIS_Y, FLUSS_B, TURM, fluss_x

from .gelaende import RU, hoehe, u_
from .lage import ax, az, nach, tx, tz
from .schreiber import frei, titel


def burgfelsen():
    """Zwei Kränze aus Klippen, dazwischen gefrorene Wasserfälle"""
    titel("Burgfelsen: Klippen in zwei Kränzen, dazwischen gefrorene Wasserfälle")
    for ring, (rr, sc, n) in enumerate(((43.5, 2.7, 15), (36.0, 1.75, 17))):
        for i in range(n):
            g = np.radians(360 * (i + 0.5 * ring) / n + u_(-6, 6))
            r = rr + u_(-1.6, 1.6)
            x, z = ax + r * np.cos(g), az + r * np.sin(g)
            if z < -196 or abs(x - fluss_x(z)) < 8:
                continue
            k = sc * u_(0.8, 1.2)
            frei(
                "klippe%d" % (i % 3),
                x - 2.2 * np.cos(g),
                hoehe(x, z) - 1.5 * k,
                z - 2.2 * np.sin(g),
                [nach(np.cos(g), np.sin(g)) + u_(-22, 22), u_(-7, 3), u_(-6, 6)],
                scale=k,
                snow=0.95,
                paint={"klippe": "klippe_gross"},
            )
    for g, k in ((74, 2.5), (112, 1.9), (22, 2.2)):
        g = np.radians(g)
        r = 40.5
        x, z = ax + r * np.cos(g), az + r * np.sin(g)
        frei(
            "eisfall",
            x,
            hoehe(x + 4 * np.cos(g), z + 4 * np.sin(g)) - 0.6,
            z,
            nach(np.cos(g), np.sin(g)),
            scale=k,
            snow=0.6,
        )


def haenge():
    """Klippen um den Turm und an den Hängen des Tals"""
    titel("Turmfelsen und Hänge")
    for i in range(9):
        g = np.radians(40 * i + u_(-9, 9))
        r = TURM[3] + u_(3.2, 5.4)
        x, z = tx + r * np.cos(g), tz + r * np.sin(g)
        k = u_(0.75, 1.25)
        frei(
            "klippe%d" % ((i + 1) % 3),
            x,
            hoehe(x, z) - 0.7 * k - 1.2,
            z,
            [nach(np.cos(g), np.sin(g)) + u_(-25, 25), u_(-6, 4), u_(-6, 6)],
            scale=k,
            snow=0.95,
        )
    for x, z, g, k in (
        (-62, 8, 80, 1.7),
        (-66, -14, 95, 2.1),
        (-58, -36, 70, 1.6),
        (-64, 66, 110, 1.8),
        (62, -6, -88, 1.7),
        (66, -30, -80, 2.2),
        (60, 24, -100, 1.5),
        (58, -58, -70, 1.9),
        (-46, -62, 60, 1.6),
        (-38, -80, 60, 1.5),
        (74, 40, -90, 2.1),
        (-78, 100, 95, 2.4),
        (-60, 130, 100, 1.9),
        (84, 120, -95, 2.3),
    ):
        for j in range(2):
            frei(
                "klippe%d" % RU.randint(3),
                x + u_(-4, 4),
                hoehe(x, z) - 1.6 * k - j,
                z + u_(-8, 8),
                [g + u_(-25, 25), u_(-8, 2), u_(-6, 6)],
                scale=k * u_(0.7, 1.15),
                snow=0.95,
            )


def ufer():
    """Fels, Wurzeln und Schilf am Fluss"""
    titel("Ufer: Fels, Wurzeln, Schilf")
    for z in np.arange(-92, 146, 4.6):
        for s in (-1, 1):
            zz = z + u_(-1.6, 1.6)
            if abs(zz - BRUECKE[1]) < 6.5 or (s < 0 and -9 < zz < 1):
                continue
            b = FLUSS_B + 2.6
            x = float(fluss_x(zz)) + s * b
            g = nach(-s, 0) + u_(-14, 14)
            q = RU.rand()
            if q < 0.46:
                k = u_(0.28, 0.52)
                frei(
                    "klippe%d" % RU.randint(3),
                    x + s * u_(-0.2, 0.7),
                    EIS_Y - 0.15 - 0.3 * k,
                    zz,
                    [g, u_(-8, 4), u_(-8, 8)],
                    scale=k,
                    snow=1,
                )
            if q > 0.30:
                xo = float(fluss_x(zz)) + s * (FLUSS_B + 2.5)
                frei(
                    "wurzel%d" % RU.randint(2),
                    xo - s * 0.1,
                    hoehe(xo + s * 1.1, zz) - 0.10,
                    zz + u_(-1, 1),
                    g,
                    scale=u_(0.75, 1.15),
                    snow=0.6,
                    wind=True,
                )
            for _ in range(RU.poisson(1.5)):
                xs = float(fluss_x(zz)) + s * u_(FLUSS_B - 0.9, FLUSS_B + 0.8)
                frei(
                    "schilf%d" % RU.randint(2),
                    xs,
                    hoehe(xs, zz) - 0.05,
                    zz + u_(-2, 2),
                    u_(0, 360),
                    scale=u_(0.75, 1.25),
                    snow=0.4,
                    wind=True,
                )


def schlucht():
    """Schlucht am Tempel: hohe Wände mit Klippen und Eis, hinten versperrt ein gefrorener Fall den Fluss"""
    for z in np.arange(-154, -58, 5.2):
        for s in (-1, 1):
            zz = z + u_(-1.8, 1.8)
            xf = float(fluss_x(zz))
            oben = hoehe(xf + s * 9.4, zz)
            q = RU.rand()
            if q < 0.72:
                j = RU.randint(3)
                k = (oben - EIS_Y + 0.4) / (7.1, 9.3, 4.7)[j] * u_(0.55, 0.95)
                frei(
                    "klippe%d" % j,
                    xf + s * u_(7.9, 8.8),
                    EIS_Y - 0.4,
                    zz,
                    [nach(-s, 0) + u_(-16, 16), u_(-6, 3), u_(-6, 6)],
                    scale=k,
                    snow=1,
                )
            elif oben > 4:
                k = (oben - EIS_Y) / 9.0
                frei("eisfall", xf + s * 7.6, EIS_Y - 0.1, zz, nach(-s, 0) + u_(-8, 8), scale=k, snow=0.7)
    xf = float(fluss_x(-158))
    frei("eisfall", xf - 3, EIS_Y - 0.4, -157, 4, scale=2.0, snow=0.8)
    frei("eisfall", xf + 4.5, EIS_Y - 0.4, -159, -8, scale=2.1, snow=0.8)
    for x, z, k in ((xf - 9, -158, 2.0), (xf + 10, -159, 2.1), (xf - 2, -163, 2.3), (xf + 5, -164, 2.2)):
        frei("klippe%d" % RU.randint(3), x, EIS_Y - 1.5, z, u_(-15, 15), scale=k, snow=1)
