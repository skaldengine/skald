"""Köpfe der Erleuchteten und der Zierrat"""

import numpy as np

from sdf import V, noise, st
from skraw import Part, write
from .werkstatt import M, fest, lade


def koepfe():
    """Köpfe der Erleuchteten; die Leiber sind Scans ohne Kopf. Einer liegt gestürzt im Wasser"""
    from hoehle_kopf import kopf

    riss = lambda p, k: (
        k
        * (
            0.010 * noise(p, 3.1, 4, 0.55, 4)
            + 0.034 * st(0.030, 0, np.abs(noise(p, 1.1, 3, 0.5, 6))) * st(0, 0.25, noise(p, 0.9, 2, 0.5, 7))
        )
    )
    flechte = lambda P, N: (
        0.8 * st(0.05, 0.5, noise(P, 1.6, 4, 0.55, 9)) + 0.4 * st(0.4, 0.9, N[:, 1]) * st(-0.1, 0.3, noise(P, 2.5, 3))
    )
    fest(
        "hoehle_kopf",
        lambda p: kopf(p) + riss(p, 1.0),
        (-1.0, -1.7, -1.15),
        (1.0, 1.6, 1.25),
        0.0125,
        "hoehle_kopfstein",
        flechte,
        R=(0.015, 0.05, 0.15, 0.4),
    )
    n = V(-0.62, 0.70, 0.35)
    n /= np.linalg.norm(n)
    fest(
        "hoehle_kopf_gefallen",
        lambda p: np.maximum(
            np.maximum(kopf(p) + riss(p, 1.5), p @ n - 0.92 + 0.16 * noise(p, 1.5, 4)),
            -1.12 - p[:, 1] + 0.12 * noise(p, 1.7, 4, 0.5, 3),
        ),
        (-1.0, -1.4, -1.15),
        (1.0, 1.6, 1.25),
        0.0115,
        "hoehle_kopfstein",
        flechte,
        R=(0.015, 0.05, 0.15, 0.4),
    )
    P, N, U, C, T, m, mats = lade("hoehle_buddha")
    Pk, Nk, _, Ck, Tk, _, _ = lade("hoehle_kopf")
    k = 0.180
    w = np.radians(-9)
    D = np.array([[1, 0, 0], [0, np.cos(w), -np.sin(w)], [0, np.sin(w), np.cos(w)]])
    write(
        M + "hoehle_buddha_ganz.skraw",
        [
            Part("hoehle_buddha", P, N, T, U, C),
            Part("hoehle_kopfstein", Pk @ D.T * k + V(0, 1.685, 0.045), Nk @ D.T, Tk, None, Ck),
        ],
    )  # Haupt größer als am Menschen und leicht geneigt: von unten gesehen stimmt es


def zier():
    import hoehle_zier

    hoehle_zier.zier()
