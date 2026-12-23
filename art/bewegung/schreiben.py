"""Posen ausdünnen und als anims/<figur>.toml schreiben"""

import math
import os

import numpy as np

from orte import ROOT
from .backen import backen
from .felder import AUS, NEUTRAL, ST, TOL, V4
from .posen import lies

SPIEL = os.path.join(ROOT, "games", "klamm")


def ausduennen(t, A):
    M = np.array([np.concatenate([np.atleast_1d(P[f]) for f in AUS]) for P in A])
    tol = np.concatenate([np.full(len(np.atleast_1d(A[0][f])), TOL[f]) for f in AUS])
    keep = [0]
    i = 0
    n = len(t)
    while i < n - 1:
        j = min(i + 1, n - 1)
        best = j
        while j < n and j - i <= 14:
            u = ((t[i : j + 1] - t[i]) / (t[j] - t[i]))[:, None]
            e = np.abs(M[i : j + 1] - (M[i] + (M[j] - M[i]) * u)) / tol
            if e.max() <= 1:
                best = j
                j += 1
            else:
                break
        i = best
        keep.append(i)
    return keep


def zahl(v, s):
    x = round(float(v), s)
    return ("%g" % x) if x != 0 else "0"


def text(name, c, t, A):
    s = [f"[{name}]"]
    for k in ("loop", "upper"):
        if c.get(k):
            s.append(f"{k} = true")
    if c.get("mask"):
        s.append(f'mask = "{c["mask"]}"')

    def um(P):
        return tuple(
            int(math.floor((x + 180) / 360))
            for x in (P["hips_rot"][0], P["hips_rot"][1], P["foot_l"][3], P["foot_r"][3])
        )

    def klapp(P, n):
        P = {k: v.copy() for k, v in P.items() if k != "zeig"}
        P["hips_rot"][0] -= 360 * n[0]
        P["hips_rot"][1] -= 360 * n[1]
        P["foot_l"][3] -= 360 * n[2]
        P["foot_r"][3] -= 360 * n[3]
        return P

    U = [um(P) for P in A]
    keep = sorted(set(ausduennen(t, A)) | {j for i in range(1, len(A)) if U[i] != U[i - 1] for j in (i - 1, i)})
    s.append("key = [")
    last = {}
    folge = []
    for i in keep:
        if i and U[i] != U[i - 1]:
            folge.append((i, t[i] - 0.0004, klapp(A[i], U[i - 1])))
        folge.append((i, t[i], klapp(A[i], U[i])))
    for i, ti, P in folge:
        q = [f"t = {zahl(ti, 4)}"]
        if i:
            q.append('ease = "linear"')
        elif c.get("frei"):
            q.append("exact = 1")
        for f in AUS:
            v = np.atleast_1d(P[f])
            d = ST.get(f, 1)
            x = zahl(v[0], d) if len(v) == 1 else "[" + ", ".join(zahl(a, d) for a in v) + "]"
            if f in V4:
                x = "[" + ", ".join(zahl(a, 3) for a in v[:3]) + ", " + zahl(v[3], 0) + "]"
            if last.get(f) != x and not (i == 0 and np.allclose(v, NEUTRAL[f])):
                q.append(f"{f} = {x}")
            last[f] = x
        s.append("  { " + ", ".join(q) + " },")
    s.append("]")
    if c.get("event"):
        s.append(
            "event = ["
            + ", ".join(
                '{ t = %s, name = "%s"%s }' % (zahl(e[0], 3), e[1], ", value = %s" % e[2] if len(e) > 2 else "")
                for e in c["event"]
            )
            + "]"
        )
    return "\n".join(s), len(keep)


def alles(fig):
    posen, clips = lies(fig)
    L = []
    s = [
        f"# Gebacken mit art/bewegung.py aus art/posen/{fig}.toml. "
        f"Nicht von Hand ändern: Quelle ändern, dann python art/bewegung.py {fig}"
    ]
    nk = 0
    for n, c in clips.items():
        t, A = backen(fig, n, c, posen, clips, L)
        x, k = text(n, c, t, A)
        s.append(x)
        nk += k
    p = os.path.join(SPIEL, "anims", fig + ".toml")
    # Was von Hand am Ende steht, bleibt
    alt = open(p, encoding="utf8").read() if os.path.exists(p) else ""
    rest = alt[alt.index("\n# Von Hand:") :] if "\n# Von Hand:" in alt else ""
    open(p, "w", encoding="utf8", newline="\n").write("\n".join(s) + "\n" + rest)
    print(f"{fig}: {len(clips)} Bewegungen, {nk} Schlüssel, {os.path.getsize(p) / 1e3:.0f} kB")
    return L
