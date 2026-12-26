import os
import sys
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", ".."))
import numpy as np
import synth as w
from synth import add, bp, env, hall, hp, n, noise, sat, save, t

w.OUT = Path(HERE) / ".." / ".." / ".." / "tests" / "lab" / "sounds"
R = np.random.default_rng(77)


def tones(s, f0, ratio, halt, dark=0.6, litter=0.02):
    x, y = t(s), np.zeros(n(s))
    for v in ratio:
        f = f0 * v * (1 + R.uniform(-litter, litter))
        if f < 18000:
            y += (
                np.sin(2 * np.pi * f * x + R.uniform(0, 6.3))
                * np.exp(-x / (halt * v**-dark))
                * R.uniform(0.4, 1)
                / v**0.35
            )
    return y


def hit(s, lo, hi, d):
    return bp(noise(s), lo, hi) * env(s, 0.0006, d)


def stone(big=1.0):
    s = 0.6
    y = tones(s, 620 / big, (1, 1.62, 2.41, 3.3, 4.9, 6.7), 0.022 * big) * 0.5
    y += hit(s, 900 / big, 7000, 0.008) * 0.9 + hit(s, 70, 420 / big, 0.03 * big) * 1.6
    for _ in range(R.integers(2, 6)):
        add(y, hit(0.1, 1800, 9000, 0.004), R.uniform(0.02, 0.2), R.uniform(0.05, 0.3))
    return y


def wood(big=1.0):
    s = 0.7
    y = tones(s, 210 / big, (1, 2.76, 5.4, 8.9, 13.3), 0.05 * big, 0.55) * 0.8
    return y + hit(s, 300, 3500, 0.007) * 0.7 + hit(s, 60, 260, 0.035) * 1.1


def tone(big=1.0):
    s = 0.7
    y = tones(s, 980 / big, (1, 1.47, 2.09, 2.56, 3.4, 4.7, 6.1), 0.06, 0.8) * 0.5
    return y + hit(s, 1500, 9000, 0.004) * 0.8


def iron(big=1.0):
    s = 1.6
    y = tones(s, 540 / big, (1, 2.76, 3.6, 5.4, 6.8, 8.9, 11.2, 13.3), 0.34 * big, 0.75) * 0.5
    return y + hit(s, 1200, 12000, 0.004) * 0.9


def cloud(s, number, was, fall=0.3, late=0.0):
    y = np.zeros(n(s))
    for _ in range(number):
        a = min(R.exponential(fall) + late, s - 0.2)
        add(y, was(R.uniform(0.45, 1.5)), a, R.uniform(0.08, 0.5) * np.exp(-a / s))
    return y


def breakage_stone(heavy):
    s = 3.2 if heavy else 1.4
    y = cloud(s, 170 if heavy else 36, stone, 0.55 if heavy else 0.16)
    y += bp(noise(s), 60, 900) * env(s, 0.004, 0.35 if heavy else 0.09) * 1.0
    y += bp(noise(s), 700, 6500) * env(s, 0.002, 0.10 if heavy else 0.04) * 0.7
    if heavy:
        x = t(s)
        y += np.sin(2 * np.pi * (34 * x + 14 * (1 - np.exp(-x * 9)))) * env(s, 0.004, 0.5) * 2.4
        y += bp(noise(s), 25, 120) * env(s, 0.05, 0.9) * 2.2
    return sat(y, 1.5)


def breakage_wood(heavy):
    s = 1.6 if heavy else 0.9
    y = hit(s, 500, 8000, 0.012) * 1.6 + hit(s, 90, 700, 0.05) * 1.6
    for _ in range(90 if heavy else 34):
        a = min(R.exponential(0.16 if heavy else 0.07), s - 0.1)
        add(y, hit(0.08, R.uniform(700, 2500), 9000, R.uniform(0.0015, 0.006)), a, R.uniform(0.1, 0.9))
    y += cloud(s, 14 if heavy else 4, wood, 0.3) * 0.9
    return sat(y, 1.6)


def breakage_tone():
    y = hit(1.3, 900, 12000, 0.012) * 1.4 + hit(1.3, 150, 900, 0.02)
    return sat(y + cloud(1.3, 46, tone, 0.14) * 1.1, 1.3)


def bell():
    s = 7.0
    x, y = t(s), np.zeros(n(s))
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
    return y + hit(s, 1500, 9000, 0.006) * 0.8


