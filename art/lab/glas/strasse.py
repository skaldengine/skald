"""Straße zur Fahrt im Regen: Häuser mit Zimmern hinter den Scheiben, Ladenfenster, Laterne, Fahrbahn."""

import numpy as np
from formen import bewegt, bogen, drehen, drehung, quader, schreiben
from haus import scheibe as tafel
from haus import stab
from wagen import gitter, rohr

BREIT, GESCHOSS, ERD = 12.0, 3.3, 4.2


def fenster(t, rng, x, y, w, h, licht, sprossen=True):
    """Loch in der Wand bei z = 0 (vorn ist +z), Zimmer dahinter. licht: Material der Lampe oder None"""
    e = "glas_rahmen"
    for s in (-1, 1):
        t.append(quader("glas_putz", (x + s * (w / 2 + 0.02), y + h / 2, -0.12), (0.02, h / 2, 0.12)))
        t.append(quader(e, (x + s * (w / 2 - 0.035), y + h / 2, -0.14), (0.035, h / 2, 0.03), 0.006))
        t.append(quader("glas_stein", (x + s * (w / 2 + 0.09), y + h / 2, 0.015), (0.07, h / 2 + 0.05, 0.03), 0.006))
    t.append(quader("glas_stein", (x, y - 0.05, 0.05), (w / 2 + 0.2, 0.045, 0.11), 0.01))
    t.append(quader("glas_stein", (x, y + h + 0.09, 0.03), (w / 2 + 0.22, 0.09, 0.055), 0.01))
    for q in (0.035, h - 0.035):
        t.append(quader(e, (x, y + q, -0.14), (w / 2, 0.035, 0.03), 0.006))
    teile = [(-w / 4, w / 2), (w / 4, w / 2)] if sprossen else [(0, w)]
    reihen = [(0, h * 0.7), (h * 0.7, h)] if sprossen else [(0, h)]
    if sprossen:
        t.append(quader(e, (x, y + h / 2, -0.135), (0.032, h / 2, 0.032), 0.006))
        t.append(quader(e, (x, y + h * 0.7, -0.135), (w / 2, 0.028, 0.032), 0.006))
    for m, b in teile:
        for u, o in reihen:
            k = [(x + m - b / 2, y + u, -0.15), (x + m + b / 2, y + u, -0.15), (x + m + b / 2, y + o, -0.15)]
            p = tafel(k + [(x + m - b / 2, y + o, -0.15)], (0, 0, 1), 0.5)
            p.mat = "glas_stadt"
            t.append(p)
    # Zimmer: Decke, Boden, Wände, Vorhang, Schrank, Lampe
    T, B, H = 3.0, w / 2 + 0.5, h + 0.75
    wand = "glas_zimmer" if licht else "glas_dunkel"
    u = y - 0.55
    for c, a in (
        ((x, u + H / 2, -0.25 - T), (B, H / 2, 0.02)),
        ((x - B, u + H / 2, -0.25 - T / 2), (0.02, H / 2, T / 2)),
        ((x + B, u + H / 2, -0.25 - T / 2), (0.02, H / 2, T / 2)),
        ((x, u, -0.25 - T / 2), (B, 0.02, T / 2)),
        ((x, u + H, -0.25 - T / 2), (B, 0.02, T / 2)),
    ):
        t.append(quader(wand, c, a))
    if not licht:
        return
    t.append(quader("glas_holz", (x + rng.uniform(-0.4, 0.4), u + 0.9, -T), (0.5, 0.9, 0.2), 0.01))
    t.append(quader("glas_einband0", (x + rng.uniform(-0.5, 0.5), u + 1.75, -T - 0.19), (0.3, 0.22, 0.015), 0.005))
    lampe = (x + rng.uniform(-0.3, 0.3), u + H - 0.75, -0.25 - T * 0.5)
    schirm = bogen([(0.20, 0, 1), (0.13, 0.15), (0.03, 0.19, 1)], 5)
    t.append(bewegt(drehen(licht, np.r_[schirm, schirm[::-1] * [0.96, 1]], 24), lampe))
    t.append(bewegt(drehen("glas_birnlicht", bogen([(0, -0.02), (0.05, 0.03), (0, 0.09)], 5), 12), lampe))
    t.append(quader("glas_gummi", (lampe[0], u + H - 0.28, lampe[2]), (0.004, 0.28, 0.004)))
    if sprossen:
        for s in (-1, 1):
            q = np.linspace(0, 1, 26)
            weite = rng.uniform(0.20, 0.42) * w
            vx = x + s * (w / 2 + 0.05 - q * weite)
            vz = -0.30 + 0.035 * np.sin(q * weite / 0.035 + rng.uniform(0, 6))
            P = np.stack(
                [np.stack([vx, np.full(26, yy), vz * (1 + 0.03 * (yy - y))], 1) for yy in (y - 0.3, y + h + 0.05)]
            )
            for f in (P, P[::-1]):
                t.append(gitter("glas_vorhang", f + np.array([0, 0, 0.002 if f is P else 0]), 60))


