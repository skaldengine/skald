"""Maße und Knochen des Lindwurms"""

import os

import numpy as np

import sdf as S
from orte import ROOT as W

ART = os.path.join(W, "cache", "art")
F = np.float32
V = S.V
PI = np.pi
FEIN = float(os.environ.get("FEIN", 1))
ss = S.st


def gl(x, m, s):
    return np.exp(-(((x - m) / s) ** 2))


def einheit(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True).clip(1e-9)


# ---------------------------------------------------------------- Skelett (rechte Seite x > 0, links gespiegelt)
NS, LS = 26, 15.6
GL = LS / (NS - 1)
SCH, ELL, HAND = V(0.62, 0.52, 4.45), V(3.35, 0.78, 5.75), V(6.75, 0.98, 3.45)
FING = [
    [V(6.75, 0.98, 3.45), V(9.5, 1.12, 3.35), V(11.7, 0.98, 4.15), V(13.3, 0.70, 5.75)],
    [V(6.75, 0.95, 3.5), V(8.75, 1.05, 5.0), V(10.4, 0.88, 7.0), V(11.5, 0.55, 9.35)],
    [V(6.7, 0.93, 3.55), V(7.55, 1.0, 5.6), V(8.2, 0.82, 8.0), V(8.5, 0.45, 10.5)],
    [V(6.62, 0.92, 3.6), V(6.2, 0.95, 5.7), V(5.75, 0.78, 8.0), V(5.2, 0.42, 10.3)],
]
HUE, KNI, FER, BAL = V(0.50, -0.18, 7.55), V(1.02, -1.25, 6.65), V(0.98, -1.95, 7.95), V(0.98, -2.55, 7.45)
ZEHEN = ((-0.30, -0.62, 1), (0, -0.78, 1), (0.30, -0.62, 1), (0.04, 0.50, 0.8))
BON = []
IDX = {}


def bone(n, p, pos):
    IDX[n] = len(BON)
    BON.append((n, -1 if p is None else IDX[p], np.asarray(pos, float)))


for i in range(NS):
    bone(f"spine_{i:02}", None if i == 0 else f"spine_{i - 1:02}", (0, 0, i * GL))
bone("head", "spine_00", (0, 0.04, -0.10))
bone("jaw", "head", (0, -0.16, -0.24))
for s, x in (("l", -1), ("r", 1)):
    m = V(x, 1, 1)
    bone(f"fl_{s}_0", "spine_07", SCH * m)
    bone(f"fl_{s}_1", f"fl_{s}_0", ELL * m)
    bone(f"fl_{s}_2", f"fl_{s}_1", HAND * m)
    bone(f"daumen_{s}", f"fl_{s}_2", (HAND + V(-0.05, 0.1, -0.1)) * m)
    for k in range(4):
        for j in range(3):
            bone(f"f{k}_{s}_{j}", f"fl_{s}_2" if j == 0 else f"f{k}_{s}_{j - 1}", FING[k][j] * m)
    for k in range(3):
        for j, t in enumerate((0.35, 1.25)):
            a, b = FING[k], FING[k + 1]
            i = int(t)
            q = t - i
            p = ((a[i] * (1 - q) + a[i + 1] * q) + (b[i] * (1 - q) + b[i + 1] * q)) / 2
            bone(f"tuch{k}_{s}_{j}", f"fl_{s}_2" if j == 0 else f"tuch{k}_{s}_0", p * m)
    bone(f"tuch3_{s}_0", f"fl_{s}_1", V(3.9, 0.75, 6.2) * m)
    bone(f"tuch3_{s}_1", f"tuch3_{s}_0", V(3.4, 0.62, 8.0) * m)
    bone(f"vorn_{s}", f"fl_{s}_0", V(3.2, 0.85, 4.4) * m)
    bone(f"bein_{s}_0", "spine_12", HUE * m)
    bone(f"bein_{s}_1", f"bein_{s}_0", KNI * m)
    bone(f"bein_{s}_2", f"bein_{s}_1", FER * m)
    bone(f"zeh_{s}_0", f"bein_{s}_2", BAL * m)
    bone(f"zeh_{s}_1", f"bein_{s}_2", (BAL + V(0, 0.05, 0.22)) * m)
POS = np.array([b[2] for b in BON])
