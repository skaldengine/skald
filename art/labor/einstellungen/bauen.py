"""Laborszene „einstellungen“: Hof mit Wasserbecken, Armillarsphäre aus Messing, Kugelreihe, Feuerschalen, Gelände.
python art/labor/einstellungen/bauen.py            alles nach games/labor/{models,textures} und einstellungen.hgt"""

import os, struct, sys
import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path[:0] = [HIER, os.path.join(WURZEL, "art")]
import skraw
from formen import drehen, gitter, glatt, kippen, kugel, quader, reif, zusammen
from texturen import alle as texturen

ZIEL = os.path.join(WURZEL, "games", "labor")
rng = np.random.default_rng(5)


def teil(stoff, g, ao=1.0, maske=0.0, bunt=None):
    p, n, t = g
    c = np.tile(np.array([1, 0, 0.5, 0], float), (len(p), 1))
    c[:, 0], c[:, 3] = ao, maske
    c[:, 2] = 0.5 if bunt is None else bunt
    return skraw.Part(stoff, p, n, t, col=c)


def schreibe(name, *teile):
    skraw.write(os.path.join(ZIEL, "models", f"einstellungen_{name}.skraw"), list(teile))


def viertel(name, stoff, steine, ao, maske, bunt):
    """Vier Netze nach Himmelsrichtung. Ab 9 m Halbmesser vergröbert die Engine das Strahlennetz wie Gelände"""
    ort = np.array([(g[0][:, 0].mean() > 0) * 2 + (g[0][:, 2].mean() > 0) for g in steine])
    for q in range(4):
        i = np.flatnonzero(ort == q)
        je = lambda w: np.concatenate([np.full(len(steine[k][0]), w[k]) for k in i])
        schreibe(f"{name}{q}", teil(stoff, zusammen([steine[k] for k in i]), ao, je(maske), je(bunt)))


INNEN, AUSSEN, HOF = 4.1, 4.75, 9.6


def hof():
    """Platten um das Becken, jede ein wenig anders hoch und schief, dazu der Rand mit zwei Stufen"""
    platten, moos, bunt = [], [], []
    y = -HOF
    while y < HOF - 0.05:
        tief = min(rng.uniform(0.75, 1.15), HOF - y)
        x = -HOF + rng.uniform(-0.3, 0)
        while x < HOF:
            breit = rng.uniform(0.8, 1.7)
            a, b = max(x, -HOF), min(x + breit, HOF)
            x += breit
            if b - a < 0.12:
                continue
            mx, my = (a + b) / 2, y + tief / 2
            if max(abs(mx), abs(my)) + 0.2 < AUSSEN - 0.35:
                continue
            h = rng.normal(0, 0.008)
            g = quader((0, 0, 0), ((b - a) / 2 - 0.012, 0.14, tief / 2 - 0.012), 0.014, rng, 0.006)
            platten.append(kippen(g, 0, rng.normal(0, 0.25), rng.normal(0, 0.25), (mx, -0.14 + h, my)))
            nah = max(0.0, 1 - (HOF - max(abs(mx), abs(my))) / 2.2)
            moos.append(np.clip(rng.uniform(-0.2, 0.5) + nah * 0.6, 0, 1))
            bunt.append(rng.uniform(0.1, 0.9))
        y += tief
    viertel("hof", "einstellungen_stein", platten, 1.0, moos, bunt)
    unten = quader((0, -0.62, 0), (HOF - 0.05, 0.42, HOF - 0.05), 0.03)
    schreibe("sohle", teil("einstellungen_stein", unten, 0.5, 0.6))
    rand = []
    for k in range(2):
        rand += mauer(HOF + 0.32 * (k + 1), 0.36, -0.17 * (k + 1), 0.17, 1.3)
    viertel("stufen", "einstellungen_stein", rand, 0.95, [0.55] * len(rand), rng.uniform(0.2, 0.8, len(rand)))


def mauer(a, dick, oben, hoch, lang):
    """Quadratischer Ring aus Blöcken: Außenkante a, Oberkante oben"""
    bl = []
    for s in range(4):
        x = -a
        while x < a - dick - 1e-3:
            l = min(rng.uniform(0.75, 1.25) * lang, a - dick - x)
            if a - dick - x - l < 0.3:
                l = a - dick - x
            h = (l / 2 - 0.006, hoch / 2, dick / 2)
            g = quader((x + l / 2, oben - hoch / 2 + rng.normal(0, 0.003), a - dick / 2), h, 0.016, rng, 0.004)
            bl.append(kippen(g, 90 * s))
            x += l
    return bl


