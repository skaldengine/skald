"""Ordner, Eckenfarben und das Schreiben großer Netze in Stücken"""

import os

import numpy as np

from orte import ROOT
from skraw import Part, write

SPIEL = ROOT + "/games/hoehle/"
M = SPIEL + "models/"
GROB = float(os.environ.get("GROB", 1))  # 2 = halbe Auflösung für den Rohbau


def farbe(ao, var=0.5, maske=0.0, n=None):
    n = n or len(ao)
    return np.stack(
        [np.broadcast_to(ao, n), np.zeros(n), np.broadcast_to(var, n), np.broadcast_to(maske, n)], -1
    ).astype("f4")


def stuecke(T, m):
    """Teilen, bis ein Stück unter 13 200 Dreiecke und 8,6 m Radius hat: nur dann nimmt die Engine es unverändert als
    Strahlennetz (skald-asset/mesh.rs), sonst liegen falsche Schatten darauf"""
    if len(T) <= 13200 and np.linalg.norm(np.ptp(m, 0)) / 2 < 8.3:
        yield T
        return
    a = np.ptp(m, 0).argmax()
    k = (
        m[:, a] < (m[:, a].min() + m[:, a].max()) / 2
        if np.linalg.norm(np.ptp(m, 0)) / 2 >= 8.3
        else m[:, a] < np.median(m[:, a])
    )
    yield from stuecke(T[k], m[k])
    yield from stuecke(T[~k], m[~k])


def schreibe_stuecke(name, mat, netze):
    import glob

    for f in glob.glob(M + name + "*.skraw"):
        os.remove(f)
    nr = 0
    for P, N, T, c, *uv in netze:
        for t in stuecke(T, P[T].mean(1)):
            v, t = np.unique(t, return_inverse=True)
            write(
                M + f"{name}{nr:03d}.skraw",
                [Part(mat, P[v], N[v], t.reshape(-1, 3), uv[0][v] if uv and uv[0] is not None else None, c[v])],
            )
            nr += 1
    print(name, nr, "Stücke", flush=True)
