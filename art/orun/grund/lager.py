"""Lager fertiger Teile. Wer mit @baue markiert ist, gehört zu Orun"""

import hashlib
import inspect
import os
import pickle
import time

from .knochen import DIR

ROH = {}


def baue(f):
    ROH[f.__name__] = f
    return f


def hole(n, z, neu=()):
    """Teil aus dem Lager oder neu, wenn sich sein Quelltext geändert hat"""
    f = ROH[n]
    c_ = os.path.join(DIR, "teile", "%s_%d.pkl" % (n, z))
    k = hashlib.md5(inspect.getsource(f).encode()).hexdigest()
    r = None
    t = time.time()
    if os.path.exists(c_) and n not in neu and "alle" not in neu:
        a, r = pickle.load(open(c_, "rb"))
        r = r if a == k else None
    if r is None:
        r = f(z)
        os.makedirs(os.path.dirname(c_), exist_ok=True)
        pickle.dump((k, r), open(c_, "wb"), 5)
        print("%-12s %8d Dreiecke %5.1f s" % (n, sum(len(p.tris) for p in r), time.time() - t), flush=True)
    return r
