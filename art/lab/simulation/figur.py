"""Ein Mensch in einer Pose: Schläuche um Gelenke, Kleider, Hut, Last. Was darüber kommt, steht in kleider.py."""

import numpy as np
import kleider

VORN = (35, 145)  # Winkel der Schürze


def schlauch(f, mat, punkte, radien, seiten=8, quer=None, zu=(True, True), bogen=(0, 360), falten=None, **kw):
    """Schlauch durch die Punkte. radien: Zahl oder (breit, tief), quer: Richtung der Breite, bogen: nur ein Teil.
    falten: (Zahl ringsum, Tiefe je Punkt als Anteil). Dann braucht jede Falte vier Seiten, sonst sieht man sie nicht"""
    p = np.asarray(punkte, float)
    r = np.array([(q, q) if np.isscalar(q) else q for q in radien], float)
    quer = np.array([1.0, 0, 0] if quer is None else quer)
    w = np.radians(np.linspace(*bogen, seiten + 1))
    welle = np.ones_like(w)
    if falten:
        seiten = max(seiten, round(4 * falten[0] * (bogen[1] - bogen[0]) / 360))
        w = np.radians(np.linspace(*bogen, seiten + 1))
        # Innen eine scharfe Kehle, außen rund, und nicht jede gleich tief
        welle = np.abs(np.cos(falten[0] * w / 2)) * (0.8 + 0.2 * np.sin(3 * w + 1))
    tiefe = np.zeros(len(p)) if falten is None else np.asarray(falten[1], float)
    pos, n = [], len(p)
    for i in range(n):
        t = p[min(i + 1, n - 1)] - p[max(i - 1, 0)]
        t = t / max(np.linalg.norm(t), 1e-9)
        b = quer - t * (quer @ t)
        b = b / max(np.linalg.norm(b), 1e-9)
        c = np.cross(t, b)
        a = 1 + tiefe[i] * (welle - 0.65)
        pos.append(p[i] + np.outer(np.cos(w) * r[i, 0] * a, b) + np.outer(np.sin(w) * r[i, 1] * a, c))
    pos = np.array(pos)
    du = np.roll(pos[:, :-1], -1, 1) - np.roll(pos[:, :-1], 1, 1)
    du = np.concatenate([du, du[:, :1]], 1)
    if bogen != (0, 360):
        du = np.gradient(pos, axis=1)
    dv = np.gradient(pos, axis=0) if n > 1 else pos
    nr = np.cross(du, dv)
    nr /= np.linalg.norm(nr, axis=2, keepdims=True).clip(1e-9)
    k = seiten + 1
    tri = [
        q
        for i in range(n - 1)
        for j in range(seiten)
        for q in ([i * k + j, i * k + j + 1, (i + 1) * k + j + 1], [i * k + j, (i + 1) * k + j + 1, (i + 1) * k + j])
    ]
    kw.setdefault("var", 0.5)
    f.netz(mat, pos, nr, tri, ao=(1 - np.outer(np.minimum(tiefe * 5, 0.6), 1 - welle)).ravel(), **kw)
    for i, an in ((0, zu[0]), (n - 1, zu[1])):
        if an:
            e = pos[i][:-1]
            f.flaeche(mat, e[::-1] if i == 0 else e, **kw)


def dreh_x(v, grad):
    """Nach vorn drehen: vorn ist −z"""
    a = np.radians(grad)
    x, y, z = v
    return np.array([x, y * np.cos(a) - z * np.sin(a), y * np.sin(a) + z * np.cos(a)])


SCHRITTE = 8
STEHEN = 4


class Pose:
    """Gelenke einer Figur von 1,72 m. phase 0..1 im Schritt, None = steht"""

    def __init__(s, phase=None, traegt=False, steht=0.0):
        geht = phase is not None
        w = 2 * np.pi * (phase or 0)
        s.wiege = 0.018 * np.sin(w) if geht else 0.03 * np.sin(2 * np.pi * steht)
        s.bein, s.arm = [], []
        neigung = 4 if geht else 1
        tiefste = []
        for k, seite in enumerate((-1, 1)):
            a = w + np.pi * k
            schenkel = 25 * np.sin(a) + 3 if geht else (3 if k else -2)
            knie = 6 + 52 * max(np.sin(a + 0.95), 0) ** 1.5 if geht else 5
            fuss = 12 * np.sin(a) + (18 * max(-np.sin(a - 0.5), 0) if geht else 0)
            huefte = np.array([seite * 0.095, 0.0, 0.0])
            kn = huefte + dreh_x((0, -0.43, 0), schenkel)
            kno = kn + dreh_x((0, -0.42, 0), schenkel - knie)
            ze = kno + dreh_x((0, -0.055, -0.15), schenkel - knie * 0.9 + fuss * 0.4 - (0 if geht else 0))
            ha = kno + dreh_x((0, -0.06, 0.05), schenkel - knie * 0.9)
            s.bein.append((huefte, kn, kno, ze, ha))
            tiefste += [ze[1], ha[1]]
        hoch = -min(tiefste) + 0.02
        s.huefte = np.array([s.wiege, hoch, 0])
        s.bein = [tuple(q + s.huefte for q in b) for b in s.bein]
        L = lambda x, y, z=0.0: s.huefte + dreh_x((x, y, z), neigung)
        s.taille, s.brust, s.hals, s.kopf = L(0, 0.17), L(0, 0.42), L(0, 0.57), L(0, 0.71, -0.03)
        dreh = 9 * np.sin(w) if geht else 4 * np.sin(2 * np.pi * steht + 1)
        for k, seite in enumerate((-1, 1)):
            a = w + np.pi * k
            schwung = -24 * np.sin(a) if geht else (-4 + 6 * np.sin(2 * np.pi * steht + k))
            beuge = 18 + 14 * max(-np.sin(a), 0) if geht else 14 + 8 * k
            if traegt:
                schwung, beuge = 22, 78
            sch = L(seite * 0.2, 0.5) + np.array([0, 0, seite * np.sin(np.radians(dreh)) * 0.2])
            el = sch + dreh_x((seite * 0.055, -0.29, 0), schwung)
            ha = el + dreh_x((-seite * (0.02 if not traegt else 0.05), -0.25, 0), schwung + beuge)
            s.arm.append((sch, el, ha))


