"""Krüge, Fässer, Kisten, Tisch, Schild und Masten"""

from formen import *


def krug(form, seed):
    r = np.random.RandomState(seed)
    aussen = {
        0: [
            (0.10, 0),
            (0.115, 0.02),
            (0.19, 0.16),
            (0.225, 0.32),
            (0.19, 0.47),
            (0.105, 0.56),
            (0.085, 0.62),
            (0.11, 0.68),
        ],
        1: [
            (0.15, 0),
            (0.17, 0.02),
            (0.27, 0.2),
            (0.315, 0.42),
            (0.29, 0.62),
            (0.2, 0.75),
            (0.19, 0.79),
            (0.225, 0.83),
        ],
        2: [
            (0.09, 0),
            (0.10, 0.01),
            (0.13, 0.08),
            (0.15, 0.17),
            (0.125, 0.27),
            (0.07, 0.34),
            (0.055, 0.40),
            (0.075, 0.44),
        ],
    }[form]
    a = glatt(aussen, 9)
    dick = [0.014, 0.018, 0.010][form]
    n = np.gradient(a, axis=0)
    n = np.stack([-n[:, 1], n[:, 0]], 1) / np.linalg.norm(n, axis=1)[:, None]
    i = a + n * dick
    i = i[i[:, 1] > dick * 1.2]
    prof = np.concatenate([[[0, 0]], a, i[::-1], [[0, dick * 1.4]]])
    p, t = gedreht(prof, 72)
    # Rillen vom Drehen und eine Spur Unwucht
    q = np.hypot(p[:, 0], p[:, 2])
    p = p + normalen(p, t) * ((np.sin(p[:, 1] * 420) * 0.0007 + noise(p + seed, 9, 2) * 0.003) * (q > 0.02))[:, None]
    p[:, 0] *= 1 + r.uniform(-0.02, 0.02)
    h = p[:, 1] / p[:, 1].max()
    glasur = np.clip((h - 0.58 + noise(p + 5, 7, 2) * 0.07) * 18, 0, 1)
    o = [teil("physik_ton", p, t, None, None, r.uniform(0.3, 0.7), glasur)]
    if form == 0:
        for s in (-1, 1):
            w = glatt([(s * 0.09, 0.60, 0), (s * 0.17, 0.63, 0), (s * 0.215, 0.55, 0), (s * 0.185, 0.44, 0)], 7)
            o.append(schlauch(w, 0.014, 10, False, "physik_ton"))
    return o


def fass():
    o, n = [], 14
    H = 0.92
    for i in range(n):
        w = i / n * 2 * np.pi
        p, t, _ = kasten((0.5, H / 2, 0.012), 0.004, 9, i)
        y = p[:, 1] / (H / 2)
        bauch = 0.265 + 0.055 * (1 - y * y)
        g = w + p[:, 0] / 0.5 * (np.pi / n - 0.004)
        q = bauch + p[:, 2]
        q += noise(np.stack([g * 0.3 * 40, p[:, 1] * 2.5, p[:, 2]], 1) + i * 3, 1, 3) * 0.0025
        p = np.stack([np.sin(g) * q, p[:, 1] + H / 2, np.cos(g) * q], 1)
        o.append(teil(HOLZ, p, t, None, faser(p, (0, 1, 0)), 0.3 + 0.4 * (i * 0.61 % 1)))
    for y in (0.05, H - 0.07):
        for k, x in enumerate((-0.17, 0, 0.17)):
            l = np.sqrt(0.268**2 - x * x) - 0.006
            o.append(balken((x, y, -l), (x, y, l), 0.165, 0.02, 80 + k))
    for y in (0.07, 0.27, H - 0.27, H - 0.07):
        r = 0.265 + 0.055 * (1 - ((y - H / 2) / (H / 2)) ** 2) + 0.013
        p, t = gedreht(
            [(r, y - 0.022), (r + 0.004, y - 0.022), (r + 0.004, y + 0.022), (r, y + 0.022), (r, y - 0.022)], 64
        )
        o.append(teil(EISEN, p, t))
    return o


def kiste():
    o, n = [], 0
    for z in (-0.33, 0.33):
        for i, y in enumerate((0.09, 0.27, 0.45, 0.63)):
            n += 1
            o.append(balken((-0.36, y, z), (0.36, y, z), 0.03, 0.172, 200 + n))
        for x in (-0.31, 0.31):
            n += 1
            o.append(balken((x, 0.0, z * 1.08), (x, 0.72, z * 1.08), 0.022, 0.09, 200 + n, dreh=90))
    for x in (-0.35, 0.35):
        for i, y in enumerate((0.09, 0.27, 0.45, 0.63)):
            n += 1
            o.append(balken((x, y, -0.312), (x, y, 0.312), 0.03, 0.172, 200 + n))
    for y in (0.02, 0.735):
        for i, x in enumerate((-0.27, -0.09, 0.09, 0.27)):
            n += 1
            o.append(balken((x, y, -0.35), (x, y, 0.35), 0.172, 0.028, 200 + n))
    return o


