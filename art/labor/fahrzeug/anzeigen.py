"""Leuchtende Anzeigen im Armaturenbrett."""

import numpy as np
from form import Mesh
from koerper import join


def lit(x, y, w, h, lean=0.0):
    """Leuchtendes Feld einer Anzeige, `lean`: schräg gestellt"""
    p = [(x + lean * h, y + h, 0), (x, y, 0), (x + w, y, 0), (x + w + lean * h, y + h, 0)]
    return Mesh(p, [(0, 0, 1)] * 4, [(0, 1, 2), (0, 2, 3)])


def gauges():
    """Drehzahl als steigende Balken, darunter Gang und Werte"""
    bars = [lit(-0.098 + k * 0.0098, 0.004, 0.0072, 0.010 + 0.022 * (k / 19) ** 1.6, 0.25) for k in range(16)]
    frame = [lit(-0.098, -0.004, 0.196, 0.0012), lit(-0.020, -0.038, 0.0012, 0.030), lit(0.020, -0.038, 0.0012, 0.030)]
    # Ziffer des Gangs aus Strichen, links und rechts Zeilen
    digit = [lit(-0.007, y, 0.014, 0.003) for y in (-0.036, -0.0245, -0.013)]
    digit += [lit(0.0045, -0.034, 0.003, 0.023)]
    rows = [lit(x, -0.016 - k * 0.0095, w, 0.004) for x in (-0.094, 0.030) for k, w in enumerate((0.055, 0.036, 0.046))]
    return join(bars + frame + digit + rows)


def lines():
    """Zeilen mit Werten und eine Kurve"""
    rows = [lit(-0.084, 0.040 - k * 0.013, w, 0.0055) for k, w in enumerate((0.060, 0.044, 0.052, 0.030))]
    rows += [lit(0.030, 0.040 - k * 0.013, w, 0.0055) for k, w in enumerate((0.030, 0.046, 0.024, 0.040))]
    t = np.linspace(0, 1, 24)
    y = -0.040 + 0.022 * np.abs(np.sin(5 * t)) * (1 - 0.5 * t)
    wave = [lit(-0.084 + 0.168 * a, b, 0.0055, 0.002) for a, b in zip(t, y)]
    return join(rows + wave)
