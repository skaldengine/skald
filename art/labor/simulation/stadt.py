"""Straßen, Plätze, Zonen und die Stadtmauer.  python art/labor/simulation/stadt.py
Schreibt games/labor/sims/simulation/plan.toml und games/labor/scenes/simulation/mauer.toml"""

import os
import numpy as np
from form import P, ZIEL, rausche
from land import BREIT, fluss, hoehe

MITTE = np.array([0.0, -55.0])
RINGE = [46, 79, 111, 143, 175, 207, 239, 271, 303, 335, 367]
MAUER = 398.0
LAND = [520, 660]
KAI = BREIT + 13.0
WEIT = 800.0


def ort(R, w):
    """Punkt auf dem Ring R beim Winkel w (Grad). Kein Ring ist rund"""
    a = np.radians(w)
    k = 1 + 0.055 * np.sin(2 * a + 0.6) + 0.03 * np.sin(3 * a + 2.1)
    x, y = np.cos(a), np.sin(a)
    r = R * k + 5.5 * rausche(x * 2.3 + R / 90, y * 2.3 - R / 70, 11)
    return MITTE + r * np.array([x, y])


def dist(p):
    """Abstand von der Mitte des Flusses, mit Vorzeichen: südlich ist positiv"""
    return (p[1] - fluss(p[0])) * 0.94


def ohne_fluss(p):
    """In Stücke schneiden, die am Kai enden"""
    p = np.asarray(p)
    d = np.array([abs(dist(q)) - KAI for q in p])
    teile, jetzt = [], []
    for i in range(len(p)):
        if i and (d[i] > 0) != (d[i - 1] > 0):
            t = d[i - 1] / (d[i - 1] - d[i])
            q = p[i - 1] + (p[i] - p[i - 1]) * t
            if d[i] > 0:
                jetzt = [q]
            else:
                teile.append(jetzt + [q])
                jetzt = []
        if d[i] > 0:
            jetzt.append(p[i])
    if len(jetzt) > 1:
        teile.append(jetzt)
    return [np.array(t) for t in teile if len(t) > 1 and laenge(t) > 24]


def laenge(p):
    p = np.asarray(p)
    return np.linalg.norm(np.diff(p, axis=0), axis=1).sum()


def lichte(p, alle=22):
    """Weniger Punkte, Enden bleiben"""
    p = np.asarray(p)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    q = np.linspace(0, s[-1], max(round(s[-1] / alle), 1) + 1)
    return np.stack([np.interp(q, s, p[:, 0]), np.interp(q, s, p[:, 1])], 1)


strassen, zonen, haeuser, mauer = [], [], [], []
belegt = []  # Punkte aller Straßen, dicht


def strasse(art, p, alle=22):
    """Aufnehmen, was nicht schon auf einer früheren Straße liegt"""
    p = lichte(p, 3)
    dicht = np.concatenate(belegt) if belegt else []
    nah = np.array([len(dicht) > 0 and np.abs(dicht - (q[0] + 1j * q[1])).min() < 7 for q in p])
    grenze = np.flatnonzero(np.diff(np.concatenate([[False], nah, [False]]).astype(int)))
    doppelt = np.zeros(len(p), bool)
    for a, b in zip(grenze[::2], grenze[1::2]):
        # Eine Kreuzung ist kurz, erst was länger nebeneinander läuft, fällt weg. Die Enden bleiben als Anschluss
        if b - a > 6:
            doppelt[a + 1 : b - 1] = True
    grenze = np.flatnonzero(np.diff(np.concatenate([[True], doppelt, [True]]).astype(int)))
    for a, b in zip(grenze[::2], grenze[1::2]):
        if laenge(p[a:b]) > 20:
            strassen.append((art, lichte(p[a:b], alle)))
            belegt.append(p[a:b, 0] + 1j * p[a:b, 1])


