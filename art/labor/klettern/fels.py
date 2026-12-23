"""Fels, Mauer, Leiter, Balken und Seil des Parcours. python art/labor/klettern/fels.py [GROB]"""

import glob, os, sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from form import WAND, F, fels
from sdf import ev, mesh, noise, st
from skraw import Part, write
import gelaende

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
M = ROOT + "/games/labor/models/"
GROB = float(sys.argv[1]) if len(sys.argv) > 1 else 1.0


def stuecke(T, m):
    """Höchstens 13 200 Dreiecke und 8,3 m Radius je Stück, dann nimmt die Engine es unverändert als Strahlennetz"""
    weit = np.linalg.norm(np.ptp(m, 0)) / 2
    if len(T) <= 13200 and weit < 8.3:
        yield T
        return
    a = np.ptp(m, 0).argmax()
    k = m[:, a] < (m[:, a].min() + m[:, a].max()) / 2 if weit >= 8.3 else m[:, a] < np.median(m[:, a])
    yield from stuecke(T[k], m[k])
    yield from stuecke(T[~k], m[~k])


def schreibe(name, mat, P, N, T, C):
    n = 0
    for t in stuecke(T, P[T].mean(1)):
        v, t = np.unique(t, return_inverse=True)
        write(M + f"{name}{n:02d}.skraw", [Part(mat, P[v], N[v], t.reshape(-1, 3), None, C[v])])
        n += 1
    return n


def boden_bei(p):
    a, y = boden_bei.karte
    i = np.clip((p[:, [2, 0]] + gelaende.HALB) / gelaende.RASTER, 0, len(a) - 1.001)
    k = i.astype(int)
    return y[k[:, 0], k[:, 1]]


def netz():
    """Fein, wo geklettert wird, gröber an der Rückwand. An der Naht überlappen sich die beiden."""
    fein = mesh(fels, (-24, -5.2, -17.0), (26.5, 19.5, 38), 0.085 * GROB, B=10, grow=2.6)
    grob = mesh(fels, (-24, -5.2, -28.6), (26.5, 19.5, -15.8), 0.16 * GROB, B=10, grow=2.6)
    P, N, T = [], [], []
    o = 0
    for (p, n, t), k in ((fein, 1), (grob, -1)):
        z = p[t].mean(1)[:, 2]
        t = t[(z + 16.4) * k > -0.15]
        P, N, T = P + [p], N + [n], T + [t + o]
        o += len(p)
    return np.concatenate(P), np.concatenate(N), np.concatenate(T)


def felsen():
    P, N, T = netz()
    m = P[T].mean(1)
    g = boden_bei(m)
    weg = (m[:, 1] < g - 0.5) | (m[:, 2] < -27.5) | (m[:, 1] < -5)
    # Die Rückseite des Berges und tiefer Fels unter Wasser: sieht niemand
    n = N[T].mean(1)
    weg |= (m[:, 2] < -18.5) & (n[:, 2] < 0.1) & (n[:, 1] < 0.8)
    weg |= (m[:, 2] < -14.5) & (np.abs(m[:, 0] - 1) > 21) & (n[:, 2] < 0.1)
    T = T[~weg]
    v, T = np.unique(T, return_inverse=True)
    T = T.reshape(-1, 3)
    P, N = P[v], N[v]
    print("Fels", len(P), len(T), flush=True)
    ao = np.ones(len(P), F)
    for R in (0.12, 0.4, 1.1, 2.6):
        ao *= 0.55 + 0.45 * np.clip(ev(fels, P + N * R) / R, 0, 1) ** 0.8
    # Maske: Moos auf ebenen, feuchten Lagen und in Mulden, nah am Wasser mehr
    moos = st(0.55, 0.9, N[:, 1]) * st(-0.25, 0.35, noise(P, 0.6, 4, 0.55, 81))
    moos = np.maximum(moos, st(0.8, 0.3, ao) * 0.5 * st(0, 0.4, noise(P, 0.9, 3, 0.5, 83)))
    C = np.stack([ao.clip(0.15, 1), 0 * ao, 0.5 + 0.5 * noise(P, 0.5, 3, 0.5, 85), moos.clip(0, 1)], 1)
    m = P[T].mean(1)
    wand = np.ones(len(T), bool)
    for k, (lo, hi) in enumerate(WAND):
        wand &= (m[:, k] > lo) & (m[:, k] < hi)
    wand &= N[T].mean(1)[:, 2] > 0.35
    # Spuren vom Klettern: heller Kalk an den Griffen, statt Moos
    CW = C.copy()
    kalk = st(0.10, 0.35, noise(P, (1.3, 2.6, 1.3), 2, 0.5, 51)) * st(-0.1, 0.3, noise(P, 2.2, 2, 0.5, 87))
    CW[:, 3] = kalk * 0.9
    for f in glob.glob(M + "klettern_fels[0-9]*.skraw") + glob.glob(M + "klettern_wand[0-9]*.skraw"):
        os.remove(f)
    a = schreibe("klettern_fels", "klettern_fels", P, N, T[~wand], C)
    b = schreibe("klettern_wand", "klettern_wand", P, N, T[wand], CW)
    return a, b


def szene(a, b):
    """Liste der Stücke hinter die Marke in der Szene schreiben"""
    p = ROOT + "/games/labor/scenes/klettern.toml"
    marke = "# ---------------- Rock pieces, written by art/labor/klettern/fels.py\n"
    t = open(p, encoding="utf8").read().split(marke)[0].rstrip() + "\n\n" + marke
    for name, n, mehr in (("fels", a, ""), ("wand", b, "climb = true\n")):
        for k in range(n):
            t += f'[[entity]]\nmodel = "klettern_{name}{k:02d}"\n'
            t += f'tags = ["fels"]\ncollider = {{ shape = "mesh" }}\n{mehr}'
    open(p, "w", encoding="utf8", newline="\n").write(t)


def boden():
    F_ = gelaende.felder()
    a, y = F_[0], F_[3]
    boden_bei.karte = (a, y)
    gelaende.schreibe_hoehen(ROOT + "/games/labor/klettern_boden.hgt", a, y)
    write(M + "klettern_boden.skraw", [t for _, t in gelaende.netz(*F_)])


if __name__ == "__main__":
    boden()
    n = felsen()
    print("Stücke:", *n)
    szene(*n)
