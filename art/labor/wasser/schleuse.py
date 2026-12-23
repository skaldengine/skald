"""Schleuse und Hafen der Szene `wasser`: Mauern, Pflaster, Tore, Gerüste, Steg, Gelände.
python art/labor/wasser/schleuse.py -> games/labor/models/wasser_*.skraw, games/labor/wasser.hgt

Maße, an die sich auch scenes/wasser.toml hält: Kammer x ±3, z −22 bis −8. Hafen x ±18, z −8 bis 34. Sohle −2,6,
Kai 0,9, Schleusenplatz 3,3. Der obere Kanal steht auf 2,6."""

from netz import *

SOHLE, KAI, PLATZ = -2.6, 0.9, 3.3
rng = np.random.default_rng(4)


def mauer(a, b, y0, y1, dick=0.5, seed=1, krone=True, lage=0.42):
    """Quadermauer von a nach b (x, z). Ihre Schauseite liegt links von der Richtung a -> b"""
    r = np.random.default_rng(seed)
    a, b = np.array(a, float), np.array(b, float)
    lang = np.linalg.norm(b - a)
    t = (b - a) / lang
    n = np.array([t[1], -t[0]])
    yaw = np.degrees(np.arctan2(-t[1], t[0]))
    D = drehung(yaw)
    M, H, R, V, A = [], [], [], [], []
    y, k = y0, 0
    hoch = y1 - y0 - (0.24 if krone else 0)
    lagen = max(int(round(hoch / lage)), 1)
    for k in range(lagen):
        h = hoch / lagen
        s = -r.random() * 0.8
        while s < lang:
            l = r.uniform(0.55, 1.25)
            u, v = max(s, 0), min(s + l, lang)
            s += l
            if v - u < 0.12:
                continue
            vor = r.normal(0, 0.012)
            m = a + t * (u + v) / 2 - n * (dick / 2 - vor)
            M.append([m[0], y + h / 2, m[1]])
            H.append([(v - u) / 2 - 0.007, h / 2 - 0.007, dick / 2])
            R.append(D @ drehung(*(r.normal(0, 0.45, 3))))
            V.append(r.random())
            A.append(r.uniform(0.82, 1))
        y += h
    if krone:
        s = 0
        while s < lang - 0.05:
            l = min(r.uniform(1.0, 1.7), lang - s)
            if lang - s - l < 0.4:
                l = lang - s
            m = a + t * (s + l / 2) - n * (dick / 2 - 0.05 + 0.12)
            M.append([m[0], y1 - 0.12 + r.normal(0, 0.004), m[1]])
            H.append([l / 2 - 0.006, 0.12, dick / 2 + 0.12])
            R.append(D @ drehung(*(r.normal(0, 0.2, 3))))
            V.append(r.random())
            A.append(1)
            s += l
    steine = quader("wasser_quader", M, H, 0.022, np.array(R), V, A, 0.007, seed)
    # Dahinter der Mörtel, damit durch keine Fuge Licht fällt
    m = (a + b) / 2 - n * (dick / 2 + 0.05)
    hinten = quader(
        "wasser_moertel",
        [[m[0], (y0 + y1) / 2 - 0.06, m[1]]],
        [[lang / 2, (y1 - y0) / 2 - 0.08, dick / 2]],
        0.01,
        D[None],
        ao=0.55,
    )
    return [steine, hinten]


def pflaster(x, z, y, seed=0, dx=0.4):
    """Platten auf einem Rechteck, leicht wellig. Das Bild der Platten liefert die Textur"""
    f = lambda X, Z: y + 0.02 * fbm(np.stack([X * 0.4, Z * 0.4, X * 0 + seed], -1).reshape(-1, 3), 3).reshape(X.shape)
    g = lambda a: np.linspace(a[0], a[1], max(int((a[1] - a[0]) / dx), 2) + 1)
    return boden("wasser_pflaster", f, g(x), g(z))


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


def treppe():
    """Vom Kai (z = −1) hinauf auf den Platz (z = −8). Ursprung am Fuß in der Mitte"""
    n, t = 14, []
    tritt, stufe = 7 / n, (PLATZ - KAI) / n
    for k in range(n):
        x = -1.7
        while x < 1.7 - 0.05:
            b = min(rng.uniform(0.7, 1.3), 1.7 - x)
            if 1.7 - x - b < 0.3:
                b = 1.7 - x
            y = (k + 1) * stufe
            t.append(
                quader(
                    "wasser_quader",
                    [[x + b / 2, y / 2, -(k + 0.5) * tritt - 0.02]],
                    [[b / 2 - 0.005, y / 2, tritt / 2 + 0.03]],
                    0.018,
                    var=rng.random(),
                    rauh=0.006,
                )
            )
            x += b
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


