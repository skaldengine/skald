"""Glocke des Helms mit Spangen, Reifen und Ranken"""

import numpy as np

from held_form import spirale


def glocke(S, P, E, K, haft, z):
    """Glocke, jedes Segment leicht getrieben, dazwischen Spangen mit Nieten"""
    E(0, 1.2, -1.0, 9.7, 12.7, 11.4)
    E(0, 9.0, -1.0, 4.6, 6.4, 5.4, 4.0)
    w = lambda a, y: (np.sin(np.radians(a)) * 22, y, np.cos(np.radians(a)) * 22)
    # Treibarbeit: jedes Segment leicht gewölbt, dazwischen Spangen mit Nieten
    for a in (22, 68, 112, 158):
        S.ell(
            P(*(np.array([np.sin(np.radians(a)) * 5.2, 4.2, np.cos(np.radians(a)) * 6.1 - 1.0]))),
            (0.050, 0.078, 0.055),
            0.012,
        )
    mer = lambda a, y0, y1, n=14: [
        (np.sin(np.radians(a)) * 22 * np.cos(t), 1.5 + 22 * np.sin(t), np.cos(np.radians(a)) * 22 * np.cos(t) - 1)
        for t in np.linspace(np.arctan2(y0 - 1.5, 9), y1, n)
    ]
    for a in (0, 45, 90, 135, 180):
        K(haft(mer(a, -3 if a > 60 else 3, 1.45), 0.03, z), [0.62] * 14, 0.10, form=2.6, flach=0.42, tag=1)
    for a in (45, 90, 135, 180):
        for q in haft(mer(a, -2.2, 1.25, 7), 0.24, z)[1:]:
            S.ell(P(*q), (0.0030,) * 3, 0.0004, tag=1)
    return w


def reife(S, P, haft, z, zone, w):
    """Stirnreif und unterer Rand mit Nieten"""
    # Stirnreif und unterer Rand
    zone(4.3, 6.6, 0.22, 1, 0.25)
    zone(-4.9, -3.0, 0.20, 1, 0.06)
    zone(-5.25, -4.7, 0.42, 1, 0.06)
    for a in np.arange(8, 180, 13):
        q = haft([w(a, -3.95 - 0.0 * a)], 0.20, z)[0]
        S.ell(P(*q), (0.0028,) * 3, 0.0003, tag=1)


def ranken(S, K, haft, z):
    """Ranken auf den Seitenflächen: Wolkenschnecken aus flachen Bändern"""

    def ranke(a0, y0, sp, L=3.4, r=0.46, dreh=1):
        q = np.r_[
            spirale((0, 0), L * 0.42, 0.30, -150 * dreh, 1.3 * dreh, 26)[::-1],
            [[-L * 0.52, -L * 0.42], [-L * 1.05, -L * 0.38], [-L * 1.5, 0.05]],
        ]
        q[:, 0] *= sp
        A = np.radians(a0) + q[:, 0] / 10.5
        K(
            haft(np.c_[np.sin(A) * 22, y0 + q[:, 1] * 1.0, np.cos(A) * 22 - 1], 0.02, z),
            np.r_[np.full(20, r), np.linspace(r, 0.05, 9)],
            0.08,
            form=1.5,
            tag=1,
        )

    haft.basis = S.stand()
    for a, y, s in ((66, 3.2, 1), (113, 3.0, -1), (68, 7.6, 1), (112, 7.6, -1), (158, 2.6, 1), (157, 7.4, -1)):
        ranke(a, y, s, 4.4 if y < 5 else 3.2)
    haft.basis = None


def stirnkante(S, P, K, haft, z):
    """Stirnkante: breiter Wulstrand entlang des Ausschnitts, vorn eine Wolkenplakette"""

    def kante(a, auf=0.0):
        t = np.linspace(-0.6, 1.5, 400)
        y = 1.2 + 12.7 * np.sin(t)
        x = np.sin(np.radians(a)) * 9.7 * np.cos(t)
        f = -1 + np.cos(np.radians(a)) * 11.4 * np.cos(t)
        g = (
            np.maximum((y - 5.0) * 0.8 + (f - 8.6) * 0.6, (f - 2.2) - 0.18 * y)
            if False
            else np.where(((y - 5.0) * 0.8 + (f - 8.6) * 0.6 < 0) & ((f - 2.2) - 0.18 * y > 0), -1, 1)
        )
        i = np.where(g < 0)[0]
        i = min(i[-1] + 1, 399) if len(i) else None
        return None if i is None else (x[i], y[i], f[i])

    R_ = [k_ for k_ in (kante(a) for a in np.linspace(0, 76, 24)) if k_ is not None]
    X = haft(np.array(R_) * 1.6 - np.array(z) * 0.6, 0.05, z, glatt=3)
    K(X + [0, 0.55, 0], [0.95] * len(X), 0.08, form=2.6, flach=0.36, tag=1)
    K(X - [0, 0.10, -0.05], [0.36] * len(X), 0.08, tag=1)
    K(X + [0, 1.35, -0.10], [0.26] * len(X), 0.08, tag=1)
    L_ = np.r_[0, np.cumsum(np.linalg.norm(np.diff(X, axis=0), axis=1))]
    for s_ in np.arange(1.4, L_[-1], 1.25):
        S.ell(
            P(*(np.array([np.interp(s_, L_, X[:, k]) for k in range(3)]) + [0, 0.62, 0.32])),
            (0.0036, 0.0036, 0.0030),
            0.0004,
            tag=1,
        )


def plakette(K):
    """Wolkenplakette über der Stirn"""
    for sx, r0, a0, w in ((1.55, 1.25, 180, 1.35), (0.0, 0, 0, 0)):
        if r0:
            q = spirale((0, 0), r0, 0.2, a0, w * -1, 24)
            K(
                np.c_[sx + q[:, 0], 6.9 + q[:, 1], np.full(24, 10.6) - 0.12 * (sx + q[:, 0]) ** 2 - 0.33 * q[:, 1]],
                np.linspace(0.42, 0.22, 24),
                0.1,
                form=1.5,
                tag=1,
                up=(0, 0.3, -1),
            )
    K(
        [(0, 5.6, 11.4), (0, 7.2, 11.2), (0, 9.2, 10.2), (0, 11.0, 8.9)],
        [0.8, 0.95, 0.7, 0.2],
        0.15,
        form=1.4,
        tag=1,
        sp=False,
        up=(0, 0.3, -1),
    )