def neu(pfad, zeilen):
    """Erst daneben schreiben, dann tauschen: Die alte Datei kann noch woanders hängen"""
    with open(pfad + ".neu", "w", encoding="utf8", newline="\n") as f:
        f.write("\n".join(zeilen) + "\n")
    os.replace(pfad + ".neu", pfad)


def speiche(w, von, bis, bruecke=False):
    """Straße nach außen, leicht gewunden"""
    r = np.arange(von, bis + 0.1, 3.0)
    p = np.array([ort(q, w + 3.0 * np.sin(q / 95 + w)) for q in r])
    return [p] if bruecke else ohne_fluss(p)


def plan():
    # Hauptstraßen zuerst: Sie tragen den Verkehr
    haupt = [2, 47, 90, 133, 181, 226, 270, 315]
    for w in haupt:
        for i, t in enumerate(speiche(w, RINGE[0], WEIT if w != 90 else 640, w == 90)):
            strasse("street", t)
    # Über den Platz, zwischen Kirche und Markt hindurch
    quer = [ort(RINGE[0], 90), MITTE + [-1.8, 14], MITTE + [-1.8, -20], ort(RINGE[0], 270)]
    strassen.append(("alley", np.array(quer)))
    # Kai auf beiden Seiten, so weit die Mauer reicht
    for s in (-1, 1):
        x = np.arange(-352, 353, 4.0)
        q = np.array([[a, fluss(a) + s * KAI / 0.94] for a in x])
        q = np.array([a for a in q if np.linalg.norm(a - MITTE) < MAUER * (0.97 if s < 0 else 1.0)])
        strasse("quay", q, 26)
    for k, R in enumerate(RINGE):
        w = np.arange(0, 361, 1.5)
        p = np.array([ort(R, a) for a in w])
        p[-1] = p[0]
        for t in ohne_fluss(p):
            strasse("street" if k in (0, 5) else "lane", t, 20)
    # Dazwischen Gassen, je weiter außen, desto mehr
    for i, w in enumerate(haupt):
        n = haupt[(i + 1) % 8] + (360 if i == 7 else 0)
        for t in speiche((w + n) / 2, RINGE[2], RINGE[-1]):
            strasse("lane", t)
        for f in (0.26, 0.74):
            for t in speiche(w + (n - w) * f, RINGE[6], RINGE[-1]):
                strasse("lane", t)
    for R in LAND:
        p = np.array([ort(R, a) for a in np.arange(0, 361, 1.5)])
        p[-1] = p[0]
        for t in ohne_fluss(p):
            strasse("track", t, 34)
    kreis = lambda R, n=48: [ort(R, a) for a in np.arange(0, 360, 360 / n)]
    zonen.append(("land", kreis(WEIT - 20)))
    zonen.append(("town", kreis(MAUER - 5)))
    zonen.append(("none", kreis(RINGE[0] - 4, 24)))
    haeuser.extend(
        [
            ("church", MITTE + [-18, 2], 4),
            ("market", MITTE + [17, -13], 2),
            ("market", MITTE + [17, 12], 184),
            ("well", MITTE + [4.2, 0], 0),
        ]
    )
    for w in (181, 2, 270):
        haeuser.append(("toll", ort(MAUER + 24, w + 2), None))


