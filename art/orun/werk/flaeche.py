"""Umfang einer Fläche nach Bogenlänge"""

import numpy as np


def ring_auf(f, y, off, n=720):
    """Umfang einer Fläche f(th, y, off) nach Bogenlänge: Funktion Länge → Winkel, Gesamtlänge"""
    th = np.linspace(0, 2 * np.pi, n + 1)
    P = f(th, y, off)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    return (lambda s: np.interp(np.asarray(s) % L[-1], L, th)), L[-1]
