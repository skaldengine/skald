"""Klänge der Arena, alle gerechnet: Schüsse, Schlösser, Einschläge, Schritte auf Blech, Granate.
python art/labor/pvp/klaenge.py"""

import numpy as np

from klang_teile import R, T, ab, band, dazu, klick, knall, platte, rausch, schieb, stoff, zeit
from ton import schreiben


def schuesse():
    for i in range(1, 5):
        r = np.random.RandomState(100 + i)
        x = knall(r, 0.55, 0.0011, (190, 74, 0.050, 0.75), (260, 3800, 0.030, 0.85), (0.11, 0.22, 3400), 1.0, 2.8)
        dazu(x, 0.024, klick(r, 1500, 0.08, 0.010), -21)
        schreiben("pvp_smg_%d" % i, x, spitze=-2.5)
    for i in range(1, 4):
        r = np.random.RandomState(120 + i)
        x = knall(r, 0.7, 0.0013, (170, 62, 0.065, 0.85), (220, 3200, 0.040, 0.9), (0.15, 0.26, 3000), 1.0, 2.9)
        dazu(x, 0.036, klick(r, 1750, 0.09, 0.013), -19)
        schreiben("pvp_pistole_%d" % i, x, spitze=-2)
        r = np.random.RandomState(140 + i)
        x = knall(r, 1.3, 0.0026, (120, 40, 0.120, 1.35), (110, 2300, 0.085, 1.1), (0.30, 0.42, 2200), 0.8, 3.2)
        schreiben("pvp_flinte_%d" % i, x, spitze=-0.8)
        r = np.random.RandomState(160 + i)
        x = knall(r, 1.7, 0.0018, (150, 46, 0.100, 1.15), (160, 4200, 0.060, 1.1), (0.46, 0.42, 2600), 1.35, 3.4)
        schreiben("pvp_gewehr_%d" % i, x, spitze=-0.8)
        # Von weit her: dumpf und lang
        r = np.random.RandomState(180 + i)
        x = band(
            knall(r, 1.2, 0.0030, (110, 52, 0.09, 1.1), (120, 900, 0.09, 1.0), (0.34, 0.6, 900), 0.3, 2.0), None, 1500
        )
        schreiben("pvp_fern_%d" % i, x, spitze=-5)


def schloss():
    """Alles, was an Waffen klappert"""

    def neu(name, sek, saat, *teile, spitze=-9):
        r = np.random.RandomState(saat)
        x = np.zeros(int(sek * R))
        for t, f, db in teile:
            dazu(x, t, f(r), db)
        schreiben(name, x, spitze=spitze)

    dumpf = lambda r: band(klick(r, 640, 0.16, 0.020, 0.5), None, 3200)
    neu(
        "pvp_magazin_raus",
        0.36,
        1,
        (0, lambda r: klick(r, 2300, 0.07, 0.006), -4),
        (0.03, lambda r: schieb(r, 0.14), -9),
        (0.17, lambda r: klick(r, 1100, 0.12, 0.012, 0.4), -12),
    )
    neu(
        "pvp_magazin_rein",
        0.42,
        2,
        (0, lambda r: schieb(r, 0.12), -10),
        (0.11, dumpf, 0),
        (0.118, lambda r: klick(r, 1500, 0.12, 0.014), -3),
        (0.15, lambda r: klick(r, 2600, 0.06, 0.006), -13),
    )
    neu(
        "pvp_durchladen",
        0.46,
        3,
        (0, lambda r: schieb(r, 0.09, 1100, 6500), -8),
        (0.085, lambda r: klick(r, 1250, 0.10, 0.011), -4),
        (0.21, lambda r: schieb(r, 0.05, 1500, 8000), -9),
        (0.255, lambda r: klick(r, 980, 0.16, 0.018), 0),
        (0.257, dumpf, -5),
    )
    neu(
        "pvp_schlitten",
        0.34,
        4,
        (0, lambda r: schieb(r, 0.06, 1600, 8000), -10),
        (0.10, lambda r: klick(r, 1700, 0.12, 0.014), 0),
        (0.103, dumpf, -9),
    )
    for i in (1, 2, 3):
        neu(
            "pvp_pumpe_%d" % i,
            0.50,
            10 + i,
            (0, lambda r: schieb(r, 0.11, 700, 5200), -8),
            (0.10, lambda r: klick(r, 760, 0.14, 0.018), -2),
            (0.102, dumpf, -3),
            (0.21, lambda r: schieb(r, 0.09, 800, 5600), -9),
            (0.295, lambda r: klick(r, 900, 0.16, 0.020), 0),
            (0.297, dumpf, -2),
        )
        neu(
            "pvp_patrone_rein_%d" % i,
            0.30,
            20 + i,
            (0, lambda r: schieb(r, 0.10, 900, 4200), -11),
            (0.095, lambda r: klick(r, 1350, 0.10, 0.012), 0),
            (0.10, dumpf, -7),
        )
        neu(
            "pvp_huelse_%d" % i,
            0.55,
            30 + i,
            *[
                (t + 0.012 * i * k, lambda r, k=k: platte(r, 3300 + 420 * i, 0.16, 7, 0.6, 0.035) * 0.4, -k * 5)
                for k, t in enumerate((0, 0.13, 0.22, 0.27))
            ],
            spitze=-20,
        )
        neu(
            "pvp_leder_%d" % i,
            0.42,
            40 + i,
            (0, lambda r: stoff(r, 0.38, 2600), -3),
            (0.12, lambda r: klick(r, 1400, 0.09, 0.012, 0.4), -13),
            (0.2, lambda r: klick(r, 2100, 0.07, 0.008, 0.4), -17),
            spitze=-15,
        )
        neu(
            "pvp_cloth_%d" % i,
            0.75,
            50 + i,
            (0, lambda r: stoff(r, 0.32, 5200), 0),
            (0.33, lambda r: stoff(r, 0.38, 4200), -3),
            spitze=-14,
        )
    neu(
        "pvp_riegel_auf",
        0.42,
        5,
        (0, lambda r: klick(r, 1300, 0.10, 0.013), -3),
        (0.07, lambda r: schieb(r, 0.15, 900, 6000), -7),
        (0.215, lambda r: klick(r, 860, 0.14, 0.020), -1),
    )
    neu(
        "pvp_riegel_zu",
        0.44,
        6,
        (0, lambda r: schieb(r, 0.15, 900, 6000), -8),
        (0.15, lambda r: klick(r, 1020, 0.13, 0.016), -2),
        (0.24, lambda r: klick(r, 1500, 0.12, 0.014), 0),
        (0.242, dumpf, -6),
    )
    neu(
        "pvp_ladestreifen",
        0.55,
        7,
        (0, lambda r: klick(r, 1900, 0.08, 0.008), -8),
        *[(0.09 + 0.055 * k, lambda r: klick(r, 2100, 0.07, 0.007), -7) for k in range(5)],
        (0.05, lambda r: schieb(r, 0.34, 1200, 6500, 40), -10),
        (0.42, dumpf, -3),
    )
    neu("pvp_leer", 0.14, 8, (0, lambda r: klick(r, 2700, 0.09, 0.006), 0), spitze=-12)


