"""Was an der Schleuse steht und sich bewegt: Tore, Ketten, Gerüste, Steg, Poller, Hebel."""

from netz import *

SOHLE = -2.6
rng = np.random.default_rng(4)


def tor(breit, y0, y1):
    """Hubtor aus Bohlen mit Eisenbändern. Ursprung unten in der Mitte"""
    h, teile = y1 - y0, []
    x = -breit / 2
    k = 0
    M, H, V = [], [], []
    while x < breit / 2 - 0.02:
        b = min(rng.uniform(0.24, 0.34), breit / 2 - x)
        M.append([x + b / 2, h / 2 + rng.normal(0, 0.01), rng.normal(0, 0.006)])
        H.append([b / 2 - 0.004, h / 2, 0.075])
        V.append(rng.random())
        x += b
    teile.append(quader("wasser_bohle", M, H, 0.014, wackel(len(M), 0.12, 2), V, rauh=0.005))
    for y in np.linspace(0.35, h - 0.35, 5):
        for s in (-1, 1):
            teile.append(
                quader("wasser_bohle", [[0, y, s * 0.13]], [[breit / 2, 0.13, 0.06]], 0.016, rauh=0.006, var=0.2)
            )
            n = int(breit / 0.42)
            xs = np.linspace(-breit / 2 + 0.2, breit / 2 - 0.2, n)
            k = np.stack([xs, np.full(n, y), np.full(n, s * 0.197)], 1)
            teile.append(quader("wasser_eisen", k, [[0.022, 0.022, 0.012]], 0.01, wackel(n, 8, 5)))
    for x in (-breit * 0.33, breit * 0.33):
        for s in (-1, 1):
            teile.append(quader("wasser_eisen", [[x, h / 2, s * 0.197]], [[0.045, h / 2, 0.008]], 0.004, rauh=0.002))
        # Öse für die Kette
        w = np.linspace(0, 2 * np.pi, 13)
        ring = np.stack([x + 0.09 * np.cos(w), h + 0.08 + 0.09 * np.sin(w), w * 0], 1)
        teile.append(rohr("wasser_eisen", ring, 0.02, 8, zu=False))
    return teile


def kette(a, b, glied=0.075, r=0.011):
    a, b = np.asarray(a, float), np.asarray(b, float)
    l = np.linalg.norm(b - a)
    n = max(int(l / (glied * 1.32)), 1)
    w = np.linspace(0, 2 * np.pi, 11)
    out = []
    d = (b - a) / l
    q = np.array([1.0, 0, 0]) if abs(d[0]) < 0.9 else np.array([0, 0, 1.0])
    s = np.cross(d, q)
    for k in range(n):
        m = a + (b - a) * (k + 0.5) / n
        e = q if k % 2 else s
        p = m + np.outer(np.cos(w) * glied, d) + np.outer(np.sin(w) * glied * 0.55, e)
        out.append(rohr("wasser_eisen", p, r, 6, zu=False))
    return out


def geruest(breit, hoch):
    """Portal über einem Tor: Ständer, Streben, Welle mit Rad"""
    t, x = [], breit / 2 + 0.38
    for s in (-1, 1):
        for z in (-0.42, 0.42):
            t.append(
                balken(
                    "wasser_balken", [s * x, -0.3, z], [s * (x - 0.03), hoch, z * 0.8], 0.26, 0.26, 0.018, rauh=0.008
                )
            )
        for y in (0.9, hoch * 0.55, hoch - 0.45):
            t.append(balken("wasser_balken", [s * x, y, -0.6], [s * x, y, 0.6], 0.16, 0.2, rauh=0.006))
        t.append(balken("wasser_balken", [s * (x + 1.25), -0.2, 0], [s * x, hoch * 0.62, 0], 0.18, 0.2, rauh=0.006))
        t.append(
            balken("wasser_balken", [s * x, hoch - 1.35, 0], [s * (x - 1.1), hoch - 0.1, 0], 0.15, 0.18, rauh=0.006)
        )
        t.append(quader("wasser_quader", [[s * x, -0.05, 0]], [[0.42, 0.32, 0.72]], 0.03, rauh=0.01))
    for z in (-0.34, 0.34):
        t.append(balken("wasser_balken", [-x - 0.55, hoch, z], [x + 0.55, hoch, z], 0.24, 0.3, 0.02, rauh=0.008))
    welle = [[a, hoch + 0.36, 0] for a in np.linspace(-x - 0.3, x + 0.3, 9)]
    t.append(rohr("wasser_balken", welle, 0.13, 14, rauh=0.004))
    for a in (-breit * 0.33, breit * 0.33):
        t.append(rohr("wasser_eisen", [[a - 0.16, hoch + 0.36, 0], [a + 0.16, hoch + 0.36, 0]], 0.17, 16))
    # Zahnrad an der Seite
    m = np.array([x + 0.42, hoch + 0.36, 0])
    w = np.linspace(0, 2 * np.pi, 29)
    rad = np.stack([m[0] + w * 0, m[1] + 0.72 * np.cos(w), m[2] + 0.72 * np.sin(w)], 1)
    t.append(rohr("wasser_eisen", rad, 0.045, 8, zu=False))
    for k in range(8):
        a = k * np.pi / 4
        t.append(balken("wasser_balken", m, m + 0.7 * np.array([0, np.cos(a), np.sin(a)]), 0.06, 0.08))
    n = 26
    w = np.arange(n) * 2 * np.pi / n
    z = np.stack([m[0] + w * 0, m[1] + 0.80 * np.cos(w), m[2] + 0.80 * np.sin(w)], 1)
    D = np.array([drehung(0, np.degrees(a), 0) for a in w])
    t.append(quader("wasser_eisen", z, [[0.035, 0.05, 0.03]], 0.008, D))
    # Schmales Dach gegen den Regen
    for s in (-1, 1):
        r, n = [], int((2 * x + 1.6) / 0.2)
        for k in range(n):
            a = -x - 0.8 + (k + 0.5) * 0.2
            r.append(([a, hoch + 1.42 + rng.normal(0, 0.008), s * 0.48], [0.098, 0.018, 0.62]))
        D = np.repeat(drehung(0, s * 33, 0)[None], n, 0) @ wackel(n, 0.7, 11)
        t.append(quader("wasser_bohle", [q[0] for q in r], [q[1] for q in r], 0.008, D, rauh=0.004))
    for a in (-x, x):
        for s in (-1, 1):
            t.append(balken("wasser_balken", [a, hoch, s * 0.8], [a, hoch + 1.62, 0], 0.12, 0.14, rauh=0.005))
    return t


