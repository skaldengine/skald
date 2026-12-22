"""Knochen von Umhang und Rock und die Gewichte aller Teile"""

import os

import numpy as np

import held_tuch
from held_ruestung import R
from sdf import F, st

DIR = held_tuch.DIR


# ---------------- Skelett: Umhang nach der Simulation, Rock nach den Beintaschen
def tuch(n):
    d = np.load(os.path.join(DIR, "tuch_%s.npz" % n))
    return d["P"].astype(F)


def schoss_r(y):
    v = (0.985 - y) / 0.42
    return 0.196 + 0.066 * v, 0.172 + 0.050 * v  # Halbachsen der Beintaschen auf Höhe y


def schoss(th, y, off=0.0):
    a, b = schoss_r(y)
    return np.stack(
        [np.sin(th) * (a + off), np.broadcast_to(y, np.shape(th)), -np.cos(th) * (b + off) + 0.004], -1
    ).astype(F)


CC, CR, SC, SR = 7, 6, 10, 3


def skelett():
    from scipy.ndimage import gaussian_filter1d

    P = tuch("umhang")
    n, m = P.shape[:2]
    G = gaussian_filter1d(P, n / 9, axis=0, mode="nearest")
    g = np.stack(
        [
            [G[int(round(a * (n - 1) / (CC - 1))), int(round(b * (m - 1) / CR))] for b in range(CR + 1)]
            for a in range(CC)
        ]
    )
    R.sheet("cape", "chest", g)
    R.sheet(
        "skirt",
        "hips",
        np.stack(
            [
                [schoss(np.array(a / SC * 2 * np.pi), 0.985 - 0.50 * b / SR, -0.02) for b in range(SR + 1)]
                for a in range(SC)
            ]
        ),
    )


skelett()


# ---------------------------------------------------------------- Gewichte
def fest(P, **k):
    """feste Mischung: fest(P, clav_r=.4, arm_r=.6)"""
    J = np.zeros((len(P), 4), np.uint8)
    W = np.zeros((len(P), 4), F)
    for i, (n, w) in enumerate(k.items()):
        J[:, i] = R.i[n]
        W[:, i] = w
    return J, W


def starr(c, n, namen, k=0.05):
    J, W = R.weights(np.atleast_2d(c).astype(F), namen, k)
    return np.repeat(J, n, 0), np.repeat(W, n, 0)  # je Platte (Mitte c) ein Satz für n Ecken


def rock_w(P):
    """Beintaschen, Rock und was daran hängt: oben an der Hüfte, darunter am Oberschenkel der eigenen Seite, vorn und
    hinten in der Mitte weich gemischt.
    Der Stoff der Maschine schwingt höchstens gut 40 Grad aus, im Sprint stieße der Schenkel hindurch"""
    P = np.atleast_2d(P)
    n = len(P)
    t = 0.88 * st(0.955, 0.74, P[:, 1])
    r = st(-0.085, 0.085, P[:, 0])
    J = np.zeros((n, 4), np.uint8)
    J[:] = [R.i["hips"], R.i["leg_l"], R.i["leg_r"], 0]
    return J, np.stack([1 - t, t * (1 - r), t * r, 0 * t], 1).astype(F)


def schurz_w(P):
    """Schurz: geht mit dem Rock, sein freies Ende schwingt am Stoff (vordere Knochenreihe)"""
    P = np.atleast_2d(P)
    J, W = rock_w(P)
    JS, WS = R.sheet_weights("skirt", np.zeros(len(P), F), np.clip((0.985 - P[:, 1]) / 0.50, 0, 1), True)
    return R.blend((J, W), (JS, WS), 0.40 * st(0.86, 0.50, P[:, 1]))


def am(p):
    """starres Teil: überall die Gewichte seiner Mitte"""
    J, W = rock_w(np.asarray(p, F))
    return lambda P: (np.repeat(J, len(P), 0), np.repeat(W, len(P), 0))


def glatt_w(namen, k):
    return lambda P: R.weights(P, namen, k)
