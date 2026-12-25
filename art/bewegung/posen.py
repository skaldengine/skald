import os
import tomllib

from orte import ROOT
from .felder import NEUTRAL


def lies(fig):
    with open(os.path.join(ROOT, "art", "posen", fig + ".toml"), "rb") as f:
        d = tomllib.load(f)
    return d.pop("_posen", {}), d


def posen_von(P, name):
    q = dict(P[name])
    b = posen_von(P, q.pop("p")) if "p" in q else dict(NEUTRAL)
    b.update(q)
    return b


def erste(name, posen, clips):
    c = clips[name]
    k = c["key"][0]
    b = c.get("base")
    p = posen_von(posen, b) if b in posen else dict(NEUTRAL)
    p.update({a: v for a, v in k.items() if a in NEUTRAL})
    return p
