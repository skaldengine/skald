"""Setzt den neuen Drachen zusammen und schreibt ihn"""

import os

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from skraw_lesen import lies

from skraw import write
from .masse import ART, F, ROH
from .schuppenkleid import haut, schuppen, vorbild
from .umbau import alte_ellipsen, bauch_kamm, behalten, beine, kopf_fahne


def netz():
    m = lies(os.path.join(ROH, "drache_roh.skraw"))
    H = m["h"]
    P = m["P"].astype(F)
    T = m["T"]
    MA = m["M"]
    J = m["J"]
    G = m["W"].astype(F) / 255
    mats = H["materials"]
    bones = H["bones"]
    B = np.zeros((len(bones), 3))
    for i, b in enumerate(bones):
        B[i] = np.array(b["pos"]) + (B[b["parent"]] if b["parent"] >= 0 else 0)
    name = [b["name"] for b in bones]
    bein = {l: [name.index(f"leg_{l}_{k}") for k in range(3)] for l in ("fl", "fr", "hl", "hr")}
    V = len(P)
    g = coo_matrix((np.ones(len(T) * 2), (np.r_[T[:, 0], T[:, 1]], np.r_[T[:, 1], T[:, 2]])), (V, V))
    _, teil = connected_components(g, False)
    nt = teil.max() + 1
    zt = np.bincount(teil, P[:, 2], nt) / np.bincount(teil, minlength=nt)
    mt = np.zeros(nt, int)
    mt[teil[T[:, 0]]] = MA
    z_, A, E = alte_ellipsen(P, T, MA, mats)
    NB, N, Q, w = beine(m, P, J, G, mats, B, bein, teil, nt, zt, mt)
    kopf_fahne(P, T, MA, mats, B, name, NB, Q, w)
    teile, col = behalten(m, T, MA, J, G, mats, N, Q, w)
    bauch_kamm(m, P, T, MA, mats, z_, A, E, w, teile, col)
    la, lb, lh, ln, uv0, st, vc = vorbild(m, P, T, MA, teil, nt, A, E, w, col)
    schuppen(teile, la, lb, lh, ln, uv0, st, vc)
    haut(teile)
    nb = []
    for i, b in enumerate(bones):
        nb.append(
            dict(
                name=b["name"],
                parent=b["parent"],
                pos=[float(x) for x in NB[i] - (NB[b["parent"]] if b["parent"] >= 0 else 0)],
                rot=[0, 0, 0, 1],
            )
        )
    for p in teile:
        p.nrm = p.nrm / np.linalg.norm(p.nrm, axis=1)[:, None].clip(1e-9)
    write(os.path.join(ART, "models", "drache.skraw"), teile, nb)
