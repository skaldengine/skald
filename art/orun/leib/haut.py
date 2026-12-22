"""Runzeln, Nägel und Adern; Rahmen der Hand"""

import numpy as np

from held_form import nz
from sdf import F, V
from ..form import R, o_

MH = np.stack([R.d, o_, V(0, 0, 1)], 1)


def Ph(x, u, z):
    return R.W + R.d * x + o_ * u + V(0, 0, z)


KN = (float((R.K - R.W) @ R.d), float((R.K - R.W) @ o_))  # Drehpunkt der Finger in (längs, außen)


def auf(q, g):
    """Fingerpunkte (längs, außen, z) um den Fingerknochen zurückdrehen: geschlossen erst bei grip = g"""
    a = (g - 0.35) * 1.2
    c_, s_ = np.cos(a), np.sin(a)
    x, u = q[0] - KN[0], q[1] - KN[1]
    return (KN[0] + x * c_ - u * s_, KN[1] + x * s_ + u * c_, q[2])


def haut(seed=1, tief=1.0):
    """Runzeln quer zur Achse des Arms, Poren, Altersknoten"""

    def f(p):
        x = (p - R.W) @ R.d
        q = np.stack([x * 1.0, (p - R.W) @ o_ * 0.55, p[:, 2] * 0.55], 1)
        return tief * (
            0.00042 * np.abs(nz(q, 120, 3, 0.55, seed))
            + 0.00030 * nz(p, 210, 2, s=seed + 3)
            + 0.0006 * nz(p, 45, 3, s=seed + 5)
            - 0.0003
        )

    return f


def nagel(S, p0, p1, oben, r, L, k=0.0006, tag=1, kr=0.35, form=2.0):
    """Langer Nagel: aus dem letzten Glied heraus, nach unten gebogen, vorn spitz"""
    d = p1 - p0
    d /= np.linalg.norm(d)
    n = oben - d * (oben @ d)
    n /= np.linalg.norm(n)
    t = np.linspace(0, 1, 7)
    w = np.array(
        [p1 - d * r * 1.3 + n * r * 0.42 + d * L * a + n * (L * 0.06 * np.sin(a * 3) - L * kr * a * a) for a in t]
    )
    S.kurve(w, np.array([0.72, 0.80, 0.78, 0.70, 0.56, 0.36, 0.05]) * r, k, tag=tag, flach=0.42, up=n, form=form)


def ader(S, W, D, r, weit=0.12, k=0.0022, heb=0.0002, **kw):
    """Strang auf die Haut legen; Punkte, deren Strahl vorbeigeht, fallen weg"""
    D = np.broadcast_to(np.asarray(D, F), W.shape)
    q = S.treffer(W, D, weit)
    t = np.linalg.norm(q - W, axis=1)
    g = t < weit - 0.002
    g &= np.abs(t - np.median(t[g]) if g.any() else 0) < 0.03
    if g.sum() > 3:
        q = q[g] - D[g] * heb
        S.kurve(q, np.r_[r * 0.45, np.full(len(q) - 2, r), r * 0.4], k, **kw)
