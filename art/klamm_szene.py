"""Szene der Klamm: Felswände, Wasser, Bewuchs. -> games/klamm/scenes/klamm.toml.  python art/klamm.py szene"""

import numpy as np
from klamm import *


def f(v):
    return (
        "["
        + ", ".join(f"{a:.3f}".rstrip("0").rstrip(".") if isinstance(a, (float, np.floating)) else str(a) for a in v)
        + "]"
    )


def szene():
    r = np.random.default_rng(7)
    T = []
    geschnitten = {}

    def frei(model, pos, yaw, scale, nick, roll):
        """Ragt ein Klippenscan in den Grottengang, kommt eine Fassung mit Loch zum Einsatz"""
        if pos[2] > -30 or pos[2] < -72 or not -40 < pos[0] < 14:
            return model
        P, N, U, C, Tr, M, mats = lade(model)
        a, b, c = np.radians([yaw, nick, roll])
        Ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
        Rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
        Rz = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
        mi = P[Tr].mean(1) * scale @ (Ry @ Rx @ Rz).T + np.array(pos, float)
        d, y = ufer(mi[:, 0], mi[:, 2])
        weit = 1 + 0.45 * ss(-51, -57, mi[:, 2])
        weg = (mi[:, 2] < MUND + 0.6) & (d < 1.75 * weit) & (mi[:, 1] > y - 0.6) & (mi[:, 1] < y + 3.5 * weit)
        if not weg.any():
            return model
        name = f"loch{len(geschnitten)}"
        geschnitten[name] = model
        teile = []
        for j, mat in enumerate(mats):
            t = Tr[(M == j) & ~weg]
            if len(t):
                v, i = np.unique(t, return_inverse=True)
                teile.append(Part(mat, P[v], N[v], i.reshape(-1, 3), U[v], C[v]))
        write(SPIEL + f"models/{name}.skraw", teile)
        print(name, model, int(weg.sum()), flush=True)
        return name

    def ding(model, pos, yaw=0.0, scale=1.0, nick=0.0, roll=0.0, **k):
        if "fels" in k.get("tags", ""):
            model = frei(model, pos, yaw, scale, nick, roll)
            # Wo der Spieler hinkommt, halten die Felsen Kamera und Funken auf
            if abs(pos[0]) < 34 and -72 < pos[2] < 96:
                k = dict(k, collider='{ shape = "mesh" }')
        T.append(
            '[[entity]]\nmodel = "%s"\npos = %s\nrot = %s\nscale = %.3f\n'
            % (model, f([float(a) for a in pos]), f([float(yaw) % 360, float(nick), float(roll)]), scale)
            + "".join(f"{a} = {b}\n" for a, b in k.items())
        )

    by = lambda x, z: float(boden_y([x], [z])[0])

    def ding_block(x, z, k):
        return float(ufer(x, z)[0]) < 1.25 + 0.95 * k and z < -18

    def wand(model, seite, z, scale, y=-1.2, tief=1.5, dreh=0.0, **k):
        """An die Talwand stellen. Die Scans blicken nach −z"""
        x0 = float(fluss_x(z))
        xs = x0 + seite * np.arange(4, 30, 0.1)
        x = xs[np.argmax(abstand(xs, np.full_like(xs, z))[0] > tief)]
        ding(model, (x, float(spiegel(z)) + y, z), (270 if seite < 0 else 90) + dreh, scale, tags='["fels"]', **k)

    FELS = 'tags = ["fels"]'
    # ---------------- Wände: Schicht um Schicht Klippenscans, jede folgt der Höhenlinie des Geländes und tritt etwas
    # zurück
    from skimage.measure import find_contours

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
    # Einzelne große Vorsprünge brechen die Schichten auf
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
    # Rückwand des Kessels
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
    # ---------------- Karstnadeln: Scans in mehreren Ringen um einen bewaldeten Kern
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
    # ---------------- Talabwärts: hier biegt die Klamm ab, Felsen und Dunst verdecken das Ende
    for m, x, y, z, w, k in (
        ("mountainside", -1, -4, 104, 188, 2.0),
        ("namaqualand_cliff_02", 15, -3, 97, 160, 2.2),
        ("coastal_cliff_02", -19, -3, 99, 205, 1.5),
        ("mountainside", 13, 11, 113, 170, 2.0),
        ("mountainside", -15, 12, 114, 195, 1.9),
    ):
        ding(m, (x, y, z), w, k, tags='["fels"]')
    # ---------------- Statue
    ding("gothic_statue", (STATUE[0], -0.55, STATUE[1]), 180, 8.9, name='"statue"', tags='["statue"]')
    # Feuerschalen links und rechts: warmes Licht auf der Schattenseite
    for sx, sz in ((-5.0, 4.6), (3.9, 4.9)):
        x, z = STATUE[0] + sx, STATUE[1] + sz
        ding("rock_moss_set_01_rock04", (x, -1.62, z), 40 * sx, 1.5, tags='["block"]')
        ding("schale", (x, 0.16, z), 30 * sx, 1.45, glow=1, fire="{ pos = [0, 1.2, 0], scale = 2.0, power = 24 }")
    # ---------------- Blöcke im und am Wasser
    M1 = [f"rock_moss_set_01_rock0{i}" for i in range(1, 7)]
    M2 = [f"rock_moss_set_02_rock{i:02}" for i in range(7, 14)]
    for _ in range(46):
        z = r.uniform(-21, 72)
        s = r.choice([-1, 1])
        q = breite(z) / 2 + r.normal(0.2, 1.0)
        x = float(fluss_x(z)) + s * q
        if abs(x - float(pfad_x(z))) < 2.2 or (x < float(pfad_x(z)) and r.random() < 0.5):
            continue
        k = r.uniform(0.45, 1.0) if r.random() < 0.75 else r.uniform(1.1, 1.8)
        ding(
            r.choice(M1 + M2),
            (x, by(x, z) - 0.28 * k, z),
            r.uniform(0, 360),
            k,
            r.uniform(-12, 12),
            r.uniform(-12, 12),
            tags='["block"]',
            collider='{ shape = "sphere", size = [0.8] }',
        )
    for z in (-19.5, -18.6, -17.6, 4.0, 5.2, 6.0, 32.0, 33.5, 34.6, 66, 68):
        for _ in range(5):
            x = float(fluss_x(z)) + r.uniform(-0.55, 0.55) * breite(z)
            k = r.uniform(0.3, 0.8)
            ding(
                r.choice(M1 + M2),
                (x, by(x, z) - 0.1 * k, z + r.uniform(-0.7, 0.7)),
                r.uniform(0, 360),
                k,
                r.uniform(-14, 14),
                r.uniform(-14, 14),
                tags='["block"]',
            )
    # Schwellen: eine Reihe Steine bricht jede Stufe, das Wasser fällt dazwischen durch
    q = np.random.default_rng(23)
    for z0 in (-19.2, 4.2, 32.4, 65.6):
        for u in np.arange(-0.62, 0.63, 0.115):
            if q.random() < 0.22:
                continue
            z = z0 + q.uniform(-0.55, 0.7)
            x = float(fluss_x(z)) + (u + q.uniform(-0.03, 0.03)) * breite(z)
            k = q.uniform(0.42, 0.95)
            ding(
                q.choice(M1 + M2),
                (x, float(spiegel(z0 - 0.8)) - q.uniform(0.05, 0.42) * k - 0.12, z),
                q.uniform(0, 360),
                k,
                q.uniform(-14, 14),
                q.uniform(-14, 14),
                tags='["block"]',
            )
    for _ in range(34):
        a = r.uniform(-np.pi, 0)
        R = POOL[2] - r.uniform(-1, 5)
        x, z = POOL[0] + R * np.cos(a), POOL[1] + R * np.sin(a) / 1.12
        k = r.uniform(0.6, 2.0)
        if np.hypot(x - STATUE[0], z - STATUE[1]) < 5.5 or ding_block(x, z, k):
            continue
        ding(
            r.choice(M1 + M2),
            (x, by(x, z) - 0.25 * k, z),
            r.uniform(0, 360),
            k,
            r.uniform(-14, 14),
            r.uniform(-14, 14),
            tags='["block"]',
        )
    for a in np.linspace(0, 2 * np.pi, 13, endpoint=False):
        x, z = (
            STATUE[0] + (6 + r.uniform(-0.6, 1)) * np.cos(a),
            STATUE[1] + 0.4 + (5.4 + r.uniform(-0.6, 1)) * np.sin(a),
        )
        k = r.uniform(0.8, 1.7)
        ding(
            r.choice(M1 + M2),
            (x, by(x, z) + 0.35 * k, z),
            r.uniform(0, 360),
            k,
            r.uniform(-14, 14),
            r.uniform(-14, 14),
            tags='["block"]',
        )
    # ---------------- Totholz, Wurzeln, alte Bäume am Weg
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
    for l, u in ((9.5, -1.35), (20.5, -1.3), (33.5, 1.0), (39.5, -1.15), (44.5, 1.2), (49.0, 1.15)):
        j = int(l / 0.1)
        n = UFER_N[j]
        x, z = UFER_P[j, 0] - n[1] * u, UFER_P[j, 1] + n[0] * u
        y = float(ufer(x, z)[1]) if z < MUND else by(x, z)
        ding(
            "wooden_lantern_01",
            (x, y + 0.02, z),
            r.uniform(0, 360),
            1.25,
            glow=1,
            light="{ pos = [0, 0.22, 0], color = [1.0, 0.50, 0.17], power = 2.4, radius = 0.06, "
            "range = 9, flicker = 0.3 }",
        )
    # Steine mit Inschrift am Weg, Texte in werte/klamm.toml
    for k, (x, z, w, nick) in enumerate(
        ((-5.05, 37.07, 46.4, -3), (-4.78, 13.4, 56.8, 2.5), (-10.49, -19.06, 48.2, -4))
    ):
        ding(f"stele{k}", (x, by(x, z) - 0.04, z), w, 1, nick, (4, -5, 2)[k], collider='{ shape = "mesh" }')
    # Im Gang wachsen Jadekristalle und leuchtende Pilze, zur Tiefe hin mehr: ihr Licht führt hinein. Modelle aus
    # art/hoehle_dinge.py
    q = np.random.default_rng(5)

    def gang(l, u):
        j = min(int(l / 0.1), len(UFER_P) - 1)
        n = UFER_N[j]
        return float(UFER_P[j, 0] - n[1] * u), float(UFER_P[j, 2]), float(UFER_P[j, 1] + n[0] * u)

    for l, u, k, w in (
        (31.5, -1.35, 0.42, 1.1),
        (37.0, 1.35, 0.40, 1.0),
        (42.5, -1.4, 0.52, 1.7),
        (47.0, 1.4, 0.46, 1.5),
        (50.5, -1.25, 0.62, 3.0),
    ):
        x, y, z = gang(l, u)
        ding(
            f"hoehle_kristall{q.integers(0, 3)}",
            (x, y - 0.1, z),
            q.uniform(0, 360),
            k,
            q.uniform(-6, 6),
            -14 * np.sign(u),
            glow=0.45,
            light=f"{{ pos = [0, {0.55 + k:.2f}, 0], color = [0.25, 1.0, 0.62], power = {w}, radius = 0.25, "
            "range = 9 }",
            tags='["kristall"]',
        )
        for _ in range(3):
            x, y, z = gang(l + q.uniform(-1.1, 1.1), u * q.uniform(0.95, 1.15))
            ding(
                f"hoehle_kristall{q.integers(0, 2)}",
                (x, y - 0.05, z),
                q.uniform(0, 360),
                k * q.uniform(0.2, 0.45),
                q.uniform(-25, 25),
                q.uniform(-25, 25),
                glow=0.35,
            )
    for _ in range(16):
        x, y, z = gang(q.uniform(29, 50), q.choice((-1, 1)) * q.uniform(1.1, 1.5))
        ding(f"hoehle_pilze{q.integers(0, 2)}", (x, y - 0.03, z), q.uniform(0, 360), q.uniform(0.5, 1.0), glow=1)
    # Bruchsteine und Farne säumen den Uferweg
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
    # ---------------- Bewuchs
    lin = lambda fx: "[" + ", ".join(f([float(fx(z)), float(z)]) for z in range(-24, 77, 5)) + "]"
    FL = lin(fluss_x)
    PF = (
        "["
        + ", ".join(
            f([float(x), float(z)])
            for x, z in [(p[0], p[1]) for p in UFER[:10][::-1]] + [(pfad_x(z), z) for z in range(-14, 77, 5)]
        )
        + "]"
    )

    def streu(models, count, **k):
        T.append(
            "[[scatter]]\nmodels = "
            + str(list(models)).replace("'", '"')
            + f"\ncount = {count}\nseed = {len(T)}\n"
            + "".join(f"{a} = {b}\n" for a, b in k.items())
        )

    GR = [f"grass_medium_01_{a}" for a in ("large_a", "large_b", "large_c", "mid_a", "mid_b", "tall_a", "tall_b")]
    GH = [f"grass_medium_02_{a}" for a in "bcde"]
    talgras = dict(wind="true", rt="false", align=0.6, far=26)
    streu(
        ["jacaranda_tree"],
        74,
        center=[0, -22],
        radius=[24, 78],
        height=[21, 90],
        avoid=[[14, -30, 15], [22, -23, 14]],
        scale=[0.55, 1.0],
        sink=0.15,
        align=0,
        tilt=4,
        spacing=9.5,
        max_slope=48,
        wind="true",
    )
    streu(
        ["island_tree_01", "island_tree_02"],
        60,
        center=[0, 0],
        radius=[14, 80],
        height=[9, 60],
        avoid=[[14, -30, 15], [22, -23, 14]],
        scale=[1.4, 2.4],
        sink=0.12,
        align=0.15,
        tilt=8,
        spacing=3.4,
        max_slope=58,
        wind="true",
    )
    streu(
        M1 + M2,
        90,
        along=FL,
        radius=[2.5, 14],
        scale=[0.22, 0.8],
        sink=0.22,
        tilt=14,
        spacing=2.2,
        path=PF,
        path_width=2.0,
        height=[-4, 3],
        max_slope=50,
        collide=0.7,
    )
    streu(
        ["rock_07", "rock_09", "rock_moss_set_02_rock08", "rock_moss_set_02_rock12"],
        900,
        along=FL,
        radius=[1.0, 6.5],
        scale=[0.12, 0.30],
        sink=0.04,
        tilt=25,
        path=PF,
        path_width=1.3,
        max_slope=45,
        rt="false",
        far=34,
    )
    FERN = ["fern_02_b", "fern_02_c", "fern_02_b", "fern_02_a"]
    streu(
        FERN,
        1500,
        along=FL,
        radius=[4.6, 17],
        scale=[0.8, 2.1],
        sink=0.02,
        tilt=10,
        spacing=0.42,
        clump=0.5,
        path=PF,
        path_width=1.55,
        height=[-3, 12],
        max_slope=62,
        wind="true",
        align=0.5,
    )
    W3, H2, K2 = ["wiese0", "wiese1", "wiese2"], ["hoch0", "hoch1"], ["kraut0", "kraut1"]
    gras = dict(wind="true", rt="false", align=1, tilt=3, far=46)
    streu(
        W3 + W3 + K2,
        2600,
        along=FL,
        radius=[3.6, 16],
        scale=[0.8, 1.35],
        sink=0.02,
        spacing=0.62,
        clump=0.30,
        path=PF,
        path_width=1.75,
        height=[-3, 6],
        max_slope=48,
        **gras,
    )
    streu(
        K2 + ["wiese0"],
        240,
        along=PF,
        radius=[1.0, 2.1],
        scale=[0.5, 0.9],
        sink=0.02,
        spacing=0.5,
        clump=0.3,
        height=[-3, 5],
        max_slope=40,
        **gras,
    )
    streu(
        H2,
        520,
        along=FL,
        radius=[3.7, 15],
        scale=[0.8, 1.4],
        sink=0.02,
        spacing=0.6,
        clump=0.62,
        path=PF,
        path_width=1.9,
        height=[-3, 9],
        max_slope=55,
        **gras,
    )
    streu(
        W3 + H2,
        1500,
        center=[0, -10],
        radius=[14, 62],
        height=[6, 60],
        scale=[1.0, 1.9],
        sink=0.03,
        spacing=0.9,
        max_slope=56,
        clump=0.3,
        **gras,
    )
    streu(
        FERN,
        1500,
        center=[0, 5],
        radius=[9, 60],
        height=[2, 45],
        scale=[1.0, 2.6],
        sink=0.04,
        spacing=0.7,
        clump=0.4,
        max_slope=66,
        tilt=12,
        align=0.7,
        wind="true",
    )
    streu(
        [
            "periwinkle_plant_01",
            "periwinkle_plant_02",
            "nettle_plant_tall_a",
            "nettle_plant_tall_b",
            "periwinkle_plant_03",
        ],
        420,
        along=FL,
        radius=[4.6, 14],
        scale=[1.0, 1.9],
        spacing=0.3,
        clump=0.75,
        path=PF,
        path_width=1.6,
        height=[-3, 6],
        max_slope=50,
        **talgras,
    )
    streu(
        ["weed_plant_02_a", "weed_plant_02_b", "celandine_01_c", "dandelion_01_a", "shrub_sorrel_01_d"],
        700,
        along=PF,
        radius=[1.0, 5],
        scale=[0.9, 1.8],
        clump=0.5,
        height=[-3, 6],
        max_slope=45,
        **talgras,
    )
    streu(
        [
            "dry_branches_medium_01_a",
            "dry_branches_medium_01_b",
            "dry_branches_medium_01_c",
            "bark_debris_01_a",
            "bark_debris_01_b",
        ],
        320,
        along=FL,
        radius=[4, 14],
        scale=[0.8, 1.9],
        tilt=12,
        height=[-3, 6],
        max_slope=45,
        align=1,
        path=PF,
        path_width=0.6,
        rt="false",
    )
    # Auf Felsen, Blöcken, Statue und Totholz
    streu(
        FERN,
        1700,
        on='["fels"]',
        scale=[0.8, 2.4],
        sink=0.03,
        tilt=14,
        spacing=0.5,
        clump=0.45,
        max_slope=52,
        align=0.7,
        wind="true",
    )
    streu(
        W3 + H2,
        900,
        on='["fels"]',
        scale=[0.45, 0.9],
        tilt=10,
        clump=0.35,
        spacing=0.5,
        max_slope=46,
        wind="true",
        rt="false",
        align=1,
    )
    streu(
        ["island_tree_01", "island_tree_02"],
        34,
        on='["fels"]',
        avoid=[[10, -34, 11], [20, -26, 13]],
        scale=[0.8, 1.7],
        sink=0.1,
        tilt=14,
        spacing=2.6,
        max_slope=38,
        align=0.35,
        wind="true",
    )
    streu(
        [
            "grass_medium_01_mid_a",
            "grass_medium_01_mid_b",
            "grass_medium_01_small_a",
            "celandine_01_a",
            "weed_plant_02_c",
        ],
        1300,
        on='["block", "holz"]',
        scale=[0.7, 1.5],
        tilt=8,
        clump=0.45,
        max_slope=38,
        **talgras,
    )
    streu(
        ["grass_medium_01_large_a", "grass_medium_01_mid_a", "fern_02_a", "fern_02_d", "grass_medium_02_d"],
        260,
        on='["statue"]',
        scale=[0.9, 2.0],
        tilt=12,
        max_slope=40,
        spacing=0.15,
        wind="true",
        align=0.7,
    )
    # Steine in den Wasserfällen: an der Kante teilen sie das Wasser, auf den Absätzen spritzt es
    q = np.random.default_rng(31)
    for w in FAELLE:
        b, x0, z0, o = w["b"], w["x"], w["z"], w["oben"]
        for u, dy, dz, k in (
            ((-0.54, -0.45, -0.9, 1.5), (-0.17, -0.38, -0.3, 0.95), (0.22, -0.34, -0.4, 1.1), (0.56, -0.4, -0.9, 1.6))
            if b > 4
            else ((-0.62, -0.75, -1.0, 1.0), (0.6, -0.75, -1.0, 1.1))
        ):
            ding(
                q.choice(M1 + M2),
                (x0 + u * b, o + dy - 0.15 * k, z0 + dz),
                q.uniform(0, 360),
                k,
                q.uniform(-14, 14),
                q.uniform(-14, 14),
                tags='["block"]',
            )
        for u, h, dz, k in (
            ((-0.62, 0.10, -0.2, 2.6), (0.60, 0.13, -0.2, 2.8), (0.12, 0.02, 0.6, 2.2), (-0.35, 0.01, 1.0, 1.9))
            if b > 4
            else ((1.25, 0.06, 0.35, 2.0), (-1.3, 0.07, 0.2, 1.7), (0.9, 0.27, -0.3, 1.5), (-0.55, 0.30, -0.4, 1.4))
        ):
            ding(
                q.choice(M1 + M2),
                (x0 + u * b, o * h, z0 + dz),
                q.uniform(0, 360),
                k,
                q.uniform(-20, 20),
                q.uniform(-20, 20),
                tags='["block"]',
            )
    # ---------------- Wasser
    W = (
        '[[water]]\nname = "fluss"\npath = ['
        + ", ".join(
            f([float(fluss_x(z)), float(spiegel(z)), float(z), float(breite(z) + 6)])
            for z in np.r_[-20.5:-15:1.2, -15:2:3.4, 2:8:1.2, 8:30:3.6, 30:37:1.3, 37:63:4, 63:71:1.4, 71:118:6]
        )
        + "]\nflow = 1.3\nwaves = 0.35\nclear = 6\ncolor = [0.014, 0.050, 0.042]\nfoam = 1.0\n"
    )
    W += (
        '[[water]]\nname = "kessel"\npos = [0, 0, -39]\nsize = [46, 37]\nwaves = 0.4\nclear = 6\n'
        "color = [0.012, 0.055, 0.048]\nflow = 0.2\n"
    )
    W += "[[mist]]\npos = [0, 5, 92]\nsize = [30, 11, 13]\ndensity = 0.05\nrise = 0.2\n"
    for w in FAELLE:
        o, x, z, b = w["oben"], w["x"], w["z"], w["b"]
        q = lambda d: x + 1.6 * np.sin(d * 0.09) * float(ss(0.0, -12.0, d))
        P = [(q(d), o - 0.03 * -d * -1, z + d, b + 1.4) for d in (-52, -40, -30, -20, -12, -6, -2.4)] + [
            (x, o - 0.05, z - 0.5, b - 0.3),
            (x, o - 0.9, z + 0.55, b - 0.5),
            (x, o * 0.55, z + 1.15, b * 0.95),
            (x, 0.5, z + 1.5, b * 1.05),
            (x, -0.12, z + 3.4, b * 1.4),
        ]
        W += (
            f'[[water]]\nname = "{w["name"]}"\npath = ['
            + ", ".join(f([float(a) for a in p]) for p in P)
            + "]\nflow = 1.4\nwaves = 0.3\nclear = 1.6\ncolor = [0.05, 0.11, 0.10]\nfoam = 1.3\n"
        )
        W += (
            f"[[mist]]\npos = [{x}, 1.6, {z + 3}]\nsize = [{b * 1.1 + 2:.1f}, 4.5, 4.6]\ndensity = 0.09\nrise = 0.5\n"
            if b > 4
            else f"[[mist]]\npos = [{x + 0.8}, 1.2, {z + 4}]\nsize = [5.5, 5.5, 6.5]\ndensity = 0.030\nrise = 0.5\n"
        )
    W += (
        "[[mist]]\npos = [0, 2.0, -34]\nsize = [18, 3.4, 16]\ndensity = 0.009\nrise = 0.15\n[[mist]]\n"
        "pos = [2, 0.6, 12]\nsize = [11, 2.2, 30]\ndensity = 0.008\nrise = 0.08\n"
    )
    kopf = """# Von art/klamm_szene.py erzeugt: python art/klamm.py szene
preload = ["leute", "drache", "lindwurm", "handlaterne", "rabe", "vogel0", "vogel1", \
"vogel2", "vogel3", "segler0", "segler1", "segler2", "reiher", "reiher_l", \
"reiher_r", "m_rot", "k_dunkel", "s_ocker"]
[env]
sun_angle = -105
sun_height = 46
sun_strength = 13.0
sun_color = [1.0, 0.83, 0.62]
sun_size = 1.0
moon = false
sky = 2.0
sky_image = "sunflowers"
sky_turn = %.4f
fog = 0.0012
fog_height = 16
fog_far = 120
exposure = 1.15
contrast = 1.28
vignette = 0.2
snow_cover = 0
snowfall = 0
wind = 0.5

[camera]
pos = [-6.2, 1.9, 20]
target = [-1.5, 5.6, -30]
fov = 46

[[entity]]
name = "boden"
model = "klamm"
[[entity]]
name = "held"
character = "held"
pos = [-13.4, 0, 69]
ground = true
glow = 1.0
[[entity]]
name = "pfad"
model = "pfad"
[[entity]]
name = "grotte"
model = "grotte"
collider = { shape = "mesh" }
[[entity]]
name = "gipfel"
model = "gipfel"
rt = false

""" % (0.6005 - 0.5 + 105 / 360)
    open(SPIEL + "scenes/klamm.toml", "w", encoding="utf8", newline="\n").write(kopf + "\n".join(T) + "\n" + W)
    print("Szene", len(T), flush=True)
