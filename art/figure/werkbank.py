"""Baut alle Teile einer Figur parallel, merkt sich fertige und macht aus Flächen fertige Teile"""

import os
import time

import numpy as np

import skraw
from orte import ROOT
from sdf import F, ev, mesh, noise, occlusion
from .stoff import DETAIL

OUT = os.path.join(ROOT, "cache", "art", "models")

JOBS = {}


def part(fig, mat):
    def d(f):
        JOBS.setdefault(fig, []).append((f.__name__, mat, f))
        return f

    return d


def _run(a):
    # Fertige Teile bleiben im Zwischenspeicher, bis sich ihr Quelltext ändert
    import inspect, hashlib, pickle

    fig, i, force = a
    name, mat, f = JOBS[fig][i]
    t = time.time()
    key = hashlib.md5((inspect.getsource(f) + str(DETAIL)).encode()).hexdigest()
    c = os.path.join(ROOT, "cache", "art", "parts", "%s_%s.pkl" % (fig, name))
    r = None
    if not force and os.path.exists(c):
        with open(c, "rb") as h:
            k, r = pickle.load(h)
            r = r if k == key else None
    if r is None:
        r = f()
        r = r if isinstance(r, list) else [r]
        os.makedirs(os.path.dirname(c), exist_ok=True)
        with open(c, "wb") as h:
            pickle.dump((key, r), h, 5)
    n = sum(len(x.tris) for x in r)
    for x in r:
        x.mat = x.mat or mat
    return name, r, n, time.time() - t


def build(fig, model, rig, force=()):
    import multiprocessing as mp

    J = range(len(JOBS[fig]))
    parts = []
    with mp.Pool(min(11, len(J))) as p:
        for name, r, n, t in p.imap(_run, [(fig, i, JOBS[fig][i][0] in force) for i in J]):
            parts += r
            print("  %-12s %8d Dreiecke %5.1f s" % (name, n, t), flush=True)
    skraw.write(os.path.join(OUT, model + ".skraw"), parts, rig.bones())


def ganz(p, teil=0.01):
    """Wirft lose Krümel weg: Stücke mit weniger als `teil` der Dreiecke"""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    n = len(p.pos)
    T = p.tris
    c = connected_components(
        coo_matrix((np.ones(len(T) * 2, np.int8), (np.r_[T[:, 0], T[:, 1]], np.r_[T[:, 1], T[:, 2]])), (n, n)), False
    )[1]
    k = np.bincount(c[T[:, 0]])
    p.tris = T[k[c[T[:, 0]]] >= teil * len(T)]
    i, j = np.unique(p.tris, return_inverse=True)
    p.tris = j.reshape(-1, 3).astype(np.uint32)
    for a in ("pos", "nrm", "uv", "col", "joints", "weights"):
        setattr(p, a, getattr(p, a)[i])
    return p


def solid(f, lo, hi, h, wts, env=None, col=None, uv=None, mat=None):
    """Fläche → fertiges Teil. wts(P) → (joints, weights); env: weitere Formen für Verdeckung; col(P,N,C) ändert
    Eckfarben"""
    P, N, T = mesh(f, lo, hi, h * DETAIL)
    g = f if env is None else (lambda p: np.minimum(f(p), env(p)))
    C = np.zeros((len(P), 4), F)
    C[:, 0] = occlusion(g, P, N)
    k = max(0.012, 2.5 * h)
    k = ev(f, P - N * k) / k
    C[:, 2] = np.clip(0.42 + 0.30 * noise(P, 9, 2, seed=3), 0, 1) + 1.5 * np.clip(
        k - np.median(k) - 0.08, 0, 0.5
    )  # Kanten heller: dort reibt sich alles ab
    if col is not None:
        col(P, N, C)
    J, W = wts(P)
    return skraw.Part(mat, P, N, T, uv(P) if uv else None, C.clip(0, 1), J, W)