def wand(t, loecher, x0, x1, y0, y1, mat):
    """Mauer mit Löchern (x, y, w, h): Raster aus allen Kanten"""
    xs = sorted({x0, x1} | {q for x, y, w, h in loecher for q in (x - w / 2, x + w / 2)})
    ys = sorted({y0, y1} | {q for x, y, w, h in loecher for q in (y, y + h) if y0 < q < y1})
    for a, b in zip(xs[:-1], xs[1:]):
        for c, d in zip(ys[:-1], ys[1:]):
            m = ((a + b) / 2, (c + d) / 2)
            if any(abs(m[0] - x) < w / 2 and y < m[1] < y + h for x, y, w, h in loecher):
                continue
            t.append(quader(mat, (m[0], m[1], -0.12), ((b - a) / 2, (d - c) / 2, 0.12)))


def fassade(nummer, seed, stock, mat, laden):
    r = np.random.default_rng(seed)
    t, lo = [], []
    n = 4 if nummer != 1 else 3
    xs = (np.arange(n) - (n - 1) / 2) * BREIT / n
    for g in range(stock):
        y = ERD + g * GESCHOSS + 0.75
        for x in xs:
            w, h = 1.25, 1.85
            lo.append((x, y, w, h))
            l = r.choice(["glas_schirm0", "glas_schirm1", ""], p=[0.3, 0.12, 0.58])
            fenster(t, r, x, y, w, h, l or None)
    if laden:
        for x, w in ((-3.6, 3.4), (3.6, 3.4)):
            lo.append((x, 0.7, w, 2.6))
            fenster(t, r, x, 0.7, w, 2.6, "glas_schirm0", sprossen=False)
    else:
        for x in (-4.0, 4.0):
            lo.append((x, 1.2, 1.4, 2.0))
            fenster(t, r, x, 1.2, 1.4, 2.0, "glas_schirm1" if x > 0 else None)
    lo.append((0.0, 0.0, 1.5, 2.9))
    hoch = ERD + stock * GESCHOSS + 0.3
    wand(t, lo, -BREIT / 2, BREIT / 2, 0, hoch, mat)
    # Tür mit Oberlicht
    t.append(quader("glas_holz", (0, 1.1, -0.2), (0.72, 1.1, 0.03), 0.01))
    for s in (-1, 1):
        for y, h in ((0.5, 0.35), (1.5, 0.5)):
            t.append(quader("glas_holz", (s * 0.34, y, -0.165), (0.24, h, 0.012), 0.008))
    k = tafel([(-0.72, 2.25, -0.18), (0.72, 2.25, -0.18), (0.72, 2.85, -0.18), (-0.72, 2.85, -0.18)], (0, 0, 1))
    k.mat = "glas_stadt"
    t.append(k)
    t.append(quader("glas_zimmer", (0, 2.55, -0.9), (0.9, 0.5, 0.02)))
    t.append(quader("glas_stein", (0, 0.06, 0.18), (1.0, 0.06, 0.34), 0.012))
    # Gesimse, Sockel, Fallrohr
    for y, h, d in ((0.3, 0.3, 0.05), (ERD - 0.05, 0.10, 0.10), (hoch, 0.16, 0.26), (hoch - 0.25, 0.07, 0.14)):
        if y > 1:
            t.append(quader("glas_stein", (0, y, d / 2), (BREIT / 2, h, d / 2 + 0.02), 0.012))
    rohr_x = BREIT / 2 - 0.14
    t.append(
        rohr("glas_lack", [(rohr_x, y, 0.09) for y in np.linspace(0.1, hoch - 0.3, 8)], 0.09, 0.09, 12, 2, (0, 0, 1))
    )
    t.append(quader("glas_dach", (0, hoch + 0.9, -1.4), (BREIT / 2, 0.8, 1.2), 0.3))
    schreiben(f"fassade{nummer}", t)


