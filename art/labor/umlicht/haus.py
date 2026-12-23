"""Häuser der Laborszene `umlicht`: ein Raum hinter 10 cm dicken Bohlen, ohne Fenster, daneben eine gekalkte Stube mit
drei Fenstern (Mitte der Wand, eines ohne Scheibe), und ihre Tür.
Prüfstein für Licht, das durch dünne Wände dringt. Aufruf im Projektordner: python art/labor/umlicht/haus.py"""

import os, sys

HIER = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HIER, "..", ".."), os.path.join(HIER, "..", "einstellungen")]
import leise
import numpy as np
import skraw
from formen import quader, zusammen

ZIEL = os.path.join(HIER, "..", "..", "..", "games", "labor", "models")
LANG, TIEF, HOCH, DICK = 6.4, 5.2, 2.7, 0.1  # innen x, z, Höhe der Wand; Dicke
TUER, TUER_H = 1.15, 2.1  # Öffnung in der Wand bei −x
FENSTER = [1.3, 0.95, 2.05]  # Breite, Unterkante, Oberkante


def teil(stoff, koerper, rng, moos=0.0):
    p, n, t = zusammen(koerper)
    f = np.zeros((len(p), 4))
    f[:, 0] = 0.75 + 0.25 * np.clip(p[:, 1] / 0.8, 0, 1)
    k = rng.random(len(koerper)).repeat([len(q[0]) for q in koerper])
    f[:, 2] = k
    f[:, 3] = moos * np.clip(1 - p[:, 1] / 0.5, 0, 1)
    return skraw.Part(stoff, p, n, t, col=f)


def bohlen(rng, a, b, fest, achse, unten, oben):
    """Stehende Bohlen von a bis b, sie greifen 2 cm übereinander. `achse`: 0 = Wand läuft in x, 2 = in z"""
    out, s = [], a
    while s < b - 1e-6:
        w = min(rng.uniform(0.2, 0.32), b - s)
        if b - s - w < 0.12:
            w = b - s
        d = DICK * rng.uniform(0.92, 1.0)
        m = [0, (unten + oben) / 2, 0]
        h = [0, (oben - unten) / 2, 0]
        m[achse], m[2 - achse] = s + w / 2, fest
        h[achse], h[2 - achse] = w / 2 + 0.02, d / 2
        out.append(quader(m, h, 0.008, rng, 0.004))
        s += w
    return out


def mit_fenster(rng, halb, fest, achse):
    """Wand von −halb bis halb mit einem Fenster in der Mitte"""
    b, unten, oben = FENSTER
    out = bohlen(rng, -halb, -b / 2, fest, achse, 0, HOCH) + bohlen(rng, b / 2, halb, fest, achse, 0, HOCH)
    return out + bohlen(rng, -b / 2, b / 2, fest, achse, 0, unten) + bohlen(rng, -b / 2, b / 2, fest, achse, oben, HOCH)


def rahmen(rng, fest, achse, kreuz):
    b, unten, oben = FENSTER
    m, h = (unten + oben) / 2, (oben - unten) / 2

    def holz(a, y, ha, hy, d):
        p, q = [0, y, 0], [0, hy, 0]
        p[achse], p[2 - achse], q[achse], q[2 - achse] = a, fest, ha, d
        return quader(p, q, 0.008, rng, 0.003)

    out = [holz(s * b / 2, m, 0.05, h + 0.05, 0.08) for s in (-1, 1)]
    out += [holz(0, unten, b / 2 + 0.12, 0.05, 0.11), holz(0, oben, b / 2 + 0.05, 0.05, 0.08)]
    if kreuz:
        out += [holz(0, m, 0.02, h, 0.03), holz(0, m, b / 2, 0.02, 0.03)]
    return out


