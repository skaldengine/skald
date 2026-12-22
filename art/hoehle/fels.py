"""Wände der Halle. Der Gang dorthin steht in gang/"""

import numpy as np

from hoehle_form import hohl
from sdf import F, ev, mesh as netz, noise, st
from skraw import Part, write
from .ausgabe import GROB, M, farbe, schreibe_stuecke


def huelle():
    """Fels in Stücken; dahinter liegt ein grober Mantel, der die Sonne von außen abhält"""

    P, N, T = netz(hohl, (-60, -3.4, -68), (60, 70, 33.2), 0.30 * GROB, B=10, grow=2.6)
    N = -N
    T = T[:, ::-1].copy()
    m = P[T].mean(1)
    r = np.hypot(m[:, 0], m[:, 2])
    weg = ((r < 20.6) & (m[:, 1] < 0.3)) | (m[:, 1] > 69) | (m[:, 2] > 33)
    T = T[~weg]
    v, T = np.unique(T, return_inverse=True)
    T = T.reshape(-1, 3)
    P, N = P[v], N[v]
    ao = np.ones(len(P), F)
    for R in (0.35, 0.9, 2.2):
        ao *= 0.5 + 0.5 * np.clip(-ev(hohl, P + N * R) / R, 0, 1) ** 0.8
    # Maske: heller Kalksinter, wo Wasser läuft: in den Fahnen und an der Decke
    w = np.clip(
        st(0.02, 0.30, noise(P, (0.5, 0.05, 0.5), 3, 0.5, 7) + 0.25 * noise(P, 0.09, 3, 0.5, 8))
        * st(1.5, 6, P[:, 1])
        + 0.35 * st(-0.2, -0.8, N[:, 1]) * st(8, 20, P[:, 1]),
        0,
        1,
    )
    print("Hülle", len(P), len(T), flush=True)
    C = farbe(ao.clip(0.18, 1), 0.5 + 0.5 * noise(P, 0.7, 2), w)

    schreibe_stuecke("hoehle_fels", "hoehle_fels", [(P, N, T, C)])
    P, N, T = netz(lambda p: hohl(p) - 2.6, (-62, -6, -70), (62, 72, 131), 1.1, B=10, grow=3)
    m = P[T].mean(1)
    T = T[(m[:, 1] < 70) & (m[:, 1] > -4)]
    write(M + "hoehle_mantel.skraw", [Part("hoehle_fels", P, -N, T[:, ::-1], None, farbe(np.full(len(P), 0.3)))])
