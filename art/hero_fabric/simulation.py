import os
import subprocess

import numpy as np

from hero_form import mesh
from places import ROOT
from sdf import F

DIR = os.path.join(ROOT, "cache", "art", "hero")
BL = r"C:\Program Files\Blender Foundation\Blender 5.3\blender.exe"


def sim(
    name,
    P,
    S,
    firm,
    form,
    body=None,
    pictures=110,
    quality=7,
    mass=0.35,
    stiff=18,
    bend=0.35,
    self=True,
    friction=8,
    shut=False,
    after=24,
):
    n, m = form
    i = np.arange(n if shut else n - 1)[:, None]
    j = np.arange(m - 1)[None]
    a = (i * m + j).ravel()
    b = (((i + 1) % n) * m + j).ravel()
    Q = np.stack([a, b, b + 1, a + 1], 1)
    if body is None:
        KP, KT = np.zeros((0, 3)), np.zeros((0, 3), int)
    else:
        KP, _, KT = mesh(body[0], body[1], body[2], body[3])
        K = body[0]
        P = P.astype(F)
        for _ in range(12):
            d = K(P)
            g = np.stack([K(P + e_) - K(P - e_) for e_ in np.eye(3, dtype=F) * 0.002], 1)
            g /= np.linalg.norm(g, axis=1)[:, None].clip(1e-6)
            P = P + g * np.clip(0.0075 - d, 0, 0.02)[:, None] * (firm < 0.5)[:, None]
    e, o = os.path.join(DIR, name + "_into.npz"), os.path.join(DIR, "fabric_" + name + ".npz")
    np.savez(
        e,
        P=P,
        S=S,
        Q=Q,
        firm=firm.astype(F),
        KP=KP,
        KT=KT.astype(int),
        pictures=pictures,
        quality=quality,
        mass=mass,
        stiff=stiff,
        bend=bend,
        self=self,
        friction=friction,
        after=after,
    )
    run = os.path.join(os.path.dirname(os.path.abspath(__file__)), "blender_run.py")
    t = subprocess.run(
        [BL, "--background", "--threads", "6", "--factory-startup", "--python", run, "--", e, o],
        capture_output=True,
        text=True,
        timeout=1500,
    )
    print(t.stdout[-400:], t.stderr[-1500:])
    r = np.load(o)["P"]
    np.savez(o, P=r.reshape(n, m, 3), S=S.reshape(n, m, 3), shut=shut)
    os.remove(e)
    return r
