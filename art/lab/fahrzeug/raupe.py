"""Eine Planierraupe zu `preset = "tank"`: Wanne, Kabine, Schild, dazu Rollen, Zahnrad und Kettenglied."""

import numpy as np

from bau import Bau, turn

GELB = "fahrzeug_raupe"


def roll(name, r, wide, teeth=0):
    b = Bau()
    for g in (-1, 1):
        for a, c in ((-1, 1), (1, -1)):
            m = g * wide * 0.3
            b.tube("fahrzeug_stahl", (m + a * wide * 0.17, 0, 0), (m + c * wide * 0.17, 0, 0), r, 28)
    b.tube("fahrzeug_schwarz", (-wide / 2, 0, 0), (wide / 2, 0, 0), r * 0.5, 20)
    b.tube(GELB, (wide * 0.44, 0, 0), (wide * 0.5, 0, 0), r * 0.62, 24)
    for k in range(teeth):
        t = 2 * np.pi * k / teeth
        m = turn("x", np.degrees(-t))
        c = m @ np.array([0, 0, r])
        b.box("fahrzeug_stahl", c - [wide * 0.1, 0.03, 0.03], c + [wide * 0.1, 0.03, 0.03], 0.008, m)
    b.save(name)


def raupe():
    b = Bau()
    for g in (-1, 1):
        # Rahmen der Laufwerke und Kotflügel
        b.box(GELB, (g * 1.02, 0.50, -2.45), (g * 1.10, 0.92, 2.40), 0.03)
        b.box(GELB, (g * 1.02, 1.26, -2.3), (g * 1.56, 1.32, 2.5), 0.02)
        b.box("fahrzeug_schwarz", (g * 1.1, 0.62, -2.3), (g * 1.2, 0.80, 2.3), 0.02)
    b.box(GELB, (-1.02, 0.45, -2.6), (1.02, 1.35, 2.7), 0.06)
    b.box(GELB, (-0.72, 1.3, -2.55), (0.72, 1.98, -0.55), 0.10)
    for k in range(6):
        b.box("fahrzeug_schwarz", (-0.55, 1.40 + k * 0.085, -2.58), (0.55, 1.44 + k * 0.085, -2.5), 0.008)
        for g in (-1, 1):
            b.box("fahrzeug_schwarz", (g * 0.70, 1.42 + k * 0.07, -2.2), (g * 0.735, 1.455 + k * 0.07, -1.1), 0.006)
    b.tube("fahrzeug_stahl", (0.42, 1.95, -1.5), (0.42, 2.55, -1.5), 0.05, 16)
    # Kabine: Pfosten, Scheiben, Dach
    b.box(GELB, (-0.86, 1.3, -0.5), (0.86, 1.62, 1.35), 0.04)
    for x in (-0.82, 0.82):
        for z in (-0.46, 0.42, 1.30):
            b.box(GELB, (x - 0.045, 1.55, z - 0.045), (x + 0.045, 2.52, z + 0.045), 0.012)
        b.box("fahrzeug_glasdunkel", (x - 0.012, 1.6, -0.42), (x + 0.012, 2.46, 1.26), 0.004)
    for z in (-0.46, 1.30):
        b.box("fahrzeug_glasdunkel", (-0.78, 1.6, z - 0.012), (0.78, 2.46, z + 0.012), 0.004)
    b.box(GELB, (-0.95, 2.48, -0.66), (0.95, 2.58, 1.45), 0.04)
    for g in (-1, 1):
        b.box("fahrzeug_lens", (g * 0.55, 2.32, -0.62), (g * 0.80, 2.46, -0.50), 0.02)
        b.box("fahrzeug_lamp_red", (g * 0.75, 1.1, 2.68), (g * 0.98, 1.22, 2.73), 0.01)
        # Arme und Zylinder des Schilds
        b.box(GELB, (g * 0.80, 0.42, -3.15), (g * 0.95, 0.62, -1.4), 0.03)
        for a, c in (((g * 0.45, 1.25, -2.5), (g * 0.5, 0.95, -3.15)),):
            b.tube("fahrzeug_chrome", a, c, 0.05, 14), b.tube("fahrzeug_chrome", c, a, 0.05, 14)
    # Schild: gewölbt, aus schmalen Streifen
    t = np.linspace(-0.6, 0.6, 9)
    y, z = 0.72 + 0.62 * np.sin(t) / np.sin(0.6), -3.12 - 0.30 * (1 - np.cos(t)) * 2.4
    for k in range(8):
        a = np.degrees(np.arctan2(z[k + 1] - z[k], y[k + 1] - y[k]))
        c, h = (
            np.array([0, (y[k] + y[k + 1]) / 2, (z[k] + z[k + 1]) / 2]),
            np.hypot(y[k + 1] - y[k], z[k + 1] - z[k]) / 2,
        )
        b.box(GELB, c - [1.62, h + 0.004, 0.035], c + [1.62, h + 0.004, 0.035], 0.004, turn("x", a))
    for g in (-1, 1):
        b.box(GELB, (g * 1.60, 0.12, -3.42), (g * 1.65, 1.34, -3.02), 0.01)
    b.box("fahrzeug_stahl", (-1.63, 0.08, -3.42), (1.63, 0.2, -3.36), 0.01)
    b.save("raupe")
    roll("raupe_rolle", 0.33, 0.42), roll("raupe_vorn", 0.33, 0.42), roll("raupe_hinten", 0.28, 0.42, 13)
    # Ein Glied: der Ursprung liegt in der Lauffläche, unten sind Platte und Steg
    b = Bau()
    b.box("fahrzeug_stahl", (-0.225, -0.012, -0.10), (0.225, 0.018, 0.10), 0.006)
    b.box("fahrzeug_stahl", (-0.225, -0.05, -0.022), (0.225, -0.01, 0.0), 0.005)
    for g in (-1, 1):
        b.box("fahrzeug_nut", (g * 0.05, 0.015, -0.11), (g * 0.09, 0.05, 0.11), 0.006)
    b.save("raupe_glied")