def becken():
    wand = mauer(AUSSEN, AUSSEN - INNEN, 0.46, 0.13, 1.5)
    fuss = mauer(AUSSEN - 0.09, AUSSEN - INNEN - 0.12, 0.335, 0.46, 1.1)
    w = zusammen(wand + fuss)
    # Grund: Mosaik aus kleinen Platten in Kreisen
    boden = []
    for ring in range(1, 13):
        r = ring * 0.46
        n = max(6, int(2 * np.pi * r / 0.44))
        for k in range(n):
            a = 2 * np.pi * (k + ring * 0.37) / n
            x, z = np.cos(a) * r, np.sin(a) * r
            if max(abs(x), abs(z)) > INNEN + 0.1:
                continue
            q = quader((0, 0, 0), (np.pi * r / n - 0.01, 0.05, 0.215), 0.012, rng, 0.003)
            boden.append(kippen(q, 90 - np.degrees(a), 0, 0, (x, -0.27 + rng.normal(0, 0.004), z)))
    farbe = rng.uniform(0, 1, len(boden))
    viertel("grund", "einstellungen_grund", boden, 0.9, (farbe > 0.62) * 1.0, farbe)
    grund = quader((0, -0.36, 0), (INNEN + 0.1, 0.05, INNEN + 0.1), 0.01)
    schreibe("boden", teil("einstellungen_grund", grund, 0.6, 0.0))
    schreibe(
        "becken",
        teil("einstellungen_stein", w, 1.0, 0.25, rng.uniform(0.2, 0.8, len(w[0]) // 132).repeat(132)),
    )


def sockel():
    p = [(0.0, -0.3), (1.02, -0.3), (1.02, 0.1), (0.98, 0.14), (0.84, 0.16), (0.78, 0.2), (0.76, 0.26), (0.7, 0.3)]
    p += [(0.62, 0.34), (0.58, 0.42), (0.56, 0.9), (0.6, 0.96), (0.68, 1.0), (0.72, 1.04), (0.74, 1.1), (0.72, 1.16)]
    p += [(0.68, 1.18), (0.3, 1.2), (0.0, 1.2)]
    s = drehen(p, 96, kantig=8)
    # Messingfuß und Gabel, die den Horizontring hält
    f = [(0.0, 1.18), (0.34, 1.18), (0.36, 1.2), (0.36, 1.23), (0.33, 1.25), (0.2, 1.27), (0.12, 1.32), (0.085, 1.4)]
    f += [(0.075, 1.5), (0.1, 1.53), (0.11, 1.56), (0.1, 1.59), (0.07, 1.62), (0.0, 1.63)]
    fuss = [drehen(f, 48)]
    for k in range(4):
        w = np.linspace(0, np.pi / 2, 28)
        bahn = np.stack([np.sin(w) * 1.72, 3.32 - np.cos(w) * 1.72, 0 * w], 1)
        fuss.append(kippen(rohr(bahn, 0.034 + 0.012 * np.cos(np.linspace(0, 7, 28)) ** 2), 45 + 90 * k))
    m = zusammen(fuss)
    schreibe("sockel", teil("einstellungen_stein", s, 1.0, 0.12), teil("einstellungen_messing", m, 1.0, 0.45))


def rohr(bahn, r, n=14):
    t = np.gradient(bahn, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    z = np.array([0, 0, 1.0])
    b = np.cross(t, z)
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    k = np.cos(w)[None, :, None] * b[:, None] + np.sin(w)[None, :, None] * z
    p = bahn[:, None] + k * np.broadcast_to(np.atleast_1d(r), (len(bahn),))[:, None, None]
    tr = gitter(p, zu_v=True)
    p, k = p.reshape(-1, 3), k.reshape(-1, 3)
    f = np.cross(p[tr[:, 1]] - p[tr[:, 0]], p[tr[:, 2]] - p[tr[:, 0]])
    if (f * k[tr[:, 0]]).sum() < 0:
        tr = tr[:, ::-1]
    return p, k, tr


def ringe():
    """Der Horizont steht fest, die anderen drehen sich um ihre Achsen"""
    schreibe("horizont", teil("einstellungen_messing", reif(1.72, 0.05, 0.17, 0.008, 220), 1.0, 0.35))
    for i, (r, b) in enumerate(((1.52, 0.13), (1.36, 0.11), (1.21, 0.15))):
        g = [reif(r, b, 0.026, 0.006, 200, kerben=180, tief=0.003)]
        # Zapfen an zwei Seiten
        for s in (-1, 1):
            z = drehen([(0, -0.07), (0.03, -0.07), (0.034, -0.05), (0.034, 0.05), (0.03, 0.07), (0, 0.07)], 20)
            g.append(kippen(z, 0, 0, 90, (s * (r + 0.02), 0, 0)))
        schreibe(f"ring{i}", teil("einstellungen_messing", zusammen(g), 1.0, 0.2 + 0.15 * i))
    k = kugel(0.46, 96)
    a = [drehen([(0, -1.2), (0.012, -1.2), (0.012, 1.2), (0, 1.2)], 12)]
    a += [reif(0.475, 0.03, 0.02, 0.004, 120), kippen(reif(0.475, 0.03, 0.02, 0.004, 120), 0, 90, 0)]
    schreibe("kern", teil("einstellungen_glut", k), teil("einstellungen_messing", zusammen(a), 1.0, 0.3))


def kugeln():
    fuss = [(0, 0), (0.24, 0), (0.25, 0.015), (0.25, 0.09), (0.235, 0.105), (0.17, 0.12), (0.15, 0.16), (0.15, 0.5)]
    fuss += [(0.17, 0.54), (0.21, 0.56), (0.22, 0.58), (0.22, 0.63), (0.205, 0.645), (0.12, 0.65)]
    fuss += [(0.1, 0.63), (0, 0.62)]
    s = drehen(fuss, 72, kantig=8)
    for i in range(5):
        p, n, t = kugel(0.27, 96)
        k = teil(f"einstellungen_kugel{i}", (p + [0, 0.89, 0], n, t))
        schreibe(f"kugel{i}", teil("einstellungen_stein", s, 1.0, 0.1), k)


def schale():
    p = [(0.0, 0.0), (0.2, 0.0), (0.21, 0.02), (0.2, 0.045), (0.1, 0.08), (0.075, 0.16), (0.09, 0.22), (0.2, 0.28)]
    p += [(0.36, 0.38), (0.44, 0.5), (0.455, 0.53), (0.45, 0.55), (0.43, 0.55), (0.415, 0.52), (0.33, 0.41)]
    p += [(0.18, 0.33), (0.0, 0.31)]
    kohle = []
    for _ in range(46):
        a, r = rng.uniform(0, 2 * np.pi), 0.31 * np.sqrt(rng.uniform())
        q = quader((0, 0, 0), rng.uniform(0.03, 0.065, 3), 0.012, rng, 0.012)
        um = (np.cos(a) * r, 0.42 + 0.05 * rng.uniform() - r * 0.1, np.sin(a) * r)
        kohle.append(kippen(q, *rng.uniform(0, 180, 3), um))
    k = zusammen(kohle)
    schreibe("schale", teil("einstellungen_messing", drehen(p, 72), 0.9, 0.8), teil("einstellungen_kohle", k, 0.8))


def hoehe():
    """Kuppe mit ebenem Platz, dahinter fällt das Land in ein Tal"""
    n, schritt = 385, 0.75
    a = -(n // 2) * schritt
    x, z = np.meshgrid(a + np.arange(n) * schritt, a + np.arange(n) * schritt, indexing="ij")
    r = np.hypot(x * 0.9, z)
    h = np.zeros((n, n))
    for lang, stark in ((95, 6.0), (41, 2.6), (17, 0.9), (7, 0.28), (3.1, 0.09)):
        for _ in range(5):
            w, ph = rng.uniform(0, 2 * np.pi, 2)
            k = 2 * np.pi / lang * rng.uniform(0.8, 1.2)
            h += stark / 5**0.5 * np.sin((x * np.cos(w) + z * np.sin(w))* k + ph)
    frei = np.clip((r - 13.5) / 26, 0, 1)
    frei = frei * frei * (3 - 2 * frei)
    fern = np.clip((r - 40) / 90, 0, 1)
    h = h * (0.05 + frei * 0.95) - frei * 5.0 - fern * 9.0 - 0.33
    quad = np.maximum(np.abs(x), np.abs(z))
    h = np.where(quad < 10.1, -0.9, h)
    with open(os.path.join(ZIEL, "einstellungen.hgt"), "wb") as f:
        f.write(b"SKHF" + struct.pack("<Iff", n, a, schritt) + h.astype("<f4").tobytes())
    # Das Netz dazu: innen fein, außen grob
    e = np.concatenate([np.arange(-142, -30, 2.0), np.arange(-30, 30, 0.5), np.arange(30, 142.1, 2.0)])
    i = (e - a) / schritt
    u, v = np.meshgrid(i, i, indexing="ij")
    u0, v0 = np.minimum(u.astype(int), n - 2), np.minimum(v.astype(int), n - 2)
    fu, fv = u - u0, v - v0
    quer = lambda s: h[u0, v0 + s] * (1 - fu) + h[u0 + 1, v0 + s] * fu
    y = quer(0) * (1 - fv) + quer(1) * fv
    px, pz = np.meshgrid(e, e, indexing="ij")
    pos = np.stack([px, y, pz], -1)
    t = gitter(pos)[:, ::-1]
    pos = pos.reshape(-1, 3)
    c = np.tile(np.array([1, 0, 0, 0], float), (len(pos), 1))
    weg = np.maximum(np.abs(pos[:, 0]), np.abs(pos[:, 2])) - 11.0
    c[:, 1] = np.clip(1 - np.abs(weg) / 1.6, 0, 1) * 0.8
    schreibe("land", skraw.Part("ground", pos, glatt(pos, t), t, col=c))


if __name__ == "__main__":
    for f in (hof, becken, sockel, ringe, kugeln, schale, hoehe):
        f()
    texturen(os.path.join(ZIEL, "textures"))