def gelaende(X, Z):
    """Höhen: Hafenbecken mit Rampe im Süden, Kai, Schleusenplatz im Norden, Hügel ringsum"""
    P = np.stack([X * 0.09, Z * 0.09, X * 0], -1).reshape(-1, 3)
    r = fbm(P, 5).reshape(X.shape)
    fein = fbm(P * 7, 4, 9).reshape(X.shape)
    s = lambda a, b, v: np.clip((v - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((v - a) / (b - a), 0, 1))
    # Land: Kai unten, Platz oben, weiter draußen Hügel
    oben = s(-7.6, -8.4, Z)
    land = KAI - 0.05 + (PLATZ - KAI) * oben
    aussen = np.maximum(np.abs(X) - 24, 0)
    nord, sued = np.maximum(-30 - Z, 0), np.maximum(Z - 33, 0)
    weg = np.hypot(np.hypot(aussen, nord), sued)
    huegel = weg * 0.16 + s(4, 40, weg) * (9 + 11 * r) + s(0, 6, weg) * fein * 0.7
    # Zwischen den beiden Höhen läuft draußen ein Hang statt einer Mauer
    sanft = KAI + (PLATZ - KAI) * s(6, -16, Z)
    land = land + (sanft - land) * s(24.5, 28, np.abs(X)) + huegel
    # Hafen
    rampe = SOHLE + (KAI + 0.6 - SOHLE) * np.clip((Z - 15.5) / 18.5, 0, 1) ** 1.25
    grund = np.maximum(SOHLE + 0.10 * r + 0.05 * fein, rampe + 0.12 * fein + 0.10 * r)
    im = (np.abs(X) < 18.55) & (Z > -8.5) & (Z < 34)
    h = np.where(im, np.minimum(grund, land + 5), land)
    # Rampe und Land gehen im Süden ineinander über
    k = s(30, 35, Z) * (np.abs(X) < 18.55)
    h = h + (land - h) * np.where(Z > 30, k, 0)
    # Kammer und Kanal
    h = np.where((np.abs(X) < 3.45) & (Z > -22.6) & (Z < -8.2), SOHLE, h)
    kanal = np.clip((np.abs(X) - 4.2) / 2.4, 0, 1)
    k = (Z <= -22.6) & (Z > -47) & (np.abs(X) < 6.8)
    boeschung = 0.6 + 0.08 * r + (PLATZ + 0.1 - 0.6) * kanal
    h = np.where(k & (Z < -24), np.minimum(h, boeschung), h)
    h = np.where(k & (Z >= -24) & (np.abs(X) < 3.45), 0.6, h)
    return h


def alles():
    # Schauseite links der Richtung: Kammer von innen, Hafen von innen
    schleuse = mauer([3, -8.0], [3, -22.2], SOHLE, PLATZ, 0.8, 2) + mauer([-3, -22.2], [-3, -8.0], SOHLE, PLATZ, 0.8, 3)
    schleuse += mauer([3, -22.2], [-3, -22.2], SOHLE, 0.62, 0.8, 4, krone=True)
    schleuse += mauer([18, -8], [3.0, -8], SOHLE, PLATZ, 0.8, 5) + mauer([-3.0, -8], [-18, -8], SOHLE, PLATZ, 0.8, 6)
    schleuse += mauer([24.5, -8], [18, -8], KAI, PLATZ, 0.7, 12) + mauer([-18, -8], [-24.5, -8], KAI, PLATZ, 0.7, 13)
    schreibe("schleuse", schleuse)
    kai = mauer([18, 33], [18, -8], SOHLE, KAI, 0.8, 7) + mauer([-18, -8], [-18, 33], SOHLE, KAI, 0.8, 8)
    schreibe("kai", kai)
    schreibe(
        "pflaster",
        [
            pflaster([18.9, 23.6], [-7.9, 31], KAI, 1),
            pflaster([-23.6, -18.9], [-7.9, 31], KAI, 2),
            pflaster([3.9, 21], [-27, -8.9], PLATZ, 3),
            pflaster([-21, -3.9], [-27, -8.9], PLATZ, 4),
        ],
    )
    schreibe("tor", tor(5.9, SOHLE, PLATZ + 0.2))
    schreibe("tor_oben", tor(5.9, 0.6, PLATZ + 0.2))
    schreibe("geruest", geruest(5.9, 6.4))
    schreibe("treppe", treppe())
    schreibe("steg", steg())
    schreibe("poller", poller())
    s, g = hebel()
    schreibe("hebel", s)
    schreibe("griff", g)
    schreibe("kette", kette([0, 0, 0], [0, 3.0, 0]))

    hoehenkarte("wasser.hgt", 641, -80.0, 0.25, gelaende)
    x = np.unique(
        np.concatenate(
            [
                np.arange(-80, -28, 1.0),
                np.arange(-28, 28.01, 0.25),
                np.arange(29, 80.01, 1.0),
                [-18.56, -18.54, 18.54, 18.56, -3.46, -3.44, 3.44, 3.46],
            ]
        )
    )
    z = np.unique(
        np.concatenate(
            [
                np.arange(-80, -50, 1.0),
                np.arange(-50, 40.01, 0.25),
                np.arange(41, 80.01, 1.0),
                [-8.51, -8.49, -22.61, -22.59],
            ]
        )
    )

    def farbe(X, Z):
        P = np.stack([X * 0.3, Z * 0.3, X * 0], -1).reshape(-1, 3)
        n = fbm(P, 4, 5).reshape(X.shape)
        im = (np.abs(X) < 18.6) & (Z > -8.6) & (Z < 36)
        kahl = np.where(im, 1.0, 0.0)
        # Am Rand des Hafens und um das Pflaster ist der Boden ausgetreten
        rand = np.clip(1.4 - (np.maximum(np.abs(X) - 23, 0) + np.maximum(-26 - Z, 0) + np.maximum(Z - 34, 0)) / 3, 0, 1)
        kahl = np.maximum(kahl, np.clip(rand + n * 0.5, 0, 1))
        k = (np.abs(X) < 6.5) & (Z < -22) & (Z > -48)
        kahl = np.where(k, np.maximum(kahl, 0.9), kahl)
        return np.stack([kahl, np.clip(0.3 + n * 0.8, 0, 1) * (1 - kahl), X * 0], -1)

    schreibe("gelaende", [boden("wasser_boden", gelaende, x, z, farbe)])


if __name__ == "__main__":
    alles()
