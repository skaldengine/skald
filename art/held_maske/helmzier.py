"""Flammenkamm und Schläfenflügel, fertiger Helm"""

import numpy as np

from held_form import Form, spirale
from sdf import V
from .helmglocke import glocke, plakette, ranken, reife, stirnkante
from .masse import M0, werkzeug


def kamm(K):
    """Flammenkamm vom Scheitel nach hinten: breite, dünne Zungen, die einander überlappen"""
    for i, t in enumerate(np.linspace(0.98, 2.42, 8)):
        y, f = 1.2 + 13.4 * np.sin(t), -1.0 + 11.4 * np.cos(t)
        d = np.array([0, np.sin(t), np.cos(t)])
        b = np.array([0, np.cos(t), -np.sin(t)])
        h = 2.2 + 3.6 * np.sin(np.pi * (0.18 + 0.72 * i / 7))
        k = np.linspace(0, 1, 9)[:, None]
        q = (
            np.array([0, y, f])
            - d * 0.8
            + d * np.sin(k * 1.75) * h
            + b * (k**1.5 * 1.15 * h - 0.25 * np.sin(k * np.pi) * h)
        )
        q[:, 0] = 0.12 * (i % 2 - 0.5)
        K(
            q,
            np.array([1.5, 1.75, 1.75, 1.6, 1.3, 0.95, 0.60, 0.28, 0.04]) * (0.55 + 0.10 * h),
            0.10,
            form=1.5,
            flach=0.34,
            rillen=3,
            tief=0.0006,
            tag=1,
            up=(1, 0, 0),
            sp=False,
            n=40,
        )
    K(
        [(0, 1.2 + 13.6 * np.sin(t), -1.0 + 11.7 * np.cos(t)) for t in np.linspace(0.80, 2.75, 20)],
        [0.70] * 20,
        0.12,
        form=2.4,
        tag=1,
        sp=False,
    )
    q = np.r_[spirale((0, 0), 1.55, 0.2, 90, -1.4, 26)[::-1]]
    K(
        np.c_[np.zeros(26), 12.3 + q[:, 1], 8.0 + q[:, 0]],
        np.linspace(0.30, 0.62, 26),
        0.1,
        form=1.5,
        tag=1,
        sp=False,
        up=(1, 0, 0),
    )


def fluegel(S, P, K):
    """Schläfenflügel: aufgebogene Wolkenflügel über den Ohren"""
    for lage, (L, y0, r) in enumerate(((8.4, 1.4, 1.35), (7.0, -0.3, 1.2), (5.4, -1.8, 1.0))):
        k = np.linspace(0, 1, 9)
        q = np.c_[9.4 + 0.4 * lage * 0 + 0.5 + 2.6 * k**1.6, y0 + L * 0.72 * k**1.35, 1.4 - lage * 0.3 - L * 0.62 * k]
        K(
            q,
            r * np.array([0.55, 0.9, 1.05, 1.05, 0.95, 0.78, 0.55, 0.3, 0.05]),
            0.10,
            form=1.5,
            flach=0.55,
            rillen=2,
            tief=0.0005,
            tag=1,
            up=(1, -0.25, 0.15),
        )
    q = np.r_[spirale((0, 0), 1.75, 0.2, 200, 1.6, 26)]
    K(
        np.c_[10.0 + 0.12 * np.hypot(q[:, 0], q[:, 1]) * 0, 0.2 + q[:, 1], 2.0 + q[:, 0]],
        np.linspace(0.42, 0.24, 26),
        0.10,
        form=1.5,
        tag=1,
        up=(1, 0, 0),
    )
    S.ell(P(10.1, 0.2, 2.0), (0.005, 0.0045, 0.0045), 0.0006, tag=1)


def helm():
    """Helmglocke mit Spangen, Stirnreif, Flammenkamm, Schläfenflügeln und Rand für den Nackenschutz. Marken: 0 Eisen, 1
    Bronze, 4 innen"""
    S = Form()
    M = V(0, M0, 0)
    P, E, K, haft = werkzeug(S, M)
    z = (0, 1.5, -1.0)

    def zone(y0, y1, auf, tag, neig=0.0, k=0.06):
        """Reif: Streifen der aufgeblasenen Glocke zwischen zwei geneigten Ebenen"""
        S.auf()
        E(0, 1.2, -1.0, 9.7 + auf, 12.7 + auf, 11.4 + auf, tag=tag)
        S.ebene(P(0, y1, 0), (0, 1, -neig), 0.0012)
        S.ebene(P(0, y0, 0), (0, -1, neig), 0.0012)
        S.zu(k / 100)

    w = glocke(S, P, E, K, haft, z)
    reife(S, P, haft, z, zone, w)
    ranken(S, K, haft, z)
    stirnkante(S, P, K, haft, z)
    plakette(K)
    kamm(K)
    fluegel(S, P, K)
    # Federtülle am Hinterkopf
    S.zyl(P(0, 11.6, -7.6), (0, 0.72, 0.62), 0.0135, 0.017, 0.002, 0.003, tag=1, sp=False)
    S.ring(P(0, 12.9, -8.7), (0, 0.72, 0.62), 0.0140, 0.0030, 0.0008, tag=1, sp=False)
    S.ring(P(0, 10.6, -6.7), (0, 0.72, 0.62), 0.0150, 0.0034, 0.0008, tag=1, sp=False)
    S.rauh(0.00035, 38, 3, 9)
    S.rauh(0.00004, 210, 2, 5)
    # Hohl, vorn frei für die Maske
    E(0, 1.0, -1.0, 9.3, 12.3, 11.0, 0.1, mode=1, tag=4, sp=False)
    S.ebene(P(0, -5.35, 0), (0, -1, 0.06), 0.001)
    S.auf()
    S.ebene(P(0, 5.0, 8.6), (0, 0.80, 0.60), 0, 0)
    S.ebene(P(0, 0, 2.2), (0, -0.18, 1), 0, 2)
    S.zu(0.0015, mode=1)
    return S
