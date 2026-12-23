"""Stürmische Küste der Szene `wasser_kueste`: Bucht mit Kiesstrand, Klippen, Felsen in der Brandung, Leuchtturm.
python art/labor/wasser/kueste.py -> games/labor/models/wasser_{kueste,turm}.skraw, games/labor/wasser_kueste.hgt

Das Meer liegt im Norden (−z), der Strand bei z = 12."""

from netz import *

rng = np.random.default_rng(21)
# Felsen in der Brandung: x, z, Radius, Höhe über der Sohle
FELSEN = [
    (-17, -14, 5.5, 6.4),
    (-24, -30, 7.0, 11.5),
    (15, -24, 5.0, 7.6),
    (24, -9, 6.0, 5.6),
    (6, -44, 6.0, 9.6),
    (-9, -5, 2.6, 2.6),
    (9, -8, 2.2, 2.9),
    (-3, -20, 2.8, 4.4),
    (31, -36, 8.0, 14.0),
]


def s(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def kante(X, Z):
    """Wo die Klippen beginnen: links und rechts der Bucht, dahinter schließt ein Hang"""
    n = fbm(np.stack([X * 0 + 3, Z * 0.05, np.sign(X) * 5], -1).reshape(-1, 3), 4).reshape(X.shape)
    return 34 + 9 * n + np.clip(-Z - 20, 0, 60) * 0.45


def kueste(X, Z):
    P = np.stack([X, X * 0, Z], -1).reshape(-1, 3)
    r = fbm(P * 0.05, 5, 2).reshape(X.shape)
    f = fbm(P * 0.34, 5, 5).reshape(X.shape)
    grat = 1 - np.abs(fbm(P * 0.13, 5, 8)).reshape(X.shape) * 1.6
    # Meeresboden, Schorre und Strand
    boden_ = np.interp(
        Z, [-160, -95, -50, -22, -4, 6, 14, 22, 40], [-19, -12, -7.2, -3.4, -1.25, -0.15, 1.35, 2.7, 5.5]
    )
    h = (
        boden_
        + r * np.interp(Z, [-60, -10, 10, 30], [1.4, 0.55, 0.20, 1.0])
        + f * np.interp(Z, [-40, 0, 12, 30], [0.5, 0.22, 0.05, 0.3])
    )
    # Klippen
    d = np.abs(X) - kante(X, Z)
    wand = 17 + 5 * r + np.clip(d, 0, 60) * 0.12
    kl = wand * s(-1.5, 7.5, d + grat * 3.4) + grat * 2.2 * s(-2, 3, d) * s(16, 5, d)
    # Bänke und Klüfte: Das Gestein bricht in Stufen, dazwischen stehen Rippen
    fels = s(-3, 2, d + grat * 2)
    stufe = kl / 2.3 + 0.7 * r + 0.35 * f
    bank = (np.floor(stufe) + s(0.25, 0.85, stufe - np.floor(stufe)) - stufe) * 2.3
    kluft = 1 - np.abs(fbm(P * np.array([0.42, 1, 0.30]), 5, 13)).reshape(X.shape) * 2.2
    kl = kl + (bank * 0.62 + (kluft - 0.4) * 1.1) * s(0, 3, kl)
    h = h + (kl - h * s(0, 8, d)) * fels
    # Hang hinter dem Strand
    hang = s(20, 42, Z + 6 * r) * (15 + 5 * r) + f * 0.8 * s(20, 30, Z)
    h = np.maximum(h, np.where(Z > 14, hang + boden_ * 0.3, -99))
    for x, z, rad, hoch in FELSEN:
        a = np.hypot(X - x, (Z - z) * 1.15) / rad
        k = np.clip(1.25 - a - 0.32 * grat * 0.9 + 0.12 * f, 0, 1)
        sohle = np.interp(z, [-160, -95, -50, -22, -4, 6], [-19, -12, -7.2, -3.4, -1.25, -0.15])
        h = np.maximum(h, sohle - 0.5 + hoch * np.clip(k * 1.7, 0, 1) ** 0.62 + 0.5 * f * k + (kluft - 0.5) * 0.9 * k)
    return h


def turm():
    t = []
    y, k = 0.0, 0
    hoch = 13.0
    while y < hoch:
        h = 0.42
        r = 2.35 - 0.95 * (y / hoch) ** 0.8
        n = int(2 * np.pi * r / 0.85)
        w = (np.arange(n) + 0.5 * (k % 2)) / n * 2 * np.pi
        M = np.stack([np.cos(w) * (r - 0.2), np.full(n, y + h / 2), np.sin(w) * (r - 0.2)], 1)
        D = np.array([drehung(-np.degrees(a) + 90) for a in w]) @ wackel(n, 0.4, k)
        t.append(
            quader(
                "wasser_putz",
                M,
                [[np.pi * r / n - 0.004, h / 2 - 0.006, 0.22]],
                0.02,
                D,
                ao=0.95,
                rauh=0.006,
                seed=k + 1,
            )
        )
        y, k = y + h, k + 1
    t.append(rohr("wasser_moertel", [[0, 0, 0], [0, hoch, 0]], [1.95, 1.05], 24, ao=0.4))
    # Umgang, Laterne, Haube
    for y, r, d in ((hoch + 0.05, 2.0, 0.14), (hoch + 0.2, 1.85, 0.08)):
        t.append(rohr("wasser_quader", [[0, y - d, 0], [0, y + d, 0]], r, 40, rauh=0.01))
    w = np.linspace(0, 2 * np.pi, 41)
    for y, r in ((1.05, 0.022), (0.65, 0.014)):
        t.append(
            rohr(
                "wasser_eisen",
                np.stack([1.75 * np.cos(w), w * 0 + hoch + 0.2 + y, 1.75 * np.sin(w)], 1),
                r,
                7,
                zu=False,
            )
        )
    for a in w[:-1:2]:
        t.append(
            rohr(
                "wasser_eisen",
                [[1.75 * np.cos(a), hoch + 0.2, 1.75 * np.sin(a)], [1.75 * np.cos(a), hoch + 1.27, 1.75 * np.sin(a)]],
                0.018,
                7,
            )
        )
    t.append(rohr("wasser_quader", [[0, hoch + 0.2, 0], [0, hoch + 0.75, 0]], 1.05, 24, rauh=0.008))
    for a in w[:-1:5]:
        p = [np.cos(a), 0, np.sin(a)]
        t.append(balken("wasser_eisen", [p[0], hoch + 0.7, p[2]], [p[0], hoch + 2.35, p[2]], 0.07, 0.07))
    t.append(rohr("wasser_lampe", [[0, hoch + 1.05, 0], [0, hoch + 1.95, 0]], 0.42, 24))
    y = np.array([2.3, 2.38, 2.7, 3.0, 3.2, 3.32, 3.7])
    t.append(rohr("wasser_eisen", np.stack([y * 0, hoch + y, y * 0], 1), [1.25, 1.28, 1.0, 0.62, 0.25, 0.05, 0.03], 28))
    return t


def alles():
    hoehenkarte("wasser_kueste.hgt", 641, -160.0, 0.5, kueste)
    fein = np.arange(-60, 60.01, 0.4)
    x = np.concatenate([np.arange(-160, -60, 1.6), fein, np.arange(61.6, 160.1, 1.6)])
    z = np.concatenate([np.arange(-160, -56, 1.6), np.arange(-56, 44.01, 0.4), np.arange(45.6, 160.1, 1.6)])

    def farbe(X, Z):
        P = np.stack([X * 0.25, X * 0, Z * 0.25], -1).reshape(-1, 3)
        n = fbm(P, 4, 3).reshape(X.shape)
        h = kueste(X, Z)
        kies = np.clip(1.15 - s(2.4, 4.6, h + n * 1.2), 0, 1)
        return np.stack([kies, np.clip(0.4 + n, 0, 1) * (1 - kies), X * 0], -1)

    schreibe("kueste", [boden("wasser_strand", kueste, x, z, farbe)])
    schreibe("turm", turm())


if __name__ == "__main__":
    alles()