def figur(f, p, art, farbe, zweit, hut, traegt=False, dazu=(), bau=(1.0, 1.0)):
    """art: mann, frau, kind. dazu: Stücke aus kleider.py. bau: Breite und Tiefe des Rumpfs"""
    h = p.huefte
    dick = lambda rad: [(a * bau[0], b * bau[1]) for a, b in rad]
    # Beine
    for b in p.bein:
        hu, kn, kno, ze, ha = b
        if art != "frau":
            schlauch(f, zweit, [hu, (hu + kn) / 2, kn, (kn + kno) / 2, kno], [0.085, 0.078, 0.058, 0.055, 0.042], 7)
        schlauch(f, "leder", [kno + [0, 0.1, 0], kno, (kno + ha) / 2 + [0, 0.0, 0]], [0.055, 0.05, 0.05], 6)
        m = (ha + ze) / 2
        schlauch(
            f,
            "leder",
            [ha + [0, 0.03, 0.02], m + [0, 0.03, 0], ze + [0, 0.02, 0]],
            [(0.042, 0.04), (0.048, 0.042), (0.04, 0.025)],
            6,
        )
    # Rumpf
    voll = 1.06 if art == "frau" else 1.0
    schlauch(f, farbe, [h - [0, 0.06, 0], h + [0, 0.05, 0], p.taille, p.brust, p.brust * 0.35 + p.hals * 0.65, p.hals],
             dick([(0.155, 0.115), (0.16, 0.12), (0.135 * voll, 0.105), (0.175, 0.125), (0.15, 0.1), (0.055, 0.055)]),
             falten=(6, [0, 0, 0.05, 0.02, 0, 0]))
    # Am Hals sieht das Hemd hervor
    schlauch(f, "leinen", [p.hals - [0, 0.025, 0], p.hals + [0, 0.02, 0.004]], [0.068, 0.06], 9, zu=(False, True))
    # Rock oder Kittel folgt den Beinen
    knie = [b[1] for b in p.bein]
    fuss = [b[2] for b in p.bein]
    if art == "frau":
        mk, mf = (knie[0] + knie[1]) / 2, (fuss[0] + fuss[1]) / 2
        wk, wf = abs(knie[0][2] - knie[1][2]) / 2, abs(fuss[0][2] - fuss[1][2]) / 2
        unten = np.array([mf[0], 0.1, mf[2] * 0.45])
        reihe = [p.taille, h, mk * 0.5 + h * 0.5, mk, unten]
        rad = [(0.14, 0.108), (0.185, 0.15), (0.205, 0.18 + wk * 0.4), (0.23, 0.2 + wk * 0.8), (0.27, 0.23 + wf * 0.75)]
        rad = dick(rad)
        saum = [unten - [0, 0.004, 0]] + reihe[::-1]
        innen = [tuple(0.93 * q for q in rad[-1])] + rad[::-1]
        schlauch(f, farbe, saum, innen, zu=(False, False), var=0.45, falten=(9, [0.13, 0.13, 0.12, 0.09, 0.05, 0.015]))
        # Schürze
        weit = [(r[0] + 0.014, r[1] + 0.014) for r in rad]
        if "schuerze" in dazu:
            schlauch(f, zweit, reihe[3::-1], weit[3::-1], zu=(False, False), bogen=VORN, var=0.6,
                     falten=(10, [0.05, 0.05, 0.04, 0.015]))
            kleider.band(f, zweit, p.taille - [0, 0.01, 0], weit[0], 0.022)
    else:
        mk = (knie[0] + knie[1]) / 2
        wk = abs(knie[0][2] - knie[1][2]) / 2
        unten = h * 0.35 + mk * 0.65
        lang = dick([(0.21, 0.19 + wk * 0.65), (0.183, 0.158 + wk * 0.2), (0.144, 0.114)])
        schlauch(
            f,
            farbe,
            [unten - [0, 0.004, 0], unten, h - [0, 0.05, 0], p.taille],
            [tuple(0.92 * q for q in lang[0])] + lang,
            zu=(False, False),
            falten=(8, [0.13, 0.13, 0.09, 0.02]),
        )
        kleider.guertel(f, p, dick([(0.156, 0.126)])[0], "tasche" in dazu)
    # Arme
    for sch, el, ha in p.arm:
        schlauch(
            f,
            farbe,
            [sch + (p.hals - sch) * 0.25, sch, (sch + el) / 2, el * 0.85 + sch * 0.15, el, el * 0.8 + ha * 0.2,
             el * 0.35 + ha * 0.65],
            # In der Armbeuge staucht sich der Stoff
            [0.06, 0.066, 0.056, 0.058, 0.047, 0.055, 0.058 if art == "frau" else 0.047],
            8,
        )
        schlauch(f, "leinen", [el * 0.38 + ha * 0.62, el * 0.25 + ha * 0.75], [0.044, 0.04], 7, zu=(False, True))
        schlauch(f, "haut", [el * 0.35 + ha * 0.65, ha, ha + (ha - el) * 0.3], [0.03, 0.034, 0.018], 6)
    # Kopf
    d = p.kopf
    schlauch(f, "haut", [p.hals - [0, 0.03, 0], d - [0, 0.07, 0]], [0.052, 0.05], 7)
    ring = [(-0.115, 0.03), (-0.09, 0.062), (-0.02, 0.083), (0.05, 0.084), (0.1, 0.06), (0.125, 0.02)]
    schlauch(f, "haut", [d + [0, y, 0.0] for y, _ in ring], [(r, r * 1.12) for _, r in ring], 9)
    f.kasten("haut", d + [0, -0.015, -0.1], (0.012, 0.022, 0.016), ohne="Z")
    haar(f, d, hut, art)
    kleider.dazu(f, p, d, dazu, zweit, dick)
    if traegt:
        m = (p.arm[0][2] + p.arm[1][2]) / 2 + [0, 0.05, -0.1]
        schlauch(
            f,
            "korb",
            [m - [0, 0.12, 0], m, m + [0, 0.08, 0]],
            [(0.17, 0.12), (0.22, 0.15), (0.23, 0.16)],
            9,
            zu=(True, False),
        )
        for i in range(5):
            q = m + [-0.14 + i * 0.07, 0.07 + 0.02 * (i % 2), 0.04 * (-1) ** i]
            schlauch(
                f, ("brot", "apfel", "kohl")[i % 3], [q - [0, 0.05, 0], q, q + [0, 0.05, 0]], [0.03, 0.06, 0.03], 6
            )