def wumms():
    s = 1.4
    x = t(s)
    y = np.sin(2 * np.pi * (46 * x + 3.2 * (1 - np.exp(-x * 22)))) * env(s, 0.002, 0.16) * 2
    return sat(y + hit(s, 60, 700, 0.05) * 1.4 + cloud(s, 18, stone, 0.15) * 0.5, 1.7)


def torso():
    s = 0.6
    return sat(
        hit(s, 45, 260, 0.05) * 2 + hit(s, 250, 1800, 0.02) * 0.6 + hp(hit(s, 1500, 6000, 0.03), 1500) * 0.15,
        1.3,
    )


def toss():
    s = 1.6
    y = np.zeros(n(s))
    add(y, wood(0.8) + iron(0.7)[: n(0.7)] * 0.5, 0.0, 0.8)
    x = t(0.5)
    add(y, bp(noise(0.5), 180, 1400) * np.sin(np.pi * x / 0.5) ** 3, 0.02, 0.8)
    add(y, wood(2.2) * 1.6 + hit(0.7, 40, 200, 0.07) * 2, 0.33, 1.3)
    for i in range(12):
        add(y, hit(0.05, 1200, 5000, 0.003), 0.4 + i * 0.045, 0.2)
    return sat(y, 1.4)


def bang():
    s = 3.4
    x = t(s)
    y = noise(s) * env(s, 0.0005, 0.05) * 1.4 + bp(noise(s), 40, 1200) * env(s, 0.002, 0.28) * 2.2
    y += np.sin(2 * np.pi * (28 * x + 5 * (1 - np.exp(-x * 14)))) * env(s, 0.002, 0.5) * 3
    return sat(y + bp(noise(s), 25, 160) * env(s, 0.06, 1.0) * 2.4, 2.2)


def crack():
    s = 0.55
    y = np.zeros(n(s))
    for a in np.sort(R.uniform(0, 0.4, 150)):
        add(y, hit(0.03, 1800, 11000, 0.0012), a, R.uniform(0.2, 1) * (0.4 + a))
    return y + bp(noise(s), 1500, 9000) * env(s, 0.18, 0.06) * 0.25


def rope():
    s = 0.7
    return (
        hit(s, 700, 9000, 0.006) * 1.3 + tones(s, 130, (1, 2.02, 3.05, 4.1), 0.12) * 0.6 + hit(s, 100, 500, 0.03)
    )


if __name__ == "__main__":
    for i in range(1, 5):
        save(f"physics_stone_{i}", hall(stone(R.uniform(0.8, 1.2)), 0.8, 0.10), 0.8)
        save(f"physics_wood_{i}", hall(wood(R.uniform(0.8, 1.25)), 0.8, 0.10), 0.8)
    for i in range(1, 4):
        save(f"physics_block_{i}", hall(sat(stone(2.0) + hit(0.6, 40, 200, 0.06) * 2.2, 1.4), 1.2, 0.14), 0.9)
        save(f"physics_tone_{i}", hall(tone(R.uniform(0.85, 1.2)), 0.7, 0.10), 0.7)
        save(f"physics_iron_{i}", hall(iron(R.uniform(0.7, 1.3)), 0.9, 0.10), 0.75)
        save(f"physics_breakage_tone_{i}", hall(breakage_tone(), 0.9, 0.12), 0.9)
        save(f"physics_breakage_wood_{i}", hall(breakage_wood(False), 1.0, 0.12), 0.9)
        save(f"physics_breakage_stone_{i}", hall(breakage_stone(False), 1.1, 0.12), 0.9)
        save(f"physics_torso_{i}", hall(torso(), 0.6, 0.08), 0.85)
    for i in (1, 2):
        save(f"physics_collapse_{i}", hall(breakage_stone(True), 2.4, 0.2), 0.95)
        save(f"physics_splinter_{i}", hall(breakage_wood(True), 1.6, 0.16), 0.95)
    save("physics_bell", hall(bell(), 2.5, 0.15), 0.9)
    save("physics_wumms", hall(wumms(), 1.6, 0.16), 0.95)
    save("physics_toss", hall(toss(), 1.2, 0.12), 0.9)
    save("physics_bang", hall(bang(), 3.0, 0.22), 0.97)
    save("physics_crack", hall(crack(), 0.6, 0.08), 0.8)
    save("physics_rope", hall(rope(), 0.8, 0.10), 0.85)
