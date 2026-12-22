"""Figuren und Galerien auf den Rängen"""

import numpy as np

from hoehle_form import SAEULEN
from .buch import KALT, WARM, by, gier, richte, strahl


def figuren(ding, licht):
    """Wächter an den Füßen der großen Säulen, Heilige in den Seiten"""

    for x, z, g in ((-19.5, -27.5, 15), (20, -27, 15)):
        ding("hoehle_fluegelwesen", (x, by(x, z) - 0.4, z), richte(x, z, 0, -4), g, tags=["waechter"])
    for x, z, g in ((-35.5, -6, 15.0), (36.5, -6, 15.5)):
        ding("hoehle_buddha_ganz", (x, by(x, z) - 0.6, z), richte(x, z, 0, 0), g, tags=["heiliger"])
        v = np.array([-x, 0, -z]) / np.hypot(x, z)
        # Glut zu Füßen, das Gesicht im kalten Gegenlicht
        licht(np.array([x, 2.2, z]) + v * 6.5, WARM, 60, 0.8, 30, 0.06)
        licht(np.array([x, 27.0, z]) + v * 10 + np.array([0, 0, 5]), KALT, 130, 1.5, 24)
    ding(
        "hoehle_kopf_gefallen", (-16.4, 0.95, -18.2), richte(-16.4, -18.2, -3, 6) + 4, 3.1, 18, 52, name="kopf_gefallen"
    )
    for x, z in ((-15.2, -25.5), (16.6, -23.6), (-27, 10.6)):
        licht((x * 0.93, 9, z * 0.93), KALT, 26, 0.8, 20)


def galerien(r, ding, licht):
    """Galerien auf den Rängen: Pfeiler, Gebälk, dahinter Lampen und Figuren"""
    lampen = []

    def galerie(h, w0, w1, jx=6.0):
        w = w0
        vor = None
        while w < w1:
            a = np.radians(w)
            d = np.array([np.cos(a), 0, np.sin(a)])
            o = np.array([0, h - 1.3, -4.0])
            kante = strahl(o + d * 8, d)[2][0] + 8
            o2 = np.array([0, h + 2.2, -4.0])
            wand = strahl(o2 + d * 8, d)[2][0] + 8
            if wand - kante > 1.8:
                rr = kante + 0.5
            else:
                rr = wand - 1.6
            rr = rr if vor is None else vor + np.clip(rr - vor, -1.1, 1.1)
            vor = rr
            q = np.array([0, 0, -4.0]) + d * rr
            schritt = np.degrees(jx / rr)
            if (abs(q[0]) < 11 and q[2] < 0) or any(np.hypot(q[0] - x, q[2] - z) < R + 3.5 for x, z, R in SAEULEN):
                w += schritt
                vor = None
                continue
            y = strahl(q + np.array([0, h + 3.0, 0]) - d * 0.2, (0, -1, 0))[0][0][1]
            y = np.clip(y, h - 0.7, h + 1.6) if h > 3 else by(q[0], q[2]) - 0.1
            yaw = gier(-d)
            quer = np.array([-d[2], 0, d[0]])
            if r.random() < 0.90:
                for e in (-0.5, 0.5):
                    if r.random() < 0.93:
                        ding(
                            "hoehle_saeule",
                            q + quer * e * (jx - 1.0) + [0, y - 0.35, 0],
                            yaw + r.normal(0, 1.5),
                            (1.0, 0.86, 1.0),
                            r.normal(0, 0.8),
                            r.normal(0, 0.8),
                        )
                if r.random() < 0.85:
                    ding(
                        "hoehle_gebaelk", q + [0, y + 5.6, 0], yaw, (1.04, 1.0, 1.0), r.normal(0, 0.6), r.normal(0, 0.7)
                    )
                if h > 3 and r.random() < 0.8:
                    ding("hoehle_bruestung", q - d * 0.55 + [0, y - 0.3, 0], yaw, (1.45, 0.9, 1))
            m = r.random()
            hin = q + d * min(1.9, max(wand - rr - 0.4, 0.9))
            if m < 0.30:
                ding("hoehle_paradies", hin + [0, y + 1.0, 0], yaw, 1.5)
                ding("hoehle_rahmen", hin + [0, y + 1.0, 0], yaw, 1.5)
            elif m < 0.52:
                ding("hoehle_versammlung", hin + [0, y + 1.3, 0], yaw, 1.55)
                ding("hoehle_rahmen", hin + [0, y + 1.3, 0], yaw, (1.55, 1.17, 1.4))
            elif m < 0.82:
                ding(
                    "hoehle_buddha_ganz" if r.random() < 0.6 else "hoehle_buddha",
                    hin + [0, y - 0.1, 0],
                    yaw,
                    r.uniform(2.1, 2.8),
                )
            else:
                ding("hoehle_fluegelwesen", hin + [0, y - 0.1, 0], yaw, r.uniform(3.0, 3.8))
            for _ in range(r.integers(1, 3)):
                e = r.uniform(-2, 2)
                ding(
                    f"hoehle_lampen{r.integers(0, 2)}",
                    q + quer * e + d * r.uniform(0.1, 0.8) + [0, y + 0.02, 0],
                    yaw + r.normal(0, 8),
                    r.uniform(1.6, 2.3),
                    glow=1,
                    tags=["lampen"],
                    rt=False,
                )
            lampen.append((q + d * 0.6 + [0, y + 1.1, 0], h))
            w += schritt

    for h, a, b in (
        (1.6, -38, -8),
        (1.6, 188, 218),
        (1.6, 22, 62),
        (1.6, 118, 160),
        (8.3, -62, 60),
        (8.3, 120, 242),
        (17.3, -48, 50),
        (17.3, 130, 228),
    ):
        galerie(h, a, b)
    # Jede zweite Lampengruppe bekommt ein echtes Licht, die übrigen leuchten nur selbst
    for i, (p, h) in enumerate(lampen):
        if i % 3 == 0:
            licht(p, WARM, 9 if h < 3 else 13, 0.5, 13, 0.08)
    print("Galerien", len(lampen))
