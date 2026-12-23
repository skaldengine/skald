"""Klänge des Abrisshofs, komplett berechnet: angeschlagene Körper klingen mit ihren Eigentönen, Bruch ist eine Wolke
kleiner Schläge. python art/labor/physik/klaenge.py   schreibt games/labor/sounds/physik_*.wav"""

import os
import sys
from pathlib import Path

HIER = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HIER, "..", ".."))
import numpy as np

from klang import werkzeug as w
from klang.werkzeug import add, bp, env, hall, hp, n, noise, sat, save, t

w.OUT = Path(HIER) / ".." / ".." / ".." / "games" / "labor" / "sounds"
R = np.random.default_rng(77)


def toene(s, f0, verh, halt, dunkel=0.6, streu=0.02):
    """Eigentöne: Grundton, Verhältnisse, Nachklang in s. Hohe Töne sterben früher"""
    x, y = t(s), np.zeros(n(s))
    for v in verh:
        f = f0 * v * (1 + R.uniform(-streu, streu))
        if f < 18000:
            y += (
                np.sin(2 * np.pi * f * x + R.uniform(0, 6.3))
                * np.exp(-x / (halt * v**-dunkel))
                * R.uniform(0.4, 1)
                / v**0.35
            )
    return y


def schlag(s, lo, hi, d):
    return bp(noise(s), lo, hi) * env(s, 0.0006, d)


def stein(gross=1.0):
    s = 0.6
    y = toene(s, 620 / gross, (1, 1.62, 2.41, 3.3, 4.9, 6.7), 0.022 * gross) * 0.5
    y += schlag(s, 900 / gross, 7000, 0.008) * 0.9 + schlag(s, 70, 420 / gross, 0.03 * gross) * 1.6
    for _ in range(R.integers(2, 6)):
        add(y, schlag(0.1, 1800, 9000, 0.004), R.uniform(0.02, 0.2), R.uniform(0.05, 0.3))
    return y


def holz(gross=1.0):
    s = 0.7
    y = toene(s, 210 / gross, (1, 2.76, 5.4, 8.9, 13.3), 0.05 * gross, 0.55) * 0.8
    return y + schlag(s, 300, 3500, 0.007) * 0.7 + schlag(s, 60, 260, 0.035) * 1.1


def ton(gross=1.0):
    s = 0.7
    y = toene(s, 980 / gross, (1, 1.47, 2.09, 2.56, 3.4, 4.7, 6.1), 0.06, 0.8) * 0.5
    return y + schlag(s, 1500, 9000, 0.004) * 0.8


def eisen(gross=1.0):
    s = 1.6
    y = toene(s, 540 / gross, (1, 2.76, 3.6, 5.4, 6.8, 8.9, 11.2, 13.3), 0.34 * gross, 0.75) * 0.5
    return y + schlag(s, 1200, 12000, 0.004) * 0.9


def wolke(s, zahl, was, fall=0.3, spaet=0.0):
    """Viele kleine Schläge, dicht am Anfang"""
    y = np.zeros(n(s))
    for _ in range(zahl):
        a = min(R.exponential(fall) + spaet, s - 0.2)
        add(y, was(R.uniform(0.45, 1.5)), a, R.uniform(0.08, 0.5) * np.exp(-a / s))
    return y


def bruch_stein(schwer):
    s = 3.2 if schwer else 1.4
    y = wolke(s, 170 if schwer else 36, stein, 0.55 if schwer else 0.16)
    y += bp(noise(s), 60, 900) * env(s, 0.004, 0.35 if schwer else 0.09) * 1.0
    y += bp(noise(s), 700, 6500) * env(s, 0.002, 0.10 if schwer else 0.04) * 0.7
    if schwer:
        x = t(s)
        y += np.sin(2 * np.pi * (34 * x + 14 * (1 - np.exp(-x * 9)))) * env(s, 0.004, 0.5) * 2.4
        y += bp(noise(s), 25, 120) * env(s, 0.05, 0.9) * 2.2
    return sat(y, 1.5)


def bruch_holz(schwer):
    s = 1.6 if schwer else 0.9
    y = schlag(s, 500, 8000, 0.012) * 1.6 + schlag(s, 90, 700, 0.05) * 1.6
    # Fasern reißen nacheinander: scharfe Knackse, die sich häufen und verebben
    for _ in range(90 if schwer else 34):
        a = min(R.exponential(0.16 if schwer else 0.07), s - 0.1)
        add(y, schlag(0.08, R.uniform(700, 2500), 9000, R.uniform(0.0015, 0.006)), a, R.uniform(0.1, 0.9))
    y += wolke(s, 14 if schwer else 4, holz, 0.3) * 0.9
    return sat(y, 1.6)


def bruch_ton():
    y = schlag(1.3, 900, 12000, 0.012) * 1.4 + schlag(1.3, 150, 900, 0.02)
    return sat(y + wolke(1.3, 46, ton, 0.14) * 1.1, 1.3)


