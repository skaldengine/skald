"""Farben, Netze und der gemeinsame Würfel"""

import os

import numpy as np

import skraw
from orte import ROOT
from sdf import F, V, mesh, noise

OUT = os.path.join(ROOT, "games", "kampf", "models", "")
R = np.random.RandomState(7)


def farbe(P, ao=1.0, var=None, maske=0.0):
    C = np.zeros((len(P), 4), F)
    C[:, 0] = ao
    C[:, 2] = 0.45 + 0.35 * noise(P, 7, 2, seed=3) if var is None else var
    C[:, 3] = maske
    return C.clip(0, 1)


def teil(f, lo, hi, h, mat, maske=0.0):
    P, N, T = mesh(f, lo, hi, h)
    return skraw.Part(mat, P, N, T, None, farbe(P, maske=maske))


def flach(P, T, mat, col=None):
    """offenes, flaches Netz mit Normale nach oben"""
    P = np.asarray(P, F)
    T = np.asarray(T, np.uint32)
    n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])[:, 1]
    T = np.where((n < 0)[:, None], T[:, ::-1], T)
    return skraw.Part(mat, P, np.tile(V(0, 1, 0), (len(P), 1)), T, None, farbe(P) if col is None else col)
