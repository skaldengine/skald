"""Baut Orun aus allen Teilen: Verdeckung, Halt für den Stoff, Schreiben des Modells"""

import os
import traceback

import numpy as np
from scipy.spatial import cKDTree

import skraw
from held_form import Strahl, verdeckung
from orte import ROOT
from sdf import F, V
from .form import R
from .grund import ROH, hole
from . import teile, stoffe  # tragen ihre Teile ins Lager ein, in dieser Reihenfolge

ZIEL = lambda z: os.path.join(ROOT, "cache", "art", "models", "orun_zorn.skraw" if z else "orun.skraw")
HAAR = {"o_bart2", "o_haar2", "o_faden", "o_faden2", "o_faden3", "o_quaste", "o_moosblatt", "o_flechte"}
NADELN = {"o_seide": 0.020, "o_robe": 0.020, "o_borte": 0.020, "o_leinen": 0.022, "o_banner": 0.014}


def verdecken(L):
    """Verdeckung über alle Teile: nah und kräftig, dazu weiter und schwach. Haare zählen nur halb"""
    P = np.concatenate([p.pos for p in L])
    o = np.cumsum([0] + [len(p.pos) for p in L])
    T = np.concatenate([p.tris.astype(np.int64) + a for p, a in zip(L, o)])
    S = Strahl(P, T)
    for p in L:
        h = p.mat in HAAR
        a = verdeckung(S, p.pos, p.nrm, 8 if h else 22, 0.035 if h else 0.05, 0.0006)
        b = 1.0 if h else verdeckung(S, p.pos, p.nrm, 10, 0.16, 0.001, 7)
        k = a ** (0.6 if h else 1.15) * (1 if h else 0.45 + 0.55 * b)
        p.col[:, 0] = np.clip(k, 0.30 if p.mat in NADELN else 0.10, 1)


def nadeln(L):
    """Hält Stoff im groben Strahlennetz an seinen Falten fest: Ecken, die zwei Werkstoffe teilen, rührt die
    Maschine nicht an. In regelmäßigem Abstand bekommt je eine Stoffecke ein winziges, verdecktes
    Dreieck aus einem anderen Werkstoff"""
    out = []
    for p in L:
        if p.mat not in NADELN or len(p.tris) < 3000:
            continue
        d = NADELN[p.mat]
        z = np.floor(p.pos / d).astype(np.int64)
        m = np.abs(p.pos - (z + 0.5) * d).sum(1)
        o = np.lexsort((m, z[:, 2], z[:, 1], z[:, 0]))
        k = np.r_[True, np.any(np.diff(z[o], axis=0) != 0, axis=1)]
        i = o[k]
        Q = p.pos[i]
        b = cKDTree(Q)
        weg = np.zeros(len(Q), bool)
        for a, c in sorted(b.query_pairs(d * 0.55)):
            weg[c] |= not weg[a]
        i = i[~weg]
        q, N = p.pos[i], p.nrm[i]
        x = np.cross(N, V(0.31, 0.9, 0.3))
        x /= np.linalg.norm(x, axis=1)[:, None].clip(1e-6)
        P = np.stack([q, q - N * 0.0004 + x * 0.0002, q - N * 0.0004 - x * 0.0002], 1).reshape(-1, 3).astype(F)
        C = np.repeat(p.col[i], 3, 0)
        C[:, 0] = 0.1
        out.append(
            skraw.Part(
                "o_dunkel",
                P,
                np.repeat(N, 3, 0),
                np.arange(len(P), dtype=np.uint32).reshape(-1, 3),
                np.zeros((len(P), 2), F),
                C,
                np.repeat(p.joints[i], 3, 0),
                np.repeat(p.weights[i], 3, 0),
            )
        )
    return out


def heil(n, z, neu):
    if not os.environ.get("WEITER"):
        return hole(n, z, neu)
    try:
        return hole(n, z, neu)
    except Exception:
        print("FEHLER", n, traceback.format_exc()[-900:], flush=True)
        return []


def sammeln(z, neu=()):
    return [
        (n, heil(n, z, neu))
        for n in ROH
        if n not in os.environ.get("OHNE", "").split()
        and not (os.environ.get("NUR") and n not in os.environ["NUR"].split())
    ]


def bau(z, neu=()):
    A = sammeln(z, neu)
    L = [p for _, q in A for p in q]
    print("  " + ", ".join("%s %d" % (n, sum(len(p.tris) for p in q)) for n, q in A))
    verdecken(L)
    N = nadeln(L)
    L += N
    d = {}
    for p in L:
        d.setdefault(p.mat, []).append(p)
    skraw.write(ZIEL(z), [p for m in sorted(d) for p in d[m]], R.bones())
    print(
        "Dreiecke",
        sum(len(p.tris) for p in L),
        "Nadeln",
        sum(len(p.tris) for p in N),
        "Knochen",
        len(R.b),
        "Werkstoffe",
        len(d),
        sorted(d),
        flush=True,
    )
