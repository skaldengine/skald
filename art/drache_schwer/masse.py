"""Ordner, Maße des Umbaus und weiche Übergänge"""

import os

import numpy as np

import sdf as S
from orte import ROOT as W

ROH = os.path.join(W, "cache", "roh")
ART = os.path.join(W, "cache", "art")
F = np.float64
PI = np.pi
KOPF, BEIN, FAHNE = 1.5, 1.8, 1.7
ANGEL = np.array([0, 0, 0.35])
GLIED = 40.7333 / 47


def ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def gl(x, m, s):
    return np.exp(-(((x - m) / s) ** 2))


def rau(p, f, o=3, seed=0):
    return S.noise(np.asarray(p, np.float32), f, o, 0.5, seed)


def wink(a):
    return (a + PI) % (2 * PI) - PI
