"""Klänge der Oberfläche: Auswahl, Heilen, Auftrag, Herzschlag, Name des Gegners"""

import numpy as np

from .instrumente import drum, horn
from .waffen import metal, thump
from .werkzeug import add, env, hall, n, noise, save, sweep, t


def ui_auswahl():
    save("ui_auswahl", hall(metal(0.5, 1450, (1, 2.01), 0.07) * 0.5 + thump(0.5, 320, 200, 0.02) * 0.5, 0.8, 0.1), 0.5)


def heilen():
    s = 2.4
    x = t(s)
    y = (
        sum(
            np.sin(2 * np.pi * f * x * (1 + 0.001 * np.sin(2 * np.pi * 5 * x)))
            * np.exp(-np.maximum(x - a, 0) / 0.7)
            * np.clip((x - a) / 0.12, 0, 1)
            for f, a in ((293.7, 0), (440, 0.10), (587.3, 0.22), (880, 0.36))
        )
        + sweep(noise(s), 900 + 2400 * np.minimum(x / 1.2, 1), 4) * env(s, 0.5, 0.4) * 0.4
    )
    save("heilen", hall(y, 2.8, 0.4), 0.7)


def quest():
    y = np.zeros(n(3))
    for f, a in ((146.8, 0), (220, 0.02), (293.7, 0.5), (440, 0.52)):
        y = add(y, horn(f, 1.8, 0.5), a, 0.5)
    save("quest", hall(y, 3, 0.35), 0.7)


def herz():
    save("herz", add(thump(0.9, 74, 40, 0.09) * 0.9, thump(0.5, 64, 36, 0.08), 0.24, 0.7), 0.9)


def boss_name():
    y = drum(3.0, 44, 0.8) * 1.2
    for f in (73.4, 110, 146.8, 155.6):
        y = add(np.pad(y, (0, max(0, n(4.4) - len(y)))), horn(f, 3.4, 1.0), 0.05, 0.45)
    save("boss_name", hall(y, 4, 0.35))