def haus(name="umlicht_haus", holz="umlicht_bohle", stube=False):
    rng = np.random.default_rng(5)
    x, z = LANG / 2, TIEF / 2
    glatt = lambda h, f, a: bohlen(rng, -h, h, f, a, 0, HOCH)
    seite = (lambda h, f, a: mit_fenster(rng, h, f, a)) if stube else glatt
    wand = seite(x, -z, 0) + seite(x, z, 0) + seite(z, x, 2)
    wand += bohlen(rng, -z, -TUER / 2, -x, 2, 0, HOCH) + bohlen(rng, TUER / 2, z, -x, 2, 0, HOCH)
    wand += bohlen(rng, -TUER / 2, TUER / 2, -x, 2, TUER_H, HOCH)
    # Giebel bis unters Dach
    for s in (-1, 1):
        for k in range(12):
            y = HOCH + k * 0.17
            halb = z * (1 - k / 12) + 0.15
            wand.append(quader([s * x, y + 0.08, 0], [DICK / 2, 0.095, halb], 0.006, rng, 0.003))
    balken = []
    for sx in (-1, 1):
        for sz in (-1, 1):
            balken.append(quader([sx * x, HOCH / 2, sz * z], [0.12, HOCH / 2 + 0.02, 0.12], 0.02, rng, 0.01))
    for sz in (-1, 1):
        balken.append(quader([0, HOCH, sz * z], [x + 0.35, 0.11, 0.11], 0.02, rng, 0.01))
    for bx in np.linspace(-x + 0.9, x - 0.9, 4):
        balken.append(quader([bx, HOCH + 0.05, 0], [0.09, 0.11, z + 0.1], 0.02, rng, 0.012))
    for sz in (-1, 1):
        balken.append(quader([-x, TUER_H / 2, sz * (TUER / 2 + 0.07)], [0.1, TUER_H / 2, 0.08], 0.015, rng, 0.006))
    balken.append(quader([-x, TUER_H + 0.07, 0], [0.11, 0.08, TUER / 2 + 0.22], 0.015, rng, 0.008))
    if stube:
        balken += rahmen(rng, -z, 0, True) + rahmen(rng, z, 0, True) + rahmen(rng, x, 2, False)
    # Dach: Bretterlagen von der Traufe zum First, jede deckt die untere
    dach, reihen = [], 11
    hoch = 12 * 0.17 + 0.12
    laenge = np.hypot(z + 0.45, hoch)
    nick = np.arctan2(hoch, z + 0.45)
    for s in (-1, 1):
        for r in range(reihen):
            a = -x - 0.4
            while a < x + 0.4:
                w = min(rng.uniform(0.3, 0.55), x + 0.4 - a)
                halb = [w / 2 + 0.012, 0.022, laenge / reihen / 2 + 0.06]
                p, n, t = quader([a + w / 2, 0, 0], halb, 0.005, rng, 0.006)
                c, q = np.cos(nick + 0.06), np.sin(nick + 0.06)
                dreh = np.array([[1, 0, 0], [0, c, -s * q], [0, s * q, c]])
                u = (r + 0.5) / reihen
                ort = np.array([0, HOCH + 0.12 + hoch * u, s * (z + 0.45) * (1 - u)])
                dach.append((p @ dreh.T + ort, n @ dreh.T, t))
                a += w
    dach.append(quader([0, HOCH + hoch + 0.13, 0], [x + 0.45, 0.06, 0.14], 0.02, rng, 0.01))
    brett = [x, 0.035, TIEF / 40 - 0.003]
    diele = [quader([0, -0.03, -z + (k + 0.5) * TIEF / 20], brett, 0.004, rng, 0.002) for k in range(20)]
    sockel = [quader([0, -0.45, 0], [x + 0.14, 0.4, z + 0.14], 0.05)]
    sockel += [quader([-x - 0.45, -0.18 - 0.2, 0], [0.4, 0.22, 0.95], 0.03, rng, 0.01)]
    sockel += [quader([-x - 1.0, -0.36 - 0.2, 0], [0.4, 0.22, 1.1], 0.03, rng, 0.012)]
    b, unten, oben = FENSTER
    glas = [quader([0, (unten + oben) / 2, s * z], [b / 2, (oben - unten) / 2, 0.004], 0.001) for s in (-1, 1)]
    skraw.write(
        os.path.join(ZIEL, name + ".skraw"),
        [
            teil(holz, wand, rng),
            teil("umlicht_balken", balken, rng),
            teil("umlicht_dach", dach, rng),
            teil("umlicht_diele", diele, rng),
            teil("stone", sockel, rng, 0.8),
        ]
        + ([teil("umlicht_scheibe", glas, rng)] if stube else []),
    )


def tuer():
    """Hängt am Nullpunkt, reicht nach +z"""
    rng = np.random.default_rng(8)
    b = (TUER - 0.02) / 4
    brett, quer = [0.028, TUER_H / 2 - 0.01, b / 2 + 0.004], [0.022, 0.07, TUER / 2 - 0.06]
    blatt = [quader([0, TUER_H / 2, (k + 0.5) * b], brett, 0.006, rng, 0.002) for k in range(4)]
    leiste = [quader([-0.045, y, TUER / 2], quer, 0.008, rng, 0.002) for y in (0.35, 1.05, 1.75)]
    ring = [quader([-0.075, 1.02, TUER - 0.12], [0.02, 0.06, 0.018], 0.008)]
    skraw.write(
        os.path.join(ZIEL, "umlicht_tuer.skraw"),
        [teil("umlicht_balken", blatt, rng), teil("umlicht_bohle", leiste, rng), teil("umlicht_eisen", ring, rng)],
    )


def fackel():
    """Stab mit Pechkopf, der Griff liegt am Nullpunkt"""
    rng = np.random.default_rng(3)
    stab = [quader([0, 0.16, 0], [0.018, 0.30, 0.018], 0.008, rng, 0.004)]
    dick = [0.036, 0.030, 0.024]
    kopf = [quader([0, 0.44 + 0.05 * k, 0], [d, 0.035, d], 0.01, rng, 0.006) for k, d in enumerate(dick)]
    skraw.write(
        os.path.join(ZIEL, "umlicht_fackel.skraw"),
        [teil("umlicht_balken", stab, rng), teil("umlicht_eisen", kopf, rng)],
    )


def tuch():
    """Rotes Tuch an der Wand: Seine Farbe muss auf die Wand daneben fallen, auch wenn niemand hinsieht"""
    rng = np.random.default_rng(4)
    skraw.write(
        os.path.join(ZIEL, "umlicht_tuch.skraw"),
        [teil("umlicht_rot", [quader([0, 1.35, 0], [0.85, 0.85, 0.012], 0.01, rng, 0.01)], rng),
         teil("umlicht_balken", [quader([0, 2.22, 0], [0.95, 0.03, 0.03], 0.01, rng, 0.005)], rng)],
    )


if __name__ == "__main__":
    haus()
    haus("umlicht_stube", "umlicht_kalk", True)
    tuer()
    fackel()
    tuch()
