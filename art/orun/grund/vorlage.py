"""Kleinteile einmal rechnen, oft setzen und verbinden"""

import hashlib
import inspect
import os
import pickle

import numpy as np

import skraw
from held_form import nz
from sdf import F, st
from ..ruestung import KASTEN_R, glocke, scheibe, schnalle, wirbel
from ..werk import gussteil
from .gewicht import KOPF
from .knochen import DIR


def setzen(L, M, t, sc, w):
    """Vorlage drehen, verschieben, starr anheften; w(Mitte) → Gewichte"""
    out = []
    J, W = w(np.asarray(t, F)[None])
    for p in L:
        out.append(
            skraw.Part(
                p.mat,
                (p.pos @ np.asarray(M, F).T * sc + np.asarray(t, F)).astype(F),
                (p.nrm @ np.asarray(M, F).T).astype(F),
                p.tris,
                p.uv,
                p.col.copy(),
                np.repeat(J, len(p.pos), 0),
                np.repeat(W, len(p.pos), 0),
            )
        )
        q = out[-1]
        q.col[:, 3] = np.clip(np.maximum(q.col[:, 3], 0.8 * st(0.0, 0.4, nz(q.pos, (17, 9, 17), 4, 0.6, 43))), 0, 1)
    return out


def zusammen(L):
    """Teile gleichen Werkstoffs verbinden"""
    d = {}
    out = []
    for p in L:
        d.setdefault(p.mat, []).append(p)
    for m, q in d.items():
        o = np.cumsum([0] + [len(p.pos) for p in q])
        g = lambda a: np.concatenate([getattr(p, a) for p in q])
        out.append(
            skraw.Part(
                m,
                g("pos"),
                g("nrm"),
                np.concatenate([p.tris.astype(np.int64) + a for p, a in zip(q, o)]).astype(np.uint32),
                np.concatenate([np.zeros((len(p.pos), 2), F) if p.uv is None else p.uv for p in q]).astype(F),
                g("col"),
                g("joints"),
                g("weights"),
            )
        )
    return out


def dreh(x, y):
    """Rahmen aus x- und ungefährer y-Richtung"""
    x = np.asarray(x, float)
    x = x / np.linalg.norm(x)
    z = np.cross(x, y)
    z /= np.linalg.norm(z)
    return np.stack([x, np.cross(z, x), z], 1)


_V = {}
VORL = {
    "wirbel": (wirbel, 0.0007, 560, {0: "o_wirbel"}),
    "glocke": (glocke, 0.0005, 1900, {0: "o_bronze"}),
    "scheibe": (scheibe, 0.0006, 1200, {0: "o_jade"}),
    "schnalle": (schnalle, 0.0006, 15000, {2: "o_bronze", 1: "o_gold", 5: "o_jade", 0: "o_bronze"}),
}


def vorlage(n):
    """Kleinteil, einmal gerechnet und oft gesetzt"""
    if n not in _V:
        c = os.path.join(DIR, "teile", "v_%s.pkl" % n)
        k = hashlib.md5((str(VORL[n][1:]) + inspect.getsource(VORL[n][0])).encode()).hexdigest()
        r = pickle.load(open(c, "rb")) if os.path.exists(c) else (0, 0)
        if r[0] != k:
            f, h, z, m = VORL[n]
            r = (k, gussteil(f(), KASTEN_R[n], h, z, m, KOPF))
            os.makedirs(os.path.dirname(c), exist_ok=True)
            pickle.dump(r, open(c, "wb"))
        _V[n] = r[1]
    return _V[n]