def einschlaege():
    for i in range(1, 6):
        r = np.random.RandomState(300 + i)
        # Stein: trockener Schlag, dann rieselt es
        x = np.zeros(int(0.6 * R))
        dazu(x, 0, band(rausch(r, 0.12), 500, 9000) * ab(int(0.12 * R), 0.007, 0.0001), -4)
        dazu(x, 0, band(rausch(r, 0.2), 120, 700) * ab(int(0.2 * R), 0.022), -3)
        for _ in range(26):
            dazu(
                x,
                0.02 + r.exponential(0.11),
                band(rausch(r, 0.02), 1800, 9000) * ab(int(0.02 * R), 0.0018),
                r.uniform(-34, -18),
            )
        schreiben("pvp_treffer_stein_%d" % i, x, spitze=-6)
        # Blech: heller Schlag und Nachklang des ganzen Stücks
        x = np.zeros(int(0.9 * R))
        m = platte(r, r.uniform(310, 560), 0.85, 22, 0.86, 0.17, 0.12)
        dazu(x, 0, m / np.abs(m).max(), -5)
        dazu(x, 0, klick(r, 2600, 0.1, 0.010), -1)
        schreiben("pvp_treffer_metall_%d" % i, x, spitze=-6)
        # Holz: dumpf, splittert
        x = np.zeros(int(0.4 * R))
        h = platte(r, r.uniform(170, 260), 0.3, 9, 0.72, 0.028, 0.15)
        dazu(x, 0, h / np.abs(h).max(), -2)
        dazu(x, 0, band(rausch(r, 0.1), 700, 6000) * ab(int(0.1 * R), 0.006, 0.0001), -6)
        for _ in range(7):
            dazu(x, 0.008 + r.exponential(0.03), klick(r, 1500, 0.03, 0.003), r.uniform(-28, -14))
        schreiben("pvp_treffer_holz_%d" % i, x, spitze=-7)
        # Körper: nass und kurz
        x = np.zeros(int(0.25 * R))
        dazu(x, 0, band(rausch(r, 0.2), 90, 520) * ab(int(0.2 * R), 0.024, 0.0008), 0)
        dazu(x, 0.002, band(rausch(r, 0.1), 700, 3200) * ab(int(0.1 * R), 0.012, 0.0006), -7)
        schreiben("pvp_treffer_koerper_%d" % i, x, spitze=-6)
        # Querschläger: ein Ton, der fällt und dabei flattert
        if i <= 4:
            t = zeit(0.75)
            f = (
                r.uniform(2600, 4200)
                * np.exp(-t * r.uniform(1.1, 2.0))
                * (1 + 0.02 * np.sin(T * r.uniform(28, 55) * t))
            )
            x = np.sin(T * np.cumsum(f) / R) * np.exp(-t / 0.17) * (1 - np.exp(-t / 0.01))
            x += band(rausch(r, 0.75), 1500, 6000) * np.exp(-t / 0.06) * 0.15
            schreiben("pvp_querschlaeger_%d" % i, x, spitze=-15)


