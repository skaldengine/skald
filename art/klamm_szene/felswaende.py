"""Wände aus Klippenscans, Karstnadeln und das Ende des Tals"""

import numpy as np
from scipy.ndimage import gaussian_filter
from skimage.measure import find_contours

from klamm import FAELLE, POOL, TUERME, boden_y, felder, lade, pfad_x
from .buch import f


def waende(ding):
    """Wände: Schicht um Schicht Klippenscans, jede folgt der Höhenlinie des Geländes und tritt etwas zurück"""
    K = {}
    for m, dreh in [(f"wand{i}", 0) for i in range(11)] + [("wand12", 35)]:
        P = lade(m)[0][::23]
        w = np.radians(dreh)
        c, s = np.cos(w), np.sin(w)
        X = P[:, 0] * c + P[:, 2] * s
        Z = -P[:, 0] * s + P[:, 2] * c
        K[m] = dict(
            P=P,
            dreh=dreh,
            b=np.ptp(np.percentile(X, (4, 96))),
            h=np.percentile(P[:, 1], 94),
            mx=np.median(X),
            vorn=np.percentile(Z, 12),
        )
    q = np.random.default_rng(5)
    GX = np.arange(-52, 52.1, 0.5)
    GZ = np.arange(-72, 122.1, 0.5)
    gx, gz = np.meshgrid(GX, GZ, indexing="ij")
    GY = gaussian_filter(felder(gx, gz)[0], 5)
    anzahl = 0
    vorige = None
    for unten, hoch in ((-2.6, 10.5), (6.0, 9.5), (13.2, 8.5), (19.8, 8.0)):
        for L in find_contours(GY, unten + hoch * 0.42):
            L = np.stack([np.interp(L[:, 0], np.arange(len(GX)), GX), np.interp(L[:, 1], np.arange(len(GZ)), GZ)], 1)
            bogen = np.r_[0, np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))]
            if bogen[-1] < 40:
                continue
            s = q.uniform(0, 5)
            while s < bogen[-1]:
                m = q.choice(list(K), p=np.array([0.10] * 6 + [0.10] * 3 + [0.05, 0.04, 0.01]))
                if m == vorige:
                    continue
                vorige = m
                k = K[m]
                gr = hoch / k["h"] * q.uniform(0.92, 1.22)
                b = k["b"] * gr
                t = min(s + b / 2, bogen[-1])
                x, z = (np.interp(t, bogen, L[:, a]) for a in (0, 1))
                A, B = (
                    np.array([np.interp(np.clip(t + d, 0, bogen[-1]), bogen, L[:, a]) for a in (0, 1)])
                    for d in (-b * 0.36, b * 0.36)
                )
                r_ = B - A
                r_ /= max(np.linalg.norm(r_), 1e-6)
                nn = np.array([r_[1], -r_[0]])
                tief = lambda u: np.interp(
                    x + nn[0] * u, GX, GY[:, int(np.clip((z + nn[1] * u + 72) * 2, 0, len(GZ) - 1))]
                )
                if tief(3.0) > tief(-3.0):
                    nn = -nn
                s += b * q.uniform(0.66, 0.80)
                # vor den Wasserfällen und unter dem Standbild bleibt die Wand frei
                if (
                    any(
                        abs(x - w["x"]) < w["b"] * 0.5 + b * 0.42 and z < w["z"] + 9 and z > w["z"] - 22 for w in FAELLE
                    )
                    or z > 119
                    or z < -70
                ):
                    continue
                # Zwei Stücke zeigen am Weg ihre Kante wie einen Stapel Teller: dort steht gewachsener Fels
                if unten < 0 and x < 0 and (m == "wand6" and abs(z - 2) < 7 or m == "wand2" and abs(z - 17) < 5):
                    m = "wand1" if m == "wand6" else "wand5"
                    gr *= k["h"] / K[m]["h"]
                    k = K[m]
                yaw = np.degrees(np.arctan2(-nn[0], -nn[1])) + q.uniform(-7, 7)
                p = np.array([x, z]) + nn * (k["vorn"] * gr + q.uniform(0.4, 1.3))
                y = unten + q.uniform(-0.7, 0.5)
                # Der Weg bleibt begehbar: zur Not weiter in die Wand
                w = np.radians(yaw + k["dreh"])
                V = k["P"] * gr
                vx, vz = V[:, 0] * np.cos(w) + V[:, 2] * np.sin(w), -V[:, 0] * np.sin(w) + V[:, 2] * np.cos(w)
                for _ in range(24):
                    X, Z = p[0] + vx, p[1] + vz
                    stoert = (
                        (np.abs(X - pfad_x(Z)) < 2.0)
                        & (Z > -25)
                        & (V[:, 1] + y < boden_y([p[0] + nn[0] * 4], [p[1] + nn[1] * 4])[0] + 3.4)
                    )
                    if stoert.sum() < 6:
                        break
                    p -= nn * 0.3
                ding(m, (p[0], y, p[1]), yaw + k["dreh"], gr, q.uniform(-5, 1), q.uniform(-4, 4), tags='["fels"]')
                anzahl += 1
    print("Wandstücke", anzahl)


