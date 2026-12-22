"""Szene der Höhle: stellt alles in den Hohlraum aus hoehle_form.py. -> games/hoehle/scenes/hoehle.toml.  python
art/hoehle.py szene"""

import os, numpy as np
from hoehle_form import *
from scipy.interpolate import CubicSpline, PchipInterpolator

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def zahl(a):
    return f"{float(a):.3f}".rstrip("0").rstrip(".") if isinstance(a, (float, np.floating)) else str(a)


def wert(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return f'"{v}"'
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {wert(w)}" for k, w in v.items()) + " }"
    if isinstance(v, (list, tuple, np.ndarray)):
        return "[" + ", ".join(wert(w) for w in v) + "]"
    return zahl(v)


def strahl(o, d, weit=90.0, start=0.0):
    """Vom Hohlraum bis zum Fels. o, d: (n, 3) oder (3,). → Treffer, Normale (in den Raum), Abstand"""
    o, d = np.atleast_2d(np.asarray(o, F)), np.atleast_2d(np.asarray(d, F))
    o, d = np.broadcast_arrays(o, d)
    d = d / np.linalg.norm(d, axis=1, keepdims=True)
    t = np.full(len(o), start, F)
    for _ in range(90):
        s = -hohl(o + d * t[:, None])
        t = np.minimum(t + np.maximum(s, 0) * 0.55, weit)
        if (s < 0.02).all():
            break
    p = o + d * t[:, None]
    e = 0.35
    n = -np.stack([hohl(p + np.array(v, F) * e) - hohl(p - np.array(v, F) * e) for v in np.eye(3)], 1)
    return p, n / np.linalg.norm(n, axis=1, keepdims=True).clip(1e-6), t


def gier(n):
    return np.degrees(np.arctan2(-n[0], -n[2]))


def richtung(yaw):
    w = np.radians(yaw)
    return np.array([-np.sin(w), 0, -np.cos(w)])


WARM, KALT, JADE = [1, 0.47, 0.15], [0.55, 0.76, 1.0], [0.25, 1.0, 0.62]