def glocke():
    s = 7.0
    x, y = t(s), np.zeros(n(s))
    # Unterton, Schlagton, Terz, Quinte, Oktave und darüber, jeder doppelt mit leichter Schwebung
    for v, g, h in (
        (0.5, 0.7, 5.5),
        (1, 1, 3.6),
        (1.2, 0.8, 2.8),
        (1.5, 0.35, 2.0),
        (2, 0.9, 2.2),
        (2.51, 0.4, 1.2),
        (3.01, 0.4, 0.9),
        (4.1, 0.35, 0.6),
        (5.4, 0.3, 0.4),
        (6.8, 0.25, 0.25),
    ):
        for d in (-0.45, 0.45):
            y += np.sin(2 * np.pi * (392 * v + d * v) * x + R.uniform(0, 6)) * np.exp(-x / h) * g * 0.5
    return y + schlag(s, 1500, 9000, 0.006) * 0.8


def wumms():
    s = 1.4
    x = t(s)
    y = np.sin(2 * np.pi * (46 * x + 3.2 * (1 - np.exp(-x * 22)))) * env(s, 0.002, 0.16) * 2
    return sat(y + schlag(s, 60, 700, 0.05) * 1.4 + wolke(s, 18, stein, 0.15) * 0.5, 1.7)


def leib():
    s = 0.6
    return sat(
        schlag(s, 45, 260, 0.05) * 2 + schlag(s, 250, 1800, 0.02) * 0.6 + hp(schlag(s, 1500, 6000, 0.03), 1500) * 0.15,
        1.3,
    )


def wurf():
    """Katapult: Sperre schlägt aus, Arm rauscht, prallt an"""
    s = 1.6
    y = np.zeros(n(s))
    add(y, holz(0.8) + eisen(0.7)[: n(0.7)] * 0.5, 0.0, 0.8)
    x = t(0.5)
    add(y, bp(noise(0.5), 180, 1400) * np.sin(np.pi * x / 0.5) ** 3, 0.02, 0.8)
    add(y, holz(2.2) * 1.6 + schlag(0.7, 40, 200, 0.07) * 2, 0.33, 1.3)
    for i in range(12):
        add(y, schlag(0.05, 1200, 5000, 0.003), 0.4 + i * 0.045, 0.2)
    return sat(y, 1.4)


def knall():
    s = 3.4
    x = t(s)
    y = noise(s) * env(s, 0.0005, 0.05) * 1.4 + bp(noise(s), 40, 1200) * env(s, 0.002, 0.28) * 2.2
    y += np.sin(2 * np.pi * (28 * x + 5 * (1 - np.exp(-x * 14)))) * env(s, 0.002, 0.5) * 3
    return sat(y + bp(noise(s), 25, 160) * env(s, 0.06, 1.0) * 2.4, 2.2)


def riss():
    """Stoff reißt: schnelle Folge feiner Knackse"""
    s = 0.55
    y = np.zeros(n(s))
    for a in np.sort(R.uniform(0, 0.4, 150)):
        add(y, schlag(0.03, 1800, 11000, 0.0012), a, R.uniform(0.2, 1) * (0.4 + a))
    return y + bp(noise(s), 1500, 9000) * env(s, 0.18, 0.06) * 0.25


def seil():
    s = 0.7
    return (
        schlag(s, 700, 9000, 0.006) * 1.3 + toene(s, 130, (1, 2.02, 3.05, 4.1), 0.12) * 0.6 + schlag(s, 100, 500, 0.03)
    )


if __name__ == "__main__":
    for i in range(1, 5):
        save(f"physik_stein_{i}", hall(stein(R.uniform(0.8, 1.2)), 0.8, 0.10), 0.8)
        save(f"physik_holz_{i}", hall(holz(R.uniform(0.8, 1.25)), 0.8, 0.10), 0.8)
    for i in range(1, 4):
        save(f"physik_block_{i}", hall(sat(stein(2.0) + schlag(0.6, 40, 200, 0.06) * 2.2, 1.4), 1.2, 0.14), 0.9)
        save(f"physik_ton_{i}", hall(ton(R.uniform(0.85, 1.2)), 0.7, 0.10), 0.7)
        save(f"physik_eisen_{i}", hall(eisen(R.uniform(0.7, 1.3)), 0.9, 0.10), 0.75)
        save(f"physik_bruch_ton_{i}", hall(bruch_ton(), 0.9, 0.12), 0.9)
        save(f"physik_bruch_holz_{i}", hall(bruch_holz(False), 1.0, 0.12), 0.9)
        save(f"physik_bruch_stein_{i}", hall(bruch_stein(False), 1.1, 0.12), 0.9)
        save(f"physik_leib_{i}", hall(leib(), 0.6, 0.08), 0.85)
    for i in (1, 2):
        save(f"physik_einsturz_{i}", hall(bruch_stein(True), 2.4, 0.2), 0.95)
        save(f"physik_splittern_{i}", hall(bruch_holz(True), 1.6, 0.16), 0.95)
    save("physik_glocke", hall(glocke(), 2.5, 0.15), 0.9)
    save("physik_wumms", hall(wumms(), 1.6, 0.16), 0.95)
    save("physik_wurf", hall(wurf(), 1.2, 0.12), 0.9)
    save("physik_knall", hall(knall(), 3.0, 0.22), 0.97)
    save("physik_riss", hall(riss(), 0.6, 0.08), 0.8)
    save("physik_seil", hall(seil(), 0.8, 0.10), 0.85)
