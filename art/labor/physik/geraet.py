"""Katapult, Ketten, Brücke, Glocke und Lampe"""

from formen import *


def glied():
    """Kettenglied, 17 cm lang in x"""
    w = np.arange(32) / 32 * 2 * np.pi
    x = 0.042 * np.sign(np.cos(w)) * np.abs(np.cos(w)) ** 0.8
    z = 0.072 * np.sign(np.sin(w)) * np.abs(np.sin(w)) ** 0.7
    return [schlauch(np.stack([z, 0 * x, x], 1), 0.0135, 12)]


def brett(n):
    """Trittbrett der Hängebrücke: 1,5 m in z, mit Stricken. Die Brücke läuft in x"""
    o = [balken((0, 0, -0.75), (0, 0, 0.75), 0.27, 0.05, 400 + n)]
    for x in (-0.6, 0.6):
        w = np.arange(24) / 24 * 2 * np.pi
        for d in (-0.012, 0.012):
            o.append(schlauch(np.stack([np.sin(w) * 0.148, np.cos(w) * 0.04, x + d + 0 * w], 1), 0.012, 7, True, SEIL))
    return o


def tau():
    """Stück Seil, 26 cm in x, gedreht"""
    o = []
    z = np.linspace(-0.13, 0.13, 26)
    for k in range(3):
        g = z * 55 + k * 2.094
        o.append(schlauch(np.stack([z, 0.0085 * np.cos(g), 0.0085 * np.sin(g)], 1), 0.0098, 8, False, SEIL))
    return o


def rad(x, y, z):
    o = []
    R = 0.36
    for i in range(6):
        w = i / 6 * 2 * np.pi
        p, t, _ = kasten((0.5, 0.055, 0.055), 0.012, 9, i + 40)
        g = w + p[:, 0] / 0.5 * (np.pi / 6 - 0.01)
        q = R - 0.055 + p[:, 1]
        p = np.stack([p[:, 2] + x, np.cos(g) * q + y, np.sin(g) * q + z], 1)
        o.append(teil(HOLZ, p, t, None, faser(p, (0, np.sin(w), np.cos(w))), 0.4))
        o.append(stab((x, y, z), (x, y + np.cos(w + 0.5) * 0.3, z + np.sin(w + 0.5) * 0.3), 0.028, 60 + i))
    p, t = gedreht([(R, -0.05), (R + 0.008, -0.05), (R + 0.008, 0.05), (R, 0.05), (R, -0.05)], 48)
    o.append(teil(EISEN, drehen(p, (0, 0, 90)) + [x, y, z], t))
    p, t = gedreht([(0, -0.09), (0.07, -0.09), (0.085, -0.05), (0.085, 0.05), (0.07, 0.09), (0, 0.09)], 32)
    o.append(teil(HOLZ, drehen(p, (0, 0, 90)) + [x, y, z], t))
    return o


def katapult():
    """Gestell ohne Wurfarm. Achse des Arms bei y 1,35, z 0. Wirft nach −z"""
    o = []
    for i, x in enumerate((-0.8, 0.8)):
        o.append(balken((x, 0.42, -1.75), (x, 0.42, 1.95), 0.19, 0.24, 500 + i))
        o.append(balken((x, 0.5, -0.1), (x, 2.32, -0.1), 0.17, 0.2, 510 + i))
        o.append(balken((x, 0.5, -1.45), (x, 1.95, -0.16), 0.13, 0.13, 520 + i))
        o.append(balken((x, 0.5, 1.2), (x, 1.75, -0.02), 0.13, 0.13, 530 + i))
    for i, z in enumerate((-1.6, 0.95, 1.8)):
        o.append(balken((-0.95, 0.42, z), (0.95, 0.42, z), 0.17, 0.17, 540 + i))
    o.append(balken((-1.0, 2.36, -0.13), (1.0, 2.36, -0.13), 0.24, 0.24, 550))
    # Polster am Anschlag
    w = np.linspace(0, 16 * np.pi, 260)
    o.append(
        schlauch(
            np.stack([w / w[-1] * 0.9 - 0.45, 2.36 + 0.155 * np.cos(w), -0.13 + 0.155 * np.sin(w)], 1),
            0.026,
            8,
            False,
            SEIL,
        )
    )
    # Spannbündel um die Achse
    for s in (-1, 1):
        w = np.linspace(0, 14 * np.pi, 240)
        o.append(
            schlauch(
                np.stack([s * (0.40 + w / w[-1] * 0.28), 1.35 + 0.115 * np.cos(w), 0.115 * np.sin(w)], 1),
                0.022,
                8,
                False,
                SEIL,
            )
        )
        p, t = gedreht([(0, 0), (0.17, 0), (0.18, 0.02), (0.18, 0.05), (0.16, 0.07), (0, 0.07)], 40)
        o.append(teil(EISEN, drehen(p, (0, 0, -90 * s)) + [s * 0.9, 1.35, 0], t))
    o.append(stab((-0.98, 1.35, 0), (0.98, 1.35, 0), 0.06, 7, EISEN))
    # Winde
    o.append(stab((-0.98, 0.75, 1.62), (0.98, 0.75, 1.62), 0.085, 9))
    for s in (-1, 1):
        o.append(balken((s * 0.8, 0.5, 1.62), (s * 0.8, 0.95, 1.62), 0.09, 0.2, 560 + s))
        for g in range(2):
            c, d = np.cos(g * np.pi / 2 + 0.4) * 0.42, np.sin(g * np.pi / 2 + 0.4) * 0.42
            o.append(stab((s * 1.03, 0.75 - c, 1.62 - d), (s * 1.03, 0.75 + c, 1.62 + d), 0.026, 20 + g))
    for x in (-1.06, 1.06):
        for z in (-1.25, 1.35):
            o += rad(x, 0.36, z)
    return o