def laterne():
    """Peitschenmast mit gewölbtem Lampenglas"""
    m = [(0, y, 0) for y in np.linspace(0, 6.6, 12)]
    a = np.linspace(0, np.pi / 2, 12)[1:]
    m += [(0, 6.6 + 0.9 * np.sin(q), 1.5 * (1 - np.cos(q))) for q in a]
    d = np.r_[np.linspace(0.17, 0.11, 12), np.linspace(0.11, 0.075, 11)]
    t = [rohr("glas_mast", m, d, d, 16, 2, (1, 0, 0))]
    t.append(drehen("glas_mast", bogen([(0.16, 0, 1), (0.16, 0.7), (0.12, 0.85), (0.08, 0.9)], 4), 24))
    k = bogen([(0, 0.13), (0.10, 0.11), (0.17, 0.02), (0.17, 0, 1), (0.16, 0, 1), (0.09, 0.09), (0, 0.11)], 5)[::-1]
    s = np.diag([1.0, 1.0, 2.1])
    for p in (
        drehen("glas_mast", k, 40),
        drehen(
            "glas_lampenglas",
            bogen([(0, -0.085), (0.10, -0.065), (0.158, 0, 1), (0.150, 0, 1), (0.095, -0.058), (0, -0.077)], 6),
            40,
        ),
    ):
        q = bewegt(p, (0, 7.46, 1.85), s)
        t.append(q)
    b = drehen("glas_natrium", bogen([(0, -0.10), (0.028, -0.07), (0.028, 0.07), (0, 0.10)], 5), 16)
    t.append(bewegt(b, (0, 7.47, 1.85), drehung(x=90)))
    schreiben("laterne", t)


def bahn():
    """20 m Straße: gewölbte Fahrbahn, Rinnstein, Bordstein, Gehweg"""
    L = 20.0
    x = np.r_[np.linspace(-3.6, 3.6, 25)]
    y = 0.075 * (1 - (x / 3.6) ** 2)
    z = np.array([L / 2, -L / 2])
    P = np.stack([np.stack([x, y, np.full_like(x, q)], 1) for q in z])
    t = [gitter("glas_asphalt", P[::-1], uv=np.stack(np.meshgrid(x, z[::-1]), -1))]
    for s in (-1, 1):
        t.append(quader("glas_pflaster", (s * 3.75, -0.05, 0), (0.15, 0.055, L / 2), 0.005))
        for k in range(20):
            c = (s * 3.98, 0.03, -L / 2 + 0.5 + k)
            t.append(quader("glas_stein", c, (0.085, 0.11, 0.494), 0.014))
        t.append(quader("glas_gehweg", (s * 5.55, 0.02, 0), (1.49, 0.11, L / 2)))
    for k in range(4):
        t.append(quader("glas_strich", (0, 0.0765, -L / 2 + 2.5 + 5 * k), (0.06, 0.002, 1.25)))
    schreiben("strasse", t)


def alle():
    import wagen

    wagen.scheibe()
    wagen.kabine()
    wagen.lenkrad()
    wagen.wischer()
    wagen.heck()
    fassade(0, 3, 3, "glas_putz", True)
    fassade(1, 8, 4, "glas_ziegel", False)
    fassade(2, 21, 3, "glas_putz2", True)
    laterne()
    bahn()