def stelle_mauer():
    """Mauerstücke, Türme und Tore auf dem Ring, wo Straßen durchgehen"""
    w = np.arange(0, 360, 0.25)
    p = np.array([ort(MAUER, a) for a in w])
    tore = []
    for art, q in strassen:
        if art == "street" and laenge(q) > 300:
            f = lichte(q, 2)
            r = np.array([np.linalg.norm(p - a, axis=1).min() for a in f])
            i = r.argmin()
            if r[i] < 2:
                d = f[min(i + 1, len(f) - 1)] - f[max(i - 1, 0)]
                tore.append((f[i], np.degrees(np.arctan2(-d[0], -d[1]))))
    for q, yaw in tore:
        mauer.append(("tor", q, yaw))
    frei = lambda q: all(np.linalg.norm(q - t[0]) > 6.4 for t in tore) and abs(dist(q)) > BREIT + 7
    L = 9.0
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    n = int(s[-1] / L)
    ecken = [
        np.array([np.interp(s[-1] * i / n, s, p[:, 0]), np.interp(s[-1] * i / n, s, p[:, 1])]) for i in range(n + 1)
    ]
    for i, (a, b) in enumerate(zip(ecken[:-1], ecken[1:])):
        m, d = (a + b) / 2, b - a
        if not (frei(a) and frei(b) and frei(m)):
            for q in (a, b):
                if abs(BREIT + 7 - abs(dist(q))) < 9 and frei(q):
                    mauer.append(("turm", q, 0))
            continue
        mauer.append(("mauer", m, np.degrees(np.arctan2(-d[1], d[0]))))
        if i % 7 == 3:
            mauer.append(("turm", a, np.degrees(np.arctan2(-d[1], d[0]))))


def schreibe():
    z = ["# Written by art/labor/simulation/stadt.py"]
    r = lambda p: "[" + ", ".join(f"[{a:.1f}, {b:.1f}]" for a, b in p) + "]"
    for art, p in strassen:
        z += ["[[start.road]]", f'kind = "{art}"', f"points = {r(p)}"]
    for art, p in zonen:
        z += ["[[start.zone]]", f'kind = "{art}"', f"area = {r(p)}"]
    for art, p, yaw in haeuser:
        z += ["[[start.building]]", f'kind = "{art}"', f"pos = [{p[0]:.1f}, {p[1]:.1f}]"]
        z += [f"yaw = {yaw}"] if yaw is not None else []
    o = os.path.join(ZIEL, "sims", "simulation")
    os.makedirs(o, exist_ok=True)
    neu(os.path.join(o, "plan.toml"), z)
    z = ["# The town wall. Written by art/labor/simulation/stadt.py"]
    for art in ("mauer", "turm", "tor"):
        z += ["[[place]]", f'model = "{P}stadt{art}"' if art != "tor" else f'model = "{P}tor"', 'rows = """']
        z += [f"{p[0]:.2f} {hoehe(p[0], p[1]) - 0.1:.2f} {p[1]:.2f} {yaw:.1f}" for a, p, yaw in mauer if a == art]
        z += ['"""']
    o = os.path.join(ZIEL, "scenes", "simulation")
    os.makedirs(o, exist_ok=True)
    neu(os.path.join(o, "mauer.toml"), z)
    km = sum(laenge(p) for a, p in strassen if a != "track") / 1000
    print(len(strassen), "Straßen", round(km, 1), "km in der Stadt,", len(mauer), "Teile der Mauer")


def bild(f):
    from PIL import Image, ImageDraw

    b = Image.new("RGB", (1300, 1300), (92, 120, 70))
    d = ImageDraw.Draw(b)
    q = lambda p: tuple(np.asarray(p) * 0.75 + 650)
    x = np.arange(-870, 871, 10.0)
    d.line([q((a, fluss(a))) for a in x], fill=(70, 110, 140), width=int(BREIT * 1.5))
    grau = (210, 210, 210)
    farbe = dict(street=(230, 220, 190), lane=(200, 185, 160), quay=grau, alley=grau, track=(170, 140, 90))
    for art, p in strassen:
        d.line(
            [q(a) for a in p],
            fill=farbe[art],
            width=5 if art == "street" else 3,
        )
    for a, p, _ in mauer:
        x, y = q(p)
        r = dict(mauer=2, turm=5, tor=6)[a]
        d.rectangle([x - r, y - r, x + r, y + r], fill=(60, 50, 50) if a != "tor" else (200, 40, 30))
    for a, p, _ in haeuser:
        x, y = q(p)
        d.rectangle([x - 6, y - 6, x + 6, y + 6], fill=(150, 50, 40))
    b.save(f)


if __name__ == "__main__":
    import sys

    plan()
    stelle_mauer()
    schreibe()
    if len(sys.argv) > 1:
        bild(sys.argv[1])