def haar(f, d, hut, art):
    """Haube, Hut, Kapuze oder Haar"""
    if hut == "stroh":
        ring = [(0.02, 0.24), (0.045, 0.235), (0.06, 0.1), (0.15, 0.085), (0.165, 0.03)]
        schlauch(f, "stroh", [d + [0, y, 0.01] for y, _ in ring], [r for _, r in ring], 11)
    elif hut == "filz":
        ring = [(0.03, 0.15), (0.05, 0.145), (0.065, 0.1), (0.17, 0.07), (0.19, 0.02)]
        schlauch(f, "filz", [d + [0, y, 0.01] for y, _ in ring], [r for _, r in ring], 10)
    if hut in ("stroh", "filz", "haar"):
        ring = [(-0.06, 0.05), (0.0, 0.088), (0.06, 0.094), (0.115, 0.07), (0.14, 0.02)]
        schlauch(f, "haar", [d + [0, y, 0.022] for y, _ in ring], [(r, r) for _, r in ring], 9)
    if hut == "zopf":
        haar(f, d, "haar", art)
        schlauch(f, "haar", [d + [0, 0.03, 0.1], d + [0, -0.1, 0.13], d + [0, -0.3, 0.13]], [0.035, 0.03, 0.012], 6)
    if hut in ("haube", "kapuze"):
        m = "leinen" if hut == "haube" else "filz"
        ring = [(-0.13, 0.085), (-0.08, 0.095), (0.0, 0.1), (0.07, 0.1), (0.125, 0.075), (0.15, 0.02)]
        schlauch(
            f, m, [d + [0, y, 0.03] for y, _ in ring], [(r, r * (0.95 if hut == "haube" else 1.05)) for _, r in ring], 9
        )
        if hut == "kapuze":
            schlauch(
                f,
                m,
                [d + [0, -0.24, 0.02], d + [0, -0.15, 0.02], d + [0, -0.1, 0.02]],
                [(0.19, 0.14), (0.13, 0.115), (0.09, 0.09)],
                9,
                zu=(False, False),
            )
