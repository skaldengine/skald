"""Schwung, Metall und Treffer"""

import numpy as np

from .werkzeug import R, add, bell, bp, curve, env, hall, hp, lp, n, noise, sat, save, sine, stereo, sweep, t


def swing(s, lo, hi, body=0.5, sharp=0.5):
    x = t(s) / s
    e = bell(x, 0.42, 0.17) + 0.25 * bell(x, 0.6, 0.22)
    f = lo + (hi - lo) * bell(x, 0.42, 0.22)
    y = (
        sweep(noise(s), f, 2.2) * e
        + sweep(noise(s), f * 0.42, 1.6) * e * body * 1.4
        + hp(noise(s), 5200) * bell(x, 0.40, 0.08) * sharp * 0.30
    )
    # Klinge singt leise mit
    y += (
        sum(np.sin(2 * np.pi * f0 * t(s) + p) for f0, p in ((1870, 0), (3110, 1), (4730, 2)))
        * bell(x, 0.5, 0.2)
        * 0.012
        * sharp
    )
    return y


def metal(s, base, ratio, decay, bright=1.0):
    x = t(s)
    y = 0
    for i, r in enumerate(ratio):
        f = base * r
        a = bright**i / (1 + i * 0.35)
        y = y + a * np.sin(2 * np.pi * f * x * (1 + R.normal() * 0.0008) + R.uniform(0, 6)) * np.exp(
            -x / (decay / (1 + i * 0.28))
        ) * (1 + 0.18 * np.sin(2 * np.pi * R.uniform(3, 9) * x))
    return y


STAHL = (1, 1.51, 2.32, 2.76, 3.64, 4.21, 5.40, 6.13, 7.77, 8.93)
EIS = (1, 1.27, 1.93, 2.41, 3.17, 4.03, 5.11, 6.47, 8.02)


def shards(s, cnt, lo, hi, dec=0.05, spread=0.35):
    y = np.zeros(n(s))
    for _ in range(cnt):
        a = R.exponential(spread)
        f = np.exp(R.uniform(np.log(lo), np.log(hi)))
        d = R.uniform(0.3, 1.4) * dec
        add(y, metal(min(d * 6, s), f, EIS[:4], d, 0.8) * R.uniform(0.05, 0.5), a)
    return y


def thump(s, f0, f1, d, drive=1.5):
    return sat(sine(f1 + (f0 - f1) * np.exp(-t(s) / (d * 0.22))) * env(s, 0.002, d), drive)


def hieb(i):
    save(f"hieb_{i}", stereo(swing((0.34, 0.38, 0.31)[i - 1], 420, (2300, 2000, 2700)[i - 1]), 0.0004))


def hieb_schwer(i):
    save(
        f"hieb_schwer_{i}",
        hall(
            swing(0.62, 160, 1350, 1.2, 0.7) + 0.5 * lp(noise(0.62), 120) * bell(t(0.62) / 0.62, 0.45, 0.16) * 3,
            1.0,
            0.08,
        ),
    )


def boss_hieb(i):
    save(
        f"boss_hieb_{i}",
        hall(
            swing(0.95, 70, 700, 1.6, 0.3) + 1.4 * bp(noise(0.95), 30, 110) * bell(t(0.95) / 0.95, 0.45, 0.2), 1.6, 0.14
        ),
    )


def treffer_eis(i):
    s = 0.9
    y = (
        thump(s, 210, 62, 0.10) * 0.9
        + bp(noise(s), 900, 7800) * env(s, 0.001, 0.022) * 1.0
        + shards(s, 26, 1500, 8200, 0.035, 0.07) * 1.1
        + metal(s, 620 * R.uniform(0.9, 1.1), EIS, 0.10, 0.8) * 0.35
    )
    save(f"treffer_eis_{i}", hall(sat(y, 1.4), 1.4, 0.13))


def treffer_held(i):
    s = 0.55
    y = (
        thump(s, 170, 52, 0.11, 2.2)
        + bp(noise(s), 180, 1500) * env(s, 0.002, 0.045) * 0.8
        + bp(noise(s), 2200, 5200) * env(s, 0.001, 0.013) * 0.5
    )
    save(f"treffer_held_{i}", hall(y, 1.0, 0.07))


def klirren(i):
    s = 1.7
    y = (
        metal(s, (940, 1130)[i - 1], STAHL, 0.42, 0.92)
        + bp(noise(s), 2600, 12000) * env(s, 0.0005, 0.012) * 2.2
        + thump(s, 260, 90, 0.05) * 0.7
    )
    save(f"klirren_{i}", hall(y, 1.6, 0.16))


def ausweichen(i):
    s = 0.42
    x = t(s) / s
    y = (
        sweep(noise(s), 260 + 700 * bell(x, 0.35, 0.2), 1.0) * bell(x, 0.36, 0.2)
        + bp(noise(s), 1500, 6000) * bell(x, 0.72, 0.12) * 0.28
    )
    save(f"ausweichen_{i}", stereo(y))


def perfekt():
    s = 1.6
    x = t(s)
    y = (
        sum(
            np.sin(2 * np.pi * f * x) * np.exp(-x / d) * a
            for f, d, a in ((587, 0.7, 0.5), (880, 0.6, 0.4), (1174, 0.5, 0.3), (2349, 0.3, 0.12))
        )
        * np.minimum(1, x / 0.03)
        + sweep(noise(s), 3000 * np.exp(-x * 3) + 200, 3) * env(s, 0.01, 0.3) * 0.5
    )
    save("perfekt", hall(y, 2.6, 0.4))


def ziehen():
    s = 2.6
    x = t(s)
    scrape = (
        sweep(noise(s), 2300 + 3800 * np.minimum(x / 0.55, 1) ** 1.6, 5)
        * curve(s, (0, 0), (0.02, 0.5), (0.2, 1), (0.235, 0), (1, 0))
        * (1 + 0.5 * np.sin(2 * np.pi * 74 * x))
    )
    y = (
        scrape * 1.6
        + hp(noise(s), 6000) * curve(s, (0, 0), (0.05, 0.15), (0.21, 0.35), (0.24, 0), (1, 0))
        + add(np.zeros(n(s)), metal(2.0, 1240, STAHL, 0.75, 0.93), 0.53, 0.42)
        + add(np.zeros(n(s)), shards(0.8, 18, 2500, 9000, 0.03, 0.12), 0.5, 0.5)
    )
    save("ziehen", hall(y, 2.8, 0.3))