def rest():
    for i in range(1, 4):
        r = np.random.RandomState(400 + i)
        t = zeit(2.6)
        x = knall(r, 2.6, 0.0060, (95, 27, 0.30, 2.0), (60, 1500, 0.20, 1.5), (0.75, 0.8, 1300), 0.7, 3.6)
        for _ in range(60):
            dazu(
                x,
                0.15 + r.exponential(0.5),
                band(rausch(r, 0.03), 900, 6500) * ab(int(0.03 * R), 0.003),
                r.uniform(-40, -22),
            )
        schreiben("pvp_blast_%d" % i, x * np.clip((2.6 - t) / 0.4, 0, 1), spitze=-0.3)
        r = np.random.RandomState(420 + i)
        # Hieb durch die Luft: Rauschen, dessen Höhe steigt und fällt
        t = zeit(0.32)
        x = rausch(r, 0.32)
        a = np.exp(-(((t - 0.13) / 0.055) ** 2))
        x = band(x, 350, 1500) * a + band(x, 1500, 5200) * a**2.4 * 0.9
        schreiben("pvp_hieb_%d" % i, x, spitze=-14)
        x = np.zeros(int(0.32 * R))
        dazu(x, 0, band(rausch(r, 0.2), 110, 700) * ab(int(0.2 * R), 0.030, 0.0008), 0)
        dazu(x, 0, band(rausch(r, 0.16), 1500, 7000) * ab(int(0.16 * R), 0.022, 0.003), -8)
        schreiben("pvp_schnitt_%d" % i, x, spitze=-6)
        for n, f, tau, nach in (("stein", 1250, 0.012, 500), ("metall", 520, 0.10, 300)):
            x = np.zeros(int(0.5 * R))
            p = platte(r, f * r.uniform(0.92, 1.08), 0.45, 12, 0.74, tau)
            dazu(x, 0, p / np.abs(p).max(), -3)
            dazu(x, 0, band(rausch(r, 0.1), nach, 4000) * ab(int(0.1 * R), 0.008), -6)
            schreiben("pvp_granate_%s_%d" % (n, i), x, spitze=-9)
        r = np.random.RandomState(440 + i)
        x = np.zeros(int(0.7 * R))
        n = band(rausch(r, 0.6), 200, 4200) * ab(int(0.6 * R), 0.17, 0.02)
        dazu(x, 0, n / np.abs(n).max(), 0)
        dazu(x, 0, stoff(r, 0.3), -8)
        schreiben("pvp_satz_%d" % i, x, spitze=-13)
    # Schritte auf Gitter und Blech
    for i in range(1, 7):
        r = np.random.RandomState(460 + i)
        x = np.zeros(int(0.42 * R))
        for t, d in ((0, 0), (0.055 + r.uniform(0, 0.02), -5)):
            p = platte(r, r.uniform(150, 215), 0.32, 18, 0.80, 0.060, 0.12)
            dazu(x, t, band(p / np.abs(p).max(), None, 3600), d)
            dazu(x, t, band(rausch(r, 0.06), 300, 3000) * ab(int(0.06 * R), 0.007), d - 9)
        schreiben("pvp_schritt_blech_%d" % i, x, rms=-23)
    # Lampe an, Zone gewonnen, Treffer gemeldet
    t = zeit(1.2)
    x = sum(
        np.sin(T * f * t) * np.exp(-t / d) * a for f, d, a in ((392, 0.5, 1), (587.3, 0.42, 0.7), (1174.7, 0.2, 0.25))
    )
    schreiben("ui_pvp_zone", x * (1 - np.exp(-t / 0.012)) * np.clip((1.2 - t) / 0.3, 0, 1), spitze=-14)
    x = sum(
        np.sin(T * f * t) * np.exp(-t / d) * a for f, d, a in ((293.7, 0.5, 1), (233.1, 0.55, 0.8), (466.2, 0.2, 0.2))
    )
    schreiben("ui_pvp_verloren", x * (1 - np.exp(-t / 0.012)) * np.clip((1.2 - t) / 0.3, 0, 1), spitze=-14)
    t = zeit(0.08)
    schreiben("ui_pvp_treffer", (np.sin(T * 2350 * t) + 0.5 * np.sin(T * 3520 * t)) * np.exp(-t / 0.011), spitze=-15)
    # Die Ladung zählt: ein billiger Summer in einem Blechkasten
    t = zeit(0.16)
    x = np.sign(np.sin(T * 1980 * t)) * 0.4 + np.sin(T * 1980 * t) + 0.35 * np.sin(T * 5950 * t)
    x = band(x * np.clip(t / 0.002, 0, 1) * np.clip((0.085 - t) / 0.02, 0, 1), 700, 9000)
    schreiben("pvp_piep", x, spitze=-9)
    t = zeit(0.3)
    x = np.sin(T * 1560 * t) * np.exp(-t / 0.05) + 0.6 * np.sin(T * 2340 * t) * np.exp(-t / 0.035)
    schreiben("ui_pvp_toter", x, spitze=-12)


if __name__ == "__main__":
    schuesse()
    schloss()
    einschlaege()
    rest()
