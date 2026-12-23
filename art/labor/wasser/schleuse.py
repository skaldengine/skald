"""Schleuse und Hafen der Szene `wasser`: Mauern, Pflaster, Tore, Gerüste, Steg, Gelände.
python art/labor/wasser/schleuse.py -> games/labor/models/wasser_*.skraw, games/labor/wasser.hgt

Maße, an die sich auch scenes/wasser.toml hält: Kammer x ±3, z −22 bis −8. Hafen x ±18, z −8 bis 34. Sohle −2,6,
Kai 0,9, Schleusenplatz 3,3. Der obere Kanal steht auf 2,6."""

from geraete import *

KAI, PLATZ = 0.9, 3.3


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
        [[lang / 2 - 0.07, (y1 - y0) / 2 - 0.08, dick / 2]],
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