def steg(lang=9.0, breit=2.0):
    """Holzsteg von der Mauer weg nach +x. Ursprung am Kopf der Mauer, Deck auf 0,75"""
    t, x = [], 0.0
    while x < lang:
        b = rng.uniform(0.16, 0.24)
        if rng.random() > 0.03:
            t.append(
                quader(
                    "wasser_bohle",
                    [[x + b / 2, 0.71 + rng.normal(0, 0.006), rng.normal(0, 0.02)]],
                    [[b / 2 - 0.006, 0.035, breit / 2 + rng.uniform(-0.03, 0.05)]],
                    0.008,
                    wackel(1, 0.7, int(x * 100)),
                    rng.random(),
                    rauh=0.005,
                )
            )
        x += b
    for z in (-breit * 0.36, breit * 0.36):
        t.append(balken("wasser_balken", [0, 0.58, z], [lang, 0.58, z], 0.16, 0.2, rauh=0.006))
    for x in np.arange(1.6, lang, 2.4):
        for s in (-1, 1):
            z = s * (breit * 0.5 + 0.06)
            oben = rng.uniform(1.0, 1.45)
            p = np.linspace([x, SOHLE - 0.4, z * 1.05], [x + rng.normal(0, 0.03), oben, z], 9)
            t.append(rohr("wasser_pfahl", p, 0.13 + 0.015 * np.sin(np.arange(9)), 14, rauh=0.012, seed=int(x * 7) + s))
        t.append(balken("wasser_balken", [x, 0.42, -breit * 0.55], [x, 0.42, breit * 0.55], 0.16, 0.2, rauh=0.006))
    return t


def poller():
    p = np.array([[0, y, 0] for y in (-0.1, 0.0, 0.12, 0.35, 0.44, 0.47, 0.55, 0.60)])
    r = [0.20, 0.20, 0.13, 0.12, 0.15, 0.20, 0.20, 0.12]
    w = np.linspace(0, 7.5 * np.pi, 90)
    seil = np.stack([0.155 * np.cos(w), 0.10 + w * 0.0085, 0.155 * np.sin(w)], 1)
    return [rohr("wasser_eisen", p, r, 20, rauh=0.004), rohr("wasser_seil", seil, 0.021, 8)]


def hebel():
    """Sockel mit Schlitz. Der Griff ist ein eigenes Modell, das sich um den Ursprung dreht"""
    s = [
        quader("wasser_quader", [[0, 0.32, 0]], [[0.34, 0.34, 0.30]], 0.03, rauh=0.01),
        quader("wasser_eisen", [[-0.13, 0.80, 0], [0.13, 0.80, 0]], [[0.025, 0.2, 0.16]], 0.012, rauh=0.003),
        rohr("wasser_eisen", [[-0.2, 0.82, 0], [0.2, 0.82, 0]], 0.03, 12),
    ]
    y = np.linspace(-0.1, 1.05, 8)
    griff = [
        rohr("wasser_eisen", np.stack([y * 0, y, y * 0], 1), 0.026, 10, rauh=0.002),
        rohr("wasser_bohle", [[0, 0.82, 0], [0, 0.95, 0], [0, 1.12, 0], [0, 1.16, 0]], [0.034, 0.042, 0.04, 0.02], 12),
    ]
    return s, griff
