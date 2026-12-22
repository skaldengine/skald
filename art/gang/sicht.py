"""Prüft die Naht: von jeder Stelle, an der beim Wechsel eine Kamera stehen kann, darf kein Strahl über das gemeinsame
Stück hinausreichen.  python art/gang.py sicht"""

import numpy as np

from sdf import F
from .form import kammer
from .linie import GETEILT, NAHT, bei, lage, punkt


def luft(p):
    d = kammer(p)[0]
    return np.maximum(d, (bei(lage(p[:, 0], p[:, 2])[0])[:, 2] - 0.1 - p[:, 1]))


def strahlen(o, r, weit=40.0):
    """Wie weit auf der Mittellinie kommt jeder Strahl? → kleinste und größte Meterzahl"""
    t = np.full(len(o), 0.05)
    lo, hi = lage(o[:, 0], o[:, 2])[0], lage(o[:, 0], o[:, 2])[0]
    da = np.ones(len(o), bool)
    for _ in range(140):
        p = (o + r * t[:, None])[da].astype(F)
        d = luft(p)
        s = lage(p[:, 0], p[:, 2])[0]
        j = np.flatnonzero(da)
        lo[j], hi[j] = np.minimum(lo[j], s), np.maximum(hi[j], s)
        da[j[(d > -0.02) | (t[j] > weit)]] = False
        t[j] += np.maximum(-d * 0.7, 0.03)
        if not da.any():
            break
    return lo, hi


def sicht(n=60000):
    r = np.random.default_rng(1)
    s = r.uniform(NAHT - 6.0, NAHT + 4.0, n)
    b = bei(s)[:, 3]
    o = punkt(s, r.uniform(-0.8, 0.8, n) * b, r.uniform(0.4, 3.2, n)).astype(F)
    o = o[luft(o) < -0.12]
    d = r.normal(size=o.shape)
    d[:, 1] *= 0.45
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    lo, hi = strahlen(o, d)
    print(f"Naht bei {NAHT:.1f} m, Sicht von {lo.min():.1f} bis {hi.max():.1f} m, gemeinsam {GETEILT}")
    print("99,9 % zwischen", np.percentile(lo, 0.1).round(1), np.percentile(hi, 99.9).round(1))
    return lo.min() > GETEILT[0] and hi.max() < GETEILT[1]