def arm():
    """Wurfarm: Achse im Ursprung, der Löffel bei z +2,3, liegt waagrecht gespannt nach hinten"""
    o = [stab((0, 0, -0.35), (0, 0, 2.05), 0.085, 5, spitz=0.72, rund=24, lang=24)]
    p, t = gedreht(
        np.concatenate(
            [
                glatt([(0.0, -0.10), (0.12, -0.085), (0.22, -0.01), (0.25, 0.08)], 8),
                glatt([(0.225, 0.08), (0.195, 0.0), (0.11, -0.055), (0, -0.07)], 8),
            ]
        ),
        48,
    )
    o.append(teil(HOLZ, p + [0, 0.04, 2.26], t, None, faser(p, (0, 0, 1)), 0.5))
    for z in (0.25, 0.9, 1.5, 1.95):
        w = np.linspace(0, 10 * np.pi, 120)
        q = 0.093 - z * 0.0115
        o.append(schlauch(np.stack([q * np.cos(w), q * np.sin(w), z + w * 0.0035], 1), 0.009, 6, False, SEIL))
    return o


def kugel():
    p, t, _ = kasten((0.2, 0.2, 0.2), 0.199, 22, 5, 0.006, 0, 0.012)
    p = p / np.linalg.norm(p, axis=1)[:, None] * (0.2 + 0.4 * (np.linalg.norm(p, axis=1) - 0.2))[:, None]
    p += normalen(p, t) * (noise(p, 11, 4, 0.6) * 0.007)[:, None]
    return [teil("physik_stein", p, t)]


def glocke():
    a = glatt(
        [(0.0, 0.0), (0.09, -0.005), (0.135, -0.05), (0.155, -0.18), (0.19, -0.33), (0.265, -0.45), (0.27, -0.475)], 10
    )
    i = glatt([(0.245, -0.475), (0.22, -0.43), (0.165, -0.32), (0.133, -0.18), (0.11, -0.06), (0.0, -0.03)], 10)
    p, t = gedreht(np.concatenate([a, i]), 80)
    if volumen(p, t) < 0:
        t = t[:, ::-1]
    g = np.sin(np.clip((p[:, 1] + 0.41) / 0.012, -3.1, 3.1)) + np.sin(np.clip((p[:, 1] + 0.12) / 0.009, -3.1, 3.1))
    p = p + normalen(p, t) * (g * 0.003)[:, None]
    o = [teil("physik_bronze", p - [0, 0.1, 0], t)]
    w = np.arange(24) / 24 * 2 * np.pi
    o.append(schlauch(np.stack([0.05 * np.cos(w), -0.055 + 0.055 * np.sin(w), 0 * w], 1), 0.017, 10, True, EISEN))
    o.append(stab((0, -0.12, 0), (0, -0.55, 0), 0.014, 3, EISEN))
    p, t, _ = kasten((0.045, 0.045, 0.045), 0.0449, 10)
    o.append(teil(EISEN, p + [0, -0.57, 0], t))
    return o


def galgen():
    """Glockenstuhl: zwei Böcke und ein Joch bei y 2,6"""
    o = []
    for i, x in enumerate((-0.75, 0.75)):
        for k, z in enumerate((-0.6, 0.6)):
            o.append(balken((x, 0, z), (x, 2.55, z * 0.12), 0.14, 0.14, 600 + i * 2 + k))
        o.append(balken((x, 0.9, -0.5), (x, 0.9, 0.5), 0.1, 0.12, 610 + i))
    o.append(balken((-1.0, 2.62, 0), (1.0, 2.62, 0), 0.17, 0.17, 620))
    return o


def lampe():
    """Hängelaterne, Öse im Ursprung"""
    o = []
    w = np.arange(20) / 20 * 2 * np.pi
    o.append(schlauch(np.stack([0.022 * np.cos(w), -0.022 + 0.022 * np.sin(w), 0 * w], 1), 0.005, 8))
    p, t = gedreht([(0, -0.04), (0.03, -0.05), (0.105, -0.115), (0.115, -0.13), (0, -0.13)], 6)
    o.append(teil(EISEN, p, t))
    p, t = gedreht([(0, -0.37), (0.105, -0.37), (0.105, -0.345), (0, -0.34)], 6)
    o.append(teil(EISEN, p, t))
    for k in range(6):
        g = k * np.pi / 3
        x, z = 0.092 * np.cos(g), 0.092 * np.sin(g)
        o.append(stab((x, -0.35, z), (x, -0.125, z), 0.006, k, EISEN, 8, 3))
    p, t = gedreht([(0, -0.34), (0.03, -0.34), (0.03, -0.24), (0.024, -0.235), (0, -0.23)], 20)
    o.append(teil("physik_kerze", p, t))
    return o