def szene():
    r = np.random.default_rng(7)
    T = []
    zahl_licht = [0]

    def tab(kopf, **k):
        T.append(f"[[{kopf}]]\n" + "".join(f"{a} = {wert(b)}\n" for a, b in k.items()))

    def ding(model, pos, yaw=0.0, scale=1.0, nick=0.0, roll=0.0, **k):
        s = scale if np.isscalar(scale) else [float(a) for a in scale]
        name = {"name": k.pop("name")} if "name" in k else {}
        if "light" in k or "fire" in k:
            zahl_licht[0] += 1
        tab(
            "entity",
            **name,
            model=model,
            pos=[float(a) for a in pos],
            rot=[float(yaw) % 360, float(nick), float(roll)],
            scale=s if isinstance(s, list) else float(s),
            **k,
        )

    def licht(pos, farbe, power, radius=0.3, weit=14, flacker=0.0):
        zahl_licht[0] += 1
        k = dict(color=farbe, power=float(power), radius=float(radius), range=float(weit), flicker=float(flacker))
        pos = [float(a) for a in pos]
        # Tageslicht liegt fest, Lampen und Jade sind Entitäten, damit Skripte sie dimmen können
        if farbe in (WARM, JADE):
            tab(
                "entity",
                pos=pos,
                light=dict(pos=[0, 0, 0], **k),
                tags=["lampenlicht" if farbe is WARM else "jadelicht"],
            )
        else:
            tab("light", pos=pos, **k)

    def huelle(form, size, pos, yaw=0.0, nick=0.0, roll=0.0):
        rot, form = [float(yaw), float(nick), float(roll)], dict(shape=form, size=[float(a) for a in size])
        T.append(
            f"[[entity]]\npos = {wert([float(a) for a in pos])}\nrot = {wert(rot)}\ncollider = {wert(form)}\n"
            'tags = ["huelle"]\n'
        )

    by = lambda x, z: float(boden(np.array([x]), np.array([z]))[0])
    # ---------------------------------------------------------------- Rohbau
    import glob

    for m, tag in (("fels", "fels"), ("grund", "stollen"), ("arena", "arena"), ("ring", "arena"), ("siegel", "arena")):
        for f in sorted(glob.glob(ROOT + f"/games/hoehle/models/hoehle_{m}[0-9]*.skraw")):
            ding(os.path.basename(f)[:-6], (0, 0, 0), tags=[tag])
    for m in ("treppe", "mantel"):
        ding("hoehle_" + m, (0, 0, 0), name=m)
    ding("hoehle_himmel", SONNE * 78, 0, 44, rt=False, glow=1, name="himmel")
    ding("hoehle_bruecke", (0, 0, -24.9))
    ding("hoehle_tor", (0, 3, 27.4), 180, name="tor")
    ding("hoehle_thron", (0, 1, -39), 180, name="thron")
    # ---------------------------------------------------------------- Wasser
    tab(
        "water",
        name="spiegel",
        pos=[0, WASSER, 0],
        size=[70, 70],
        waves=0.02,
        clear=1.6,
        color=[0.006, 0.014, 0.014],
        foam=0,
    )
    tab(
        "water",
        name="lache",
        pos=[6, -0.55, 66],
        size=[16, 13],
        waves=0.03,
        clear=2.5,
        color=[0.02, 0.035, 0.03],
        foam=0,
    )
    for i, (w, rr, b) in enumerate(((158, 28.8, 2.7), (-121, 29.5, 2.1), (-55, 29.0, 3.1))):
        a = np.radians(w)
        x, z = rr * np.cos(a), rr * np.sin(a)
        p, n, t = strahl((x, 12, z), (0, 1, 0))
        y = float(p[0, 1]) + 0.6
        ax, az = x * 1.05, z * 1.05
        tab(
            "water",
            name=f"fall{i}",
            path=[
                [ax, y, az, b * 0.7],
                [x + (ax - x) * 0.6, y - 0.25, z + (az - z) * 0.6, b * 0.8],
                [x, WASSER + 0.02, z, b],
                [x * 0.95, WASSER, z * 0.95, b * 1.3],
            ],
            flow=1.2,
            clear=5.0,
            color=[0.05, 0.08, 0.08],
        )
        tab("mist", pos=[x, 0.8, z], size=[4.5, 2.6, 4.5], density=0.10, rise=0.25)
    tab(
        "water",
        name="vorhang",
        path=[[-8, 11, 105, 6], [-7.6, 10.7, 103, 6.5], [-7.4, 1.35, 101.6, 7], [-7.2, 1.2, 99.5, 7]],
        flow=1.4,
        clear=5.0,
        color=[0.06, 0.10, 0.10],
    )
    tab("mist", pos=[-7, 2.4, 100.5], size=[4.5, 3.4, 4], density=0.12, rise=0.3)
    # ---------------- Licht: kalter Tag durch die Öffnung (erstes Licht = Schatten im Dunst)
    licht(SONNE * 46, KALT, 900, 5.0, 95)
    licht((-19 + SONNE[0] * 40, 37, -4 + SONNE[2] * 40), KALT, 90, 2.0, 60)
    licht((0, 9.5, -44), JADE, 46, 1.2, 26)
    licht((-7, 4.5, 99.5), KALT, 60, 1.6, 26)
    # ---------------- Feuerschalen am Rand der Arena, vom Tor aus paarweise nach hinten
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
    # Brüstung um die Arena, an Treppe und Brücke offen, stellenweise gebrochen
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
    # ---------------- Drachengerippe: Wirbel auf einer Bahn von der Öffnung um die rechte Säule bis über den Thron
    B = np.array(
        [
            (27, 60, -27),
            (19, 47, -29),
            (15.5, 39, -25),
            (19, 34.5, -16.5),
            (27, 31.5, -15),
            (33, 29.5, -21),
            (32, 28.5, -29),
            (25, 28.5, -34),
            (16, 29.5, -37.5),
            (6, 30, -41),
            (-4, 27.5, -42.5),
            (-13, 24.5, -41),
            (-18.5, 22, -36),
            (-17, 20.8, -30),
            (-11.5, 20.6, -28.5),
            (-5.5, 20.9, -31.5),
            (-1.8, 22.5, -38.5),
            (0, 21.5, -40),
            (0, 19.6, -38.5),
        ],
        float,
    )
    u = np.r_[0, np.cumsum(np.linalg.norm(np.diff(B, axis=0), axis=1))]
    C = CubicSpline(u, B)
    f = np.linspace(0, u[-1], 4000)
    P = C(f)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    kopf = P[-1]
    s = L[-1] - 1.8
    k = 0
    while s > 0:
        t = 1 - s / L[-1]
        g = 1.7 + 2.1 * np.sin(np.pi * np.clip(t * 1.12 + 0.06, 0, 1)) ** 0.8 * (1 - 0.75 * t**3)
        q = np.array([np.interp(s, L, P[:, i]) for i in range(3)])
        v = np.array([np.interp(min(s + 0.3, L[-1]), L, P[:, i]) - np.interp(s - 0.3, L, P[:, i]) for i in range(3)])
        v /= np.linalg.norm(v)
        yaw = gier(v)
        nick = np.degrees(np.arcsin(v[1]))
        if r.random() > 0.035:
            ding(
                "hoehle_wirbel",
                q + r.normal(0, 0.04, 3),
                yaw + r.normal(0, 3),
                g,
                nick + r.normal(0, 3),
                r.normal(0, 5),
                tags=["gerippe"],
            )
        if 0.06 < t < 0.62 and k % 1 == 0:
            m = "hoehle_rippe0" if 0.12 < t < 0.5 else "hoehle_rippe1"
            for sd in (0, 180):
                if r.random() > 0.10:
                    w = np.radians(yaw + sd)
                    seite = np.array([np.cos(w), 0, -np.sin(w)])
                    ding(
                        m,
                        q + seite * 0.22 * g - np.array([0, 0.16 * g, 0]),
                        yaw + sd + r.normal(0, 4),
                        g * 0.42 * r.uniform(0.9, 1.05),
                        (nick if sd == 0 else -nick) + r.normal(0, 3),
                        r.normal(0, 4),
                        tags=["gerippe"],
                    )
        s -= g * 0.83
        k += 1
    ding("hoehle_schaedel", kopf, 176, 1.75, -13, 4, name="schaedel", tags=["gerippe"])
    print("Wirbel", k, "Länge", L[-1].round())
    # Ketten halten Schädel und Bögen
    for x, y, z, m in (
        (-3.4, 21.5, -35.5, 1.3),
        (3.4, 21.5, -35.5, 1.3),
        (0, 18.5, -26.5, 1),
        (0, 30, -40.5, 1),
        (-16.5, 23.5, -38.5, 1),
        (17, 28.5, -29.5, 1),
        (-9, 22, -29, 0.9),
    ):
        p, n, t = strahl((x, y, z), (0, 1, 0))
        y1 = p[0, 1]
        while y1 > y + 1:
            ding("hoehle_kette_dick", (x, y1, z), r.uniform(0, 90), (m, min(1.0, (y1 - y) / 9) * 1.0, m))
            y1 -= 8.7

    # ---------------- Wächter an den Füßen der großen Säulen, Heilige in den Seiten
    def richte(x, z, zx=0, zz=0):
        return gier(np.array([zx - x, 0, zz - z]))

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
    # ---------------- Galerien auf den Rängen: Pfeiler, Gebälk, dahinter Lampen und Figuren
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
    # ---------------------------------------------------------------- Tropfsteine
    N = 900
    a = r.uniform(0, 2 * np.pi, N)
    R = 41 * np.sqrt(r.uniform(0.02, 1, N))
    O = np.stack([R * np.cos(a), np.full(N, 24.0), -6 + R * np.sin(a)], 1).astype(F)
    O = O[hohl(O) < -2.5]
    p, n, t = strahl(O, (0, 1, 0))
    sp = p - (p @ SONNE)[:, None] * SONNE
    frei = (np.linalg.norm(sp, axis=1) > OEFFNUNG + 1.0) & (n[:, 1] < -0.35) & (t < 60)
    p = p[frei]
    dichte = noise(p, 0.11, 2, 0.5, 5)
    j = 0
    for q, dd in zip(p, dichte):
        if r.random() > np.clip(0.45 + 1.6 * dd, 0.05, 0.95):
            continue
        i = r.choice(5, p=[0.2, 0.22, 0.28, 0.18, 0.12])
        g = r.uniform(0.7, 1.5) * (1.35 if q[1] > 40 else 1.0)
        ding(
            f"hoehle_zapfen{i}",
            q + [0, 0.5 * g, 0],
            r.uniform(0, 360),
            (g, g * r.uniform(0.85, 1.5), g),
            r.normal(0, 1.5),
            r.normal(0, 1.5),
            tags=["zapfen"],
        )
        j += 1
    print("Zapfen", j)
    for w, y in [(r.uniform(-180, 180), r.uniform(12, 33)) for _ in range(46)]:
        a = np.radians(w)
        p, n, t = strahl((0, y, -5), (np.cos(a), 0.1, np.sin(a)))
        p, n = p[0], n[0]
        if np.hypot(p[0], p[2]) > 16 and abs(n[1]) < 0.8:
            g = r.uniform(0.8, 1.7)
            dreh, neig = r.uniform(-60, 60), r.normal(0, 4)
            if any(
                np.hypot(p[0] - cx, p[2] - cz) < cr + 4.5 for cx, cz, cr in SAEULEN
            ):  # an der runden Säule stünde ein Vorhang ab wie eine Platte: dort schlanke Zapfen
                for k in range(3):
                    u = n[[2, 1, 0]] * [1, 0, -1] * (k - 1) * 0.75 * g
                    ding(
                        f"hoehle_zapfen{(k + j) % 3}",
                        p + u - n * 0.1 + [0, 0.4 * k, 0],
                        dreh * (k + 1),
                        (g * 0.62, g * (0.9 + 0.25 * ((k * 2) % 3)), g * 0.62),
                        0,
                        neig * 0.4,
                        tags=["zapfen"],
                    )
            else:
                ding("hoehle_vorhang", p - n * 0.05 + [0, 1.5, 0], gier(n) + dreh * 0.22, g, 0, neig, tags=["zapfen"])
    # Am Ufer wachsen Stümpfe und Blöcke
    for _ in range(170):
        a = r.uniform(0, 2 * np.pi)
        R = r.uniform(29, 38)
        x, z = R * np.cos(a), R * np.sin(a) - 2
        if abs(x) < 8 or hohl(np.array([[x, 3.0, z]], F))[0] > -1.2:
            continue
        y = by(x, z)
        if r.random() < 0.4:
            ding(
                f"hoehle_stumpf{r.integers(0, 2)}",
                (x, y - 0.2, z),
                r.uniform(0, 360),
                r.uniform(0.45, 1.3),
                r.normal(0, 3),
                r.normal(0, 3),
            )
        else:
            ding(
                r.choice(
                    [
                        "rock_moss_set_01_rock01",
                        "rock_moss_set_01_rock02",
                        "rock_moss_set_01_rock04",
                        "rock_moss_set_01_rock06",
                        "rock_moss_set_02_rock08",
                        "rock_moss_set_02_rock11",
                        "boulder_01",
                    ]
                ),
                (x, y - 0.15, z),
                r.uniform(0, 360),
                r.uniform(0.8, 2.4),
                r.normal(0, 8),
                r.normal(0, 8),
            )
    # ---------------------------------------------------------------- Jadekristalle
    for i, (x, z, g, m) in enumerate(
        (
            (-27.2, 6, 1.5, 2),
            (28, 4, 1.6, 2),
            (-24.5, -17, 1.7, 0),
            (25.5, -15.5, 1.6, 1),
            (-11.5, -30.5, 1.5, 2),
            (12, -31, 1.7, 2),
            (-17.5, 25, 1.3, 1),
            (18, 25.5, 1.4, 0),
        )
    ):
        rr = float(ufer(np.array([x]), np.array([z]))[0])
        a = np.arctan2(z, x)
        x, z = (rr + 0.4) * np.cos(a), (rr + 0.4) * np.sin(a)
        y = by(x, z)
        w = richte(x, z)
        ding(
            f"hoehle_kristall{m}",
            (x, y - 0.42 * g, z),
            r.uniform(0, 360),
            g * 1.3,
            0,
            0,
            name=f"kristall{i + 1}",
            tags=["kristall"],
            glow=1,
            light=dict(pos=[0, 2.6, 0], color=JADE, power=16, radius=0.6, range=16),
        )
        for _ in range(5):
            b, d = r.normal(0, 1.7, 2)
            ding(
                f"hoehle_kristall{r.integers(0, 2)}",
                (x + b, by(x + b, z + d) - 0.22, z + d),
                r.uniform(0, 360),
                r.uniform(0.4, 0.9),
                r.normal(0, 14),
                r.normal(0, 14),
                tags=["kristall_klein"],
                glow=0.7,
            )
    # ---------------------------------------------------------------- Banner, Fahnen, Glocken
    for x, z, w, m, g in (
        (-8.8, -33.5, 180, 0, 1.5),
        (8.8, -33.5, 180, 0, 1.5),
        (-13.6, -33, 170, 1, 1.4),
        (13.8, -33, 190, 1, 1.4),
    ):
        p, n, t = strahl((x, 14, z), (0, 1, 0))
        y = 17.5
        ding(f"hoehle_banner{m}", (x, y, z), w, g, wind=True, tags=["banner"])
        for e in (-1, 1):
            y1 = y + 6
            ding("hoehle_kette", (x + e * 1.2 * g, y + 30, z), 0, (1.2, 5.0, 1.2))

    def fahnen(a, b, m, lang):
        a, b = np.array(a, float), np.array(b, float)
        v = b - a
        L = np.linalg.norm(v)
        yaw = np.degrees(np.arctan2(-v[2], v[0]))
        ding(
            f"hoehle_fahnen{m}",
            a,
            yaw,
            L / lang,
            0,
            np.degrees(np.arcsin(v[1] / L)),
            wind=True,
            rt=False,
            tags=["fahnen"],
        )

    for w0, y0, w1, y1 in (
        (38, 27, 142, 25),
        (55, 30, 160, 24),
        (20, 24, 120, 30),
        (-28, 21, 62, 17),
        (208, 20, 118, 17),
    ):
        E = []
        for w, y in ((w0, y0), (w1, y1)):
            a = np.radians(w)
            p, n, t = strahl((0, y, -2), (np.cos(a), 0, np.sin(a)))
            E.append(p[0])
        fahnen(*E, 2, 54.0)
    for x, z, y in ((-14, 9, 17), (15.5, 7, 19), (-9, 21, 14), (10, 21.5, 14.5), (-21, -8, 21), (22, -7, 20)):
        p, n, t = strahl((x, 22, z), (0, 1, 0))
        y1 = p[0, 1]
        ding("hoehle_glocke", (x, y, z), r.uniform(0, 360), 1.35, tags=["glocke"])
        ding("hoehle_kette", (x, y1, z), 0, (1.3, (y1 - y) / 6, 1.3))
    # Ampeln in allen Höhen und Lotoslichter auf dem schwarzen Wasser
    N = 74
    a = r.uniform(0, 2 * np.pi, N)
    R = r.uniform(21.5, 36, N)
    O = np.stack([R * np.cos(a), np.full(N, 11.0), -3 + R * np.sin(a)], 1).astype(F)
    O = O[(hohl(O) < -2.2) & ~((np.abs(O[:, 0]) < 9) & (O[:, 2] < 0))]
    p, n, t = strahl(O, (0, 1, 0))
    for o, q in zip(O, p):
        y = r.uniform(5, 24) if r.random() < 0.6 else r.uniform(4, 10)
        if y < q[1] - 4 and not (abs(o[0]) < 8 and o[2] > 8):
            ding(
                "hoehle_ampel",
                (o[0], y, o[2]),
                r.uniform(0, 360),
                (1.5, 1.5, 1.5),
                0,
                0,
                glow=1,
                tags=["lampen"],
                rt=False,
            )
    for w in (38, 60, 122, 146, 172, 200, -16, 8, -52, 232):
        for _ in range(r.integers(5, 10)):
            a = np.radians(w + r.normal(0, 5))
            R = r.uniform(21.6, 28)
            x, z = R * np.cos(a), R * np.sin(a)
            if abs(x) > 5 or z > 0:
                ding(
                    "hoehle_lotos",
                    (x, WASSER + 0.01, z),
                    r.uniform(0, 360),
                    r.uniform(1.2, 1.9),
                    glow=1,
                    tags=["lampen"],
                )
        a = np.radians(w)
        licht((24.5 * np.cos(a), 0.5, 24.5 * np.sin(a)), WARM, 4, 0.5, 9, 0.08)
    # ---------------------------------------------------------------- Rand der Öffnung: Wurzeln, Farn, lose Blöcke
    e1 = np.cross(SONNE, [0, 0, 1.0])
    e1 /= np.linalg.norm(e1)
    e2 = np.cross(SONNE, e1)
    for i in range(46):
        a = r.uniform(0, 2 * np.pi)
        d = e1 * np.cos(a) + e2 * np.sin(a)
        o = SONNE * r.uniform(50, 60)
        p, n, t = strahl(o, d, 30)
        p, n = p[0], n[0]
        if i < 26:
            ding(
                f"hoehle_wurzel{r.integers(0, 3)}",
                p - n * 0.4,
                r.uniform(0, 360),
                r.uniform(1.0, 2.2),
                r.normal(0, 6),
                r.normal(0, 6),
                tags=["wurzel"],
            )
        elif i < 38:
            ding(
                r.choice(["rock_moss_set_01_rock02", "rock_moss_set_01_rock04", "boulder_01"]),
                p - n * 0.2,
                r.uniform(0, 360),
                r.uniform(1.4, 2.6),
                r.uniform(-40, 40),
                r.uniform(-40, 40),
                tags=["brocken"],
            )
        else:
            ding(f"fern_02_{r.choice(list('abcd'))}", p - n * 0.1, r.uniform(0, 360), r.uniform(1.5, 3), wind=True)
    # ---------------------------------------------------------------- Dunst
    for p, s, d in (
        ((3, 1.2, -6), (24, 2.2, 24), 0.012),
        ((0, 9, -40), (15, 9, 8), 0.02),
        ((-30, 3, 0), (9, 5, 24), 0.02),
        ((30, 3, 0), (9, 5, 24), 0.02),
        ((0, 5, 30), (6, 4, 5), 0.03),
        ((5, 1.5, 65), (7, 3, 7), 0.03),
    ):
        tab("mist", pos=list(p), size=list(s), density=d, rise=0.05)
    # ---------------------------------------------------------------- Stollen
    stollen(r, ding, licht, huelle)
    KOPF = """# Von art/hoehle_szene.py erzeugt: python art/hoehle.py szene
height = "hoehle.hgt"

[env]
sun_angle = -32
sun_height = 60
sun_strength = 13.0
sun_color = [1.0, 0.92, 0.78]
sun_size = 1.6
moon = false
zenith = [0.10, 0.16, 0.24]
horizon = [0.10, 0.15, 0.20]
sky = 0.05
clouds = 0
aurora = 0
fog = 0.0023
fog_height = 60
fog_far = 110
exposure = 1.7
contrast = 1.15
saturation = 1.05
lift = [0.002, 0.003, 0.004]
vignette = 0.25
snow_cover = 0
snowfall = 0
wind = 0.35

[camera]
pos = [0, 4.9, 29]
target = [0, 6.5, -10]
fov = 52

"""
    open(ROOT + "/games/hoehle/scenes/hoehle.toml", "w", encoding="utf8", newline="\n").write(KOPF + "\n".join(T))
    print("Szene:", len(T), "Einträge,", zahl_licht[0], "Lichter")


