"""Aus einem groben Netz der Haut wird Kleidung: verfeinern, Falten legen, Schmutz und Schatten in die Ecken"""

import numpy as np

import mensch
import netz
from mensch import vier
import skraw
from sdf import noise

F = np.float32


def falten(p, n, arm, taille):
    """Falten der Jacke: quer zum Arm, um den Ellbogen dichter, an der Taille gestaucht"""
    f = np.zeros(len(p))
    for m in (-1, 1):
        d = mensch.ARM * [m, 1, 1]
        a = p - arm * [m, 1, 1]
        l = a @ d
        q = a - l[:, None] * d
        w = np.arctan2(q[:, 2], q @ mensch.ein([-0.8 * m, -0.6, 0]))
        k = np.clip((np.abs(p[:, 0]) - 0.17) / 0.05, 0, 1) * (p[:, 0] * m > 0)
        z = np.stack([l * 26, np.sin(w) * 0.9, np.cos(w) * 0.9 + m * 3], 1).astype(F)
        r = 1 - np.abs(noise(z, 1, 2, seed=11)) * 2.2
        ell = np.exp(-(((l - 0.27) / 0.10) ** 2)) + 0.6 * np.exp(-(((l - 0.50) / 0.07) ** 2)) + 0.25
        f += k * ell * r * 0.0055
    z = np.stack([p[:, 0] * 7, p[:, 1] * 34 + p[:, 0] * 8, p[:, 2] * 7], 1).astype(F)
    r = 1 - np.abs(noise(z, 1, 2, seed=12)) * 2.2
    k = np.clip((0.19 - np.abs(p[:, 0])) / 0.05, 0, 1)
    f += k * r * (0.0025 + 0.004 * np.exp(-(((p[:, 1] - taille) / 0.07) ** 2)))
    return f


def haut(stoff, p, q, w, mitte=None, uv=None, tq=None, runden=2, rauh=0.3, tun=None):
    """Netz aus Vierecken verfeinern und zu einem fertigen Teil machen"""
    for _ in range(runden):
        p, q, (w,) = netz.fein(p, q, (w,))
        if uv is not None:
            uv, tq = netz.fein_uv(uv, tq)
    n = netz.normalen(p, netz.drei(q))
    if tun:
        p = tun(p, n)
        n = netz.normalen(p, netz.drei(q))
    if uv is None:
        P, N, T, UV, w2 = p, n, netz.drei(q), None, w
    else:
        P, N, UV, T, (w2,) = netz.ecken(p, n, q, uv, tq, (w,))
        UV = UV * [1, -1] + [0, 1]
    C = np.zeros((len(P), 4), F)
    A = netz.nachbarn(q, len(p))
    hohl = p
    for _ in range(4):
        hohl = A @ hohl
    tief = ((hohl - p) * n).sum(1)
    if uv is not None:
        u = np.unique(np.stack([q.ravel(), tq.ravel()], 1), axis=0)
        tief = tief[u[:, 0]]
    C[:, 0] = np.clip(1 - tief * 160, 0.35, 1)
    C[:, 2] = np.clip(0.42 + rauh * noise(P.astype(F), 9, 2, seed=3) - tief * 60, 0, 1)
    return skraw.Part(stoff, P, N, T, UV, C, *vier(w2)), (p, n, w)