def tisch():
    o = [
        balken((-0.9, 0.76, z), (0.9, 0.76, z), 0.19, 0.045, 700 + i)
        for i, z in enumerate((-0.39, -0.195, 0, 0.195, 0.39))
    ]
    for i, x in enumerate((-0.7, 0.7)):
        for k, z in enumerate((-0.33, 0.33)):
            o.append(balken((x, 0, z), (x, 0.735, z), 0.09, 0.09, 710 + i * 2 + k))
        o.append(balken((x, 0.7, -0.42), (x, 0.7, 0.42), 0.07, 0.07, 720 + i))
    return o


def schild():
    """Rundschild, Griff im Ursprung, Außenseite −z"""
    o = []
    for i, x in enumerate(np.linspace(-0.36, 0.36, 7)):
        l = np.sqrt(0.45**2 - min(abs(x) + 0.05, 0.42) ** 2)
        b = balken((x, -l, -0.05), (x, l, -0.05), 0.119, 0.016, 900 + i, "physik_schild", dreh=0)
        o.append(b)
    w = np.arange(72) / 72 * 2 * np.pi
    o.append(schlauch(np.stack([0.445 * np.cos(w), 0.445 * np.sin(w), 0 * w - 0.05], 1), 0.015, 10))
    p, t = gedreht(
        np.concatenate(
            [
                glatt([(0, 0.075), (0.05, 0.065), (0.085, 0.02), (0.09, 0.0), (0.12, -0.002)], 6),
                [(0.12, -0.01), (0, -0.01)],
            ]
        ),
        40,
    )
    p, t = (p, t) if volumen(p, t) > 0 else (p, t[:, ::-1])
    o.append(teil(EISEN, drehen(p, (0, -90, 0)) + [0, 0, -0.058], t))
    return o


def mast(h, kopf=True):
    o = [stab((0, 0, 0), (0, h, 0), 0.055, 3, spitz=0.6, lang=30)]
    for k in range(2):
        o.append(
            balken(
                (-0.55 * (k == 0), 0.06 + 0.1 * k, -0.55 * (k == 1)),
                (0.55 * (k == 0), 0.06 + 0.1 * k, 0.55 * (k == 1)),
                0.12,
                0.1,
                800 + k,
            )
        )
    if kopf:
        p, t, _ = kasten((0.06, 0.06, 0.06), 0.0599, 10)
        o.append(teil("physik_bronze", p + [0, h + 0.03, 0], t))
    return o


def bannermast():
    """4,4 m hoch, Querholz bei y 4,1 und z −0,14, daran hängt ein Banner"""
    o = mast(4.4)
    o.append(stab((-0.68, 4.1, -0.1), (0.68, 4.1, -0.1), 0.032, 31))
    w = np.linspace(0, 6 * np.pi, 60)
    o.append(
        schlauch(np.stack([0.07 * np.cos(w), 4.07 + w * 0.0035, -0.05 + 0.095 * np.sin(w)], 1), 0.010, 6, False, SEIL)
    )
    return o


def karren():
    """Kasten des Handkarrens, Räder kommen einzeln dazu. Achsen bei y 0,36, z ±0,62; Deichsel nach -z"""
    o = []
    for i, x in enumerate(np.linspace(-0.42, 0.42, 5)):
        o.append(balken((x, 0.55, -0.95), (x, 0.55, 0.95), 0.2, 0.035, 940 + i))
    for i, z in enumerate((-0.62, 0.62)):
        o.append(balken((-0.6, 0.45, z), (0.6, 0.45, z), 0.11, 0.13, 950 + i))
        o.append(stab((-0.66, 0.36, z), (0.66, 0.36, z), 0.03, 11 + i, EISEN))
    for i, x in enumerate((-0.52, 0.52)):
        for k, y in enumerate((0.68, 0.88)):
            o.append(balken((x, y, -0.95), (x, y, 0.95), 0.03, 0.17, 960 + 2 * i + k))
        for k, z in enumerate((-0.85, 0.0, 0.85)):
            o.append(balken((x * 1.06, 0.5, z), (x * 1.06, 1.0, z), 0.05, 0.05, 970 + 3 * i + k))
    for i, z in enumerate((-0.93, 0.93)):
        for k, y in enumerate((0.68, 0.88)):
            o.append(balken((-0.5, y, z), (0.5, y, z), 0.03, 0.17, 980 + 2 * i + k))
    for i, x in enumerate((-0.36, 0.36)):
        o.append(stab((x, 0.5, -0.8), (x, 0.62, -2.05), 0.032, 21 + i))
    o.append(stab((-0.46, 0.6, -1.98), (0.46, 0.6, -1.98), 0.028, 23))
    return o