def stollen(r, ding, licht, huelle):
    def wand(z, seite, hoch, breit=0):
        """Punkt an der Stollenwand auf Höhe hoch über dem Boden"""
        o = np.array([[float(weg_x(z)), float(weg_y(z)) + hoch, z]])
        dx = float(weg_x(z + 0.5) - weg_x(z - 0.5))
        d = np.array([seite, 0, -seite * dx])
        d /= np.linalg.norm(d)
        q = np.array([-d[2], 0, d[0]])
        if breit:
            o = np.vstack(
                [o + q * a + [0, b, 0] for a in np.linspace(-breit, breit, 5) for b in (-0.6 * hoch, 0, 0.5 * hoch)]
            )
            p, n, t = strahl(o, d)
            return np.array([o[0][0] * 0 + float(weg_x(z)), float(weg_y(z)) + hoch, z]) + d * float(
                np.percentile(t, 25)
            ), -d
        p, n, t = strahl(o, d)
        return p[0], n[0]

    # Nischen mit Figuren und Lampen
    for z, s, m in ((87, 1, 0), (80, -1, 1), (74.5, 1, 0), (55, -1, 0), (47.5, 1, 1), (41, -1, 0)):
        p, n = wand(z, s, 1.3, 1.1)
        yaw = gier(n * [1, 0, 1])
        y = float(weg_y(z))
        q = np.array([p[0], y + 0.45, p[2]])
        ding("hoehle_nische", q - n * [1, 0, 1] * 0.30 - [0, 0.75, 0], yaw, 0.52)
        if m:
            ding("hoehle_fluegelwesen", q - n * [1, 0, 1] * 0.18, yaw, 1.7)
        else:
            ding("hoehle_buddha_ganz", q - n * [1, 0, 1] * 0.18 - [0, 0.1, 0], yaw, 0.98)
        v = n * [1, 0, 1]
        ding(
            f"hoehle_lampen{r.integers(0, 2)}",
            q + v * 0.42 - [0, 0.43, 0],
            yaw,
            1.15,
            glow=1,
            tags=["lampen"],
            rt=False,
        )
        licht(q + v * 0.95 + [0, 0.45, 0], WARM, 6, 0.12, 12, 0.12)
    # Schreinkammer: großes Relief, Räuchergefäß, Lampen am Wasser
    p, n = wand(64, 1, 2.0, 2.4)
    yaw = gier(n * [1, 0, 1])
    ding("hoehle_paradies", p - n * 0.1 + [0, -1.1, 0], yaw, 1.6)
    ding("hoehle_rahmen", p - n * 0.1 + [0, -1.1, 0], yaw, 1.6)
    y = -0.7
    v = n * [1, 0, 1]
    ding("hoehle_raeucher", p * [1, 0, 1] + v * 1.7 + [0, y, 0], yaw, 0.8, glow=0)
    for e in (-2.2, -1.2, 1.3, 2.4):
        ding(
            f"hoehle_lampen{r.integers(0, 3)}",
            p * [1, 0, 1] + v * r.uniform(0.7, 1.1) + np.array([-v[2], 0, v[0]]) * e + [0, y + 0.28, 0],
            yaw,
            1.2,
            glow=1,
            tags=["lampen"],
            rt=False,
        )
    licht(p * [1, 0, 1] + v * 1.4 + [0, y + 1.3, 0], WARM, 9, 0.25, 14, 0.1)
    p, n = wand(67, -1, 1.6, 2.0)
    ding("hoehle_versammlung", p - n * 0.08 + [0, -0.6, 0], gier(n * [1, 0, 1]), 1.35)
    ding("hoehle_rahmen", p - n * 0.08 + [0, -0.6, 0], gier(n * [1, 0, 1]), (1.35, 1.02, 1.2))
    licht(p + n * 1.1 - [0, 0.9, 0], WARM, 4, 0.2, 10, 0.1)
    # Leuchtpilze, Kristalle, Tropfsteine, Wurzeln, Steine
    for z in np.arange(29, 98, 0.55):
        s = r.choice([-1, 1])
        m = r.random()
        y = float(weg_y(z))
        x = float(weg_x(z))
        w = float(weg_w(z))
        if m < 0.22:
            p, n = wand(z, s, r.uniform(0.05, 1.3))
            ding(
                f"hoehle_pilze{r.integers(0, 2)}",
                p - n * 0.03,
                r.uniform(0, 360),
                r.uniform(0.3, 0.85),
                0,
                -np.degrees(np.arcsin(np.clip(n[0], -1, 1))) * 0.35,
                glow=1,
                tags=["pilze"],
                rt=False,
            )
        elif m < 0.50:
            ding(
                r.choice(
                    ["rock_moss_set_01_rock01", "rock_moss_set_01_rock04", "rock_moss_set_02_rock11", "boulder_01"]
                ),
                (x + s * w * r.uniform(0.86, 1.05), y - 0.05, z),
                r.uniform(0, 360),
                r.uniform(0.3, 0.8),
                r.normal(0, 8),
                r.normal(0, 8),
            )
        elif m < 0.56:
            ding(
                f"hoehle_stumpf{r.integers(0, 2)}",
                (x + s * w * r.uniform(0.85, 1.0), y, z),
                r.uniform(0, 360),
                r.uniform(0.22, 0.5),
            )
        o = np.array([x + r.uniform(-1, 1) * w * 0.75, y + 2, z])
        p, n, t = strahl(o, (0, 1, 0))
        p = p[0]
        if r.random() < 0.55:
            g = r.uniform(0.12, 0.32)
            ding(
                f"hoehle_zapfen{r.integers(0, 5)}",
                p + [0, 0.3 * g, 0],
                r.uniform(0, 360),
                (g, g * r.uniform(0.6, 1.2), g),
            )
        if r.random() < 0.20:
            ding(
                f"hoehle_wurzel{r.integers(0, 2)}",
                p + [0, 0.05, 0],
                r.uniform(0, 360),
                r.uniform(0.22, 0.5),
                0,
                0,
                tags=["wurzel"],
            )
    for i, z in enumerate((92, 70, 60, 36)):
        p, n = wand(z, (-1) ** i, 0.4)
        ding(
            "hoehle_kristall0",
            p - n * 0.1,
            r.uniform(0, 360),
            0.55,
            name=f"kristall_s{i + 1}",
            tags=["kristall"],
            glow=1,
            light=dict(pos=[0, 0.5, 0], color=JADE, power=3.5, radius=0.25, range=9),
        )
    # Lampen auf dem Weg zum Tor
    for z, s in ((33, 1), (31, -1)):
        x = float(weg_x(z)) + s * (float(weg_w(z)) - 0.5)
        ding("hoehle_lampen1", (x, float(weg_y(z)), z), 90, 1.3, glow=1, tags=["lampen"], rt=False)
        licht((x, float(weg_y(z)) + 0.9, z), WARM, 9, 0.25, 13, 0.1)
    for z in (89, 82, 56, 50, 43):
        licht((float(weg_x(z)), float(weg_y(z)) + float(weg_h(z)) * 0.72, z), [0.42, 0.60, 0.80], 1.6, 0.8, 10)
    # Hüllen: Wände und Decke, damit weder Held noch Kamera in den Fels geraten
    zs = np.arange(27.5, 104, 1.5)
    for z in zs:
        x, w, y, h = float(weg_x(z)), float(weg_w(z)), float(weg_y(z)), float(weg_h(z))
        dx = float(weg_x(z + 0.75) - weg_x(z - 0.75)) / 1.5
        yaw = np.degrees(np.arctan(dx))
        c = np.cos(np.arctan(dx))
        q = np.array([c, 0, -np.sin(np.arctan(dx))])
        for s in (-1, 1):
            p = np.array([x, 0, z]) + q * s * (w * 0.90 + 0.6 - 0.0)
            huelle("box", (0.6, h * 0.5, 1.0), (p[0], y + h * 0.5, p[2]), yaw)
        huelle("box", (w + 1.0, 0.6, 1.0), (x, y + h * 0.93 + 0.5, z), yaw)
