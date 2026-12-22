"""Schickt Schnitt und Körper an Blender und holt den gefallenen Stoff ab"""

import os

import numpy as np

from held_form import netz
from orte import ROOT
from sdf import F

DIR = os.path.join(ROOT, "cache", "art", "orun")
BL = r"C:\Program Files\Blender Foundation\Blender 5.3\blender.exe"


def sim(
    name,
    P,
    S,
    fest,
    form,
    koerper=None,
    bilder=110,
    guete=7,
    masse=0.35,
    steif=18,
    biegung=0.35,
    selbst=True,
    reibung=8,
    zu=False,
    nach=24,
):
    """P Anfangslage, S flacher Schnitt (beide (u·v, 3)), form = (u, v) Punkte, zu = Ring über u"""
    import subprocess

    n, m = form
    i = np.arange(n if zu else n - 1)[:, None]
    j = np.arange(m - 1)[None]
    a = (i * m + j).ravel()
    b = (((i + 1) % n) * m + j).ravel()
    Q = np.stack([a, b, b + 1, a + 1], 1)
    if koerper is None:
        KP, KT = np.zeros((0, 3)), np.zeros((0, 3), int)
    else:
        KP, _, KT = netz(koerper[0], koerper[1], koerper[2], koerper[3])
        K = koerper[0]
        P = P.astype(F)  # nichts darf im Körper anfangen, sonst zerreißt es den Stoff
        for _ in range(12):
            d = K(P)
            g = np.stack([K(P + e_) - K(P - e_) for e_ in np.eye(3, dtype=F) * 0.002], 1)
            g /= np.linalg.norm(g, axis=1)[:, None].clip(1e-6)
            P = P + g * np.clip(0.0075 - d, 0, 0.02)[:, None] * (fest < 0.5)[:, None]
    e, o = os.path.join(DIR, name + "_ein.npz"), os.path.join(DIR, "tuch_" + name + ".npz")
    np.savez(
        e,
        P=P,
        S=S,
        Q=Q,
        fest=fest.astype(F),
        KP=KP,
        KT=KT.astype(int),
        bilder=bilder,
        guete=guete,
        masse=masse,
        steif=steif,
        biegung=biegung,
        selbst=selbst,
        reibung=reibung,
        nach=nach,
    )
    lauf = os.path.join(os.path.dirname(os.path.abspath(__file__)), "blender_lauf.py")
    t = subprocess.run(
        [BL, "--background", "--threads", "6", "--factory-startup", "--python", lauf, "--", e, o],
        capture_output=True,
        text=True,
        timeout=1500,
    )
    print(t.stdout[-400:], t.stderr[-1500:])
    r = np.load(o)["P"]
    np.savez(o, P=r.reshape(n, m, 3), S=S.reshape(n, m, 3), zu=zu)
    os.remove(e)
    return r