def vorspruenge(r, wand):
    """Einzelne große Vorsprünge brechen die Schichten auf"""
    wand("namaqualand_cliff_02", -1, -12, 1.75, tief=2.5, dreh=8)
    wand("namaqualand_cliff_02", -1, 58, 2.0, tief=2.5, dreh=4)
    wand("namaqualand_cliff_01", -1, 39, 2.6, tief=2.2, dreh=12)
    wand("rock_face_01", -1, -24, 3.2, y=-1.5, tief=1.5, dreh=20)
    wand("namaqualand_cliff_02", 1, 34, 1.9, tief=2.2, dreh=-8)
    wand("mountainside", 1, 15, 1.5, y=-2, tief=4.5, dreh=8)
    wand("namaqualand_cliff_01", 1, 55, 2.8, tief=2.0, dreh=-5)
    wand("rock_face_01", 1, -22, 3.4, y=-1.5, tief=1.6, dreh=-24)
    for m, s, z, k, y in (
        ("namaqualand_cliff_02", -1, 32, 2.0, 11),
        ("mountainside", -1, 56, 1.6, 10),
        ("namaqualand_cliff_02", 1, 2, 2.1, 11.5),
    ):
        wand(m, s, z, k, y=y, tief=9.5, dreh=r.uniform(-7, 7))


def rueckwand(ding):
    """Rückwand des Kessels"""
    for m, a, d, k, y in (
        ("mountainside", -90, 1.5, 1.7, -2.5),
        ("namaqualand_cliff_01", -128, 2.0, 3.4, -2),
        ("mountainside", -38, 3.5, 1.9, -3),
        ("wand7", -92, 0.8, 0.95, -1.5),
        ("wand3", -89, 2.2, 0.95, 6.2),
        ("wand8", -93, 4.0, 0.9, 13.5),
        ("wand4", -108, 5.0, 1.35, 3.0),
        ("namaqualand_cliff_02", 200, 3.0, 1.7, -2),
        ("namaqualand_cliff_02", -12, 3.0, 1.6, -2),
        ("rock_face_02", -112, 2.5, 5.0, 6),
    ):
        w = np.radians(a)
        R = POOL[2] + d
        x, z = POOL[0] + R * np.cos(w), POOL[1] + R * np.sin(w) / 1.12
        ding(m, (x, y, z), 90 - a, k, tags='["fels"]')


def karstnadeln(r, T):
    """Karstnadeln: Scans in mehreren Ringen um einen bewaldeten Kern"""
    for x, z, R, H in TUERME:
        u = 0.0
        oben = 14 + H
        while u < oben - 8:
            k = R * r.uniform(0.125, 0.155)
            h = 10.2 * k
            ru = R * (1.02 - 0.30 * (u / oben) ** 1.6)
            n = max(int(np.ceil(2 * np.pi * ru / (10 * k * 0.80))), 4)
            a0 = r.uniform(0, 6)
            for i in range(n):
                a = a0 + 2 * np.pi * (i + r.uniform(-0.12, 0.12)) / n
                if (x + np.cos(a) * ru) * x * -1 + (z + np.sin(a) * ru) * z * -1 < -(x * x + z * z) * 1.03 and R < 60:
                    continue  # Rückseite sieht niemand
                y = u + r.uniform(-0.16, 0.10) * h
                ort = [float(x + np.cos(a) * ru * 0.88), float(y), float(z + np.sin(a) * ru * 0.88)]
                yaw = float((-90 - np.degrees(a) + r.uniform(-9, 9)) % 360)
                rot = [yaw, float(r.uniform(-9, -3)), float(r.choice([0, 0, 180]) + r.uniform(-7, 7))]
                T.append(
                    f'[[entity]]\nmodel = "mountainside"\npos = {f(ort)}\nrot = {f(rot)}\n'
                    f"scale = {k * r.uniform(0.95, 1.2):.2f}\ntint = [0.62, 0.70, 0.66, 1.0]\n"
                )
            u += h * 0.80
    streu0 = (
        '[[scatter]]\nmodels = ["jacaranda_tree"]\non = ["gipfel"]\ncount = 2600\nseed = 91\ncenter = [0, -1]\n'
        "radius = [100, 620]\nscale = [0.8, 1.5]\nsink = 0.6\nspacing = 8\nmax_slope = 44\nalign = 0\n"
    )
    T.append(streu0)
    T.append(
        '[[scatter]]\nmodels = ["jacaranda_tree"]\ncount = 420\nseed = 92\ncenter = [0, 20]\nradius = [30, 150]\n'
        "height = [21, 90]\nscale = [0.6, 1.2]\nsink = 0.4\nspacing = 8\nmax_slope = 40\nalign = 0\ntilt = 4\n"
    )


def talende(ding):
    """Talabwärts: hier biegt die Klamm ab, Felsen und Dunst verdecken das Ende"""
    for m, x, y, z, w, k in (
        ("mountainside", -1, -4, 104, 188, 2.0),
        ("namaqualand_cliff_02", 15, -3, 97, 160, 2.2),
        ("coastal_cliff_02", -19, -3, 99, 205, 1.5),
        ("mountainside", 13, 11, 113, 170, 2.0),
        ("mountainside", -15, 12, 114, 195, 1.9),
    ):
        ding(m, (x, y, z), w, k, tags='["fels"]')
