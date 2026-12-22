"""Gerippe des Drachen: Schädel, Zähne, Wirbel und Rippen"""

import numpy as np

from hoehle_zier import rohr
from sdf import V, ball, cone, ell, limb, noise, poly, rot, smax, smin, st
from skraw import Part
from .werkstatt import fest

rauer_knochen = lambda p, k=1.0: (
    k
    * (
        0.05 * noise(p, 0.9, 4, 0.5, 2)
        + 0.018 * noise(p, 4, 3, 0.5, 4)
        + 0.05 * st(0.04, 0, np.abs(noise(p, (1.1, 0.5, 1.1), 3, 0.5, 9))) * st(0, 0.3, noise(p, 0.5, 2, 0.5, 6))
    )
)
schmutz = lambda P, N: 0.75 * st(-0.1, 0.5, noise(P, 0.6, 4, 0.5, 12)) + 0.3 * st(-0.2, -0.9, N[:, 1])


def sym(p):
    q = p.copy()
    q[:, 0] = np.abs(q[:, 0])
    return q


# Schädel: blickt nach −z, 9 m lang, Ursprung am Halsansatz
def oberschaedel(p):
    q = sym(p)
    d = ell(q, (0, 0.45, -1.2), (1.55, 1.25, 1.9))
    d = smin(
        d,
        limb(
            q,
            (0, 0.55, -2.0),
            (0, -0.15, -8.2),
            [(0, 1.25), (0.35, 0.86), (0.7, 0.66), (0.9, 0.72), (1, 0.48)],
            ((0, 1, 0), 0.80),
        ),
        0.6,
    )
    d = smin(
        d, limb(q, (0.55, 0.95, -1.0), (0.42, 0.55, -7.6), [(0, 0.42), (0.4, 0.28), (0.85, 0.30), (1, 0.14)]), 0.35
    )  # Nasenrücken
    d = smin(
        d,
        poly(
            q,
            [(1.25, 0.75, -0.6), (1.65, 1.25, -1.9), (1.45, 1.15, -3.2), (0.9, 0.62, -4.4)],
            [0.40, 0.46, 0.34, 0.16],
        ),
        0.25,
    )  # Brauenwulst
    d = smin(
        d,
        poly(
            q,
            [(1.0, -0.35, -4.6), (1.62, -0.45, -3.1), (1.95, -0.35, -1.5), (1.7, 0.1, -0.2)],
            [0.26, 0.26, 0.32, 0.30],
        ),
        0.18,
    )  # Jochbogen
    d = smin(
        d, limb(q, (0.62, -0.55, -3.2), (0.40, -0.58, -7.9), [(0, 0.30), (0.5, 0.27), (1, 0.24)]), 0.2
    )  # Zahnleiste
    for a, b, L in (
        ((1.5, 0.9, -0.1), (2.7, 1.2, 1.6), 0.30),
        ((1.75, 0.2, 0.1), (3.1, -0.1, 1.5), 0.26),
        ((1.5, -0.45, 0.1), (2.5, -1.1, 1.3), 0.22),
        ((0.0, 1.6, -0.4), (0, 2.5, 1.0), 0.24),
    ):
        d = smin(d, cone(q, a, b, L * 1.3, 0.03), 0.22)
    # Geweih: Hauptstange schwingt nach hinten oben, zwei Sprossen
    d = smin(
        d,
        poly(
            q,
            [(0.85, 1.35, -0.7), (1.35, 2.3, 0.3), (2.0, 3.1, 1.7), (2.5, 4.3, 2.9), (2.6, 5.8, 3.5)],
            [0.42, 0.34, 0.27, 0.19, 0.04],
        ),
        0.25,
    )
    d = smin(d, poly(q, [(1.7, 2.75, 1.0), (1.4, 3.7, 0.7), (1.5, 4.6, 0.9)], [0.23, 0.15, 0.03]), 0.15)
    d = smin(d, poly(q, [(2.3, 3.7, 2.35), (3.1, 4.3, 2.5), (3.7, 5.1, 2.9)], [0.19, 0.12, 0.03]), 0.12)
    # Augen, Schläfenfenster, Nase, Gaumen
    d = smax(d, -ell(q, (1.42, 0.42, -2.55), (0.62, 0.50, 0.78)), 0.16)
    d = smax(d, -ell(q, (1.55, 0.45, -0.75), (0.55, 0.55, 0.62)), 0.16)
    d = smax(d, -ell(q, (0.80, 0.15, -4.9), (0.40, 0.30, 0.95)), 0.14)
    d = smax(d, -ell(q, (0.46, 0.22, -7.55), (0.24, 0.24, 0.55)), 0.1)
    d = smax(d, -limb(q, (0, -0.95, -1.8), (0, -0.85, -7.6), [(0, 0.85), (0.6, 0.46), (1, 0.28)]), 0.15)
    d = smax(d, -ball(q, (0, -0.1, 0.9), 0.55), 0.12)
    return d + rauer_knochen(p)


def unterkiefer(p):
    q = sym(p)
    d = limb(
        q,
        (1.62, 0.05, -0.6),
        (0.36, -0.12, -7.7),
        [(0, 0.36), (0.25, 0.42), (0.6, 0.33), (0.9, 0.30), (1, 0.22)],
        ((1, 0, 0), 0.62),
    )
    d = smin(d, poly(q, [(1.62, 0.1, -0.5), (1.6, 0.75, -1.6), (1.35, 0.1, -2.7)], [0.26, 0.16, 0.2]), 0.2)
    d = smin(d, limb(q, (0.36, -0.15, -7.3), (0, -0.2, -7.75), [(0, 0.28), (1, 0.26)]), 0.2)
    d = smin(d, poly(q, [(0.25, -0.4, -7.6), (0.12, -1.0, -7.8)], [0.2, 0.04]), 0.15)
    return d + rauer_knochen(p)


def zaehne(hoch):
    raus = []
    q = np.random.default_rng(5)
    for i in range(15):
        t = i / 14
        z = -3.1 - 4.9 * t
        x = 0.66 - 0.24 * t
        L = (0.42 + 0.5 * np.exp(-(((t - 0.82) / 0.09) ** 2)) + 0.28 * np.exp(-(((t - 0.45) / 0.15) ** 2))) * q.uniform(
            0.75, 1.12
        )
        if q.random() < 0.12:
            continue
        for sx in (-1, 1):
            raus.append(
                (
                    (sx * x, -0.62 if hoch else 0.12, z),
                    (sx * (x + 0.10), (-0.62 - L) if hoch else 0.12 + L * 0.85, z + 0.12),
                    0.13 + 0.05 * L,
                )
            )
    for sx in (-1, 1):
        raus.append(
            (
                (sx * 0.18, -0.55 if hoch else 0.05, -8.15 if hoch else -7.7),
                (sx * 0.2, -1.05 if hoch else 0.5, -8.25 if hoch else -7.8),
                0.12,
            )
        )
    t = np.linspace(-0.25, 1, 7)[:, None]
    B = []
    for a, b, r in raus:
        a, b = np.array(a), np.array(b)
        B.append(
            rohr(
                a + (b - a) * t + np.array([0, 0, 0.25]) * t**2 * np.linalg.norm(b - a) * 0.6,
                r * np.array([1, 1, 0.98, 0.88, 0.70, 0.42, 0.02]),
                9,
                "hoehle_zahn",
                (0.95, 0, 0.5, 0),
            )
        )
    o = np.cumsum([0] + [len(b.pos) for b in B])
    return Part(
        "hoehle_zahn",
        np.vstack([b.pos for b in B]),
        np.vstack([b.nrm for b in B]),
        np.vstack([b.tris + a for b, a in zip(B, o)]),
        None,
        np.vstack([b.col for b in B]),
    )


def schaedel():
    """Schädel: blickt nach −z, 9 m lang, Ursprung am Halsansatz"""
    R = rot("x", -27)
    kiefer = lambda p: unterkiefer((p - V(0, -0.65, -0.6)) @ R + V(0, 0, -0.6))

    zo, zu = zaehne(True), zaehne(False)
    zu.pos = ((zu.pos - V(0, 0, -0.6)) @ R.T + V(0, -0.65, -0.6)).astype("f4")
    zu.nrm = zu.nrm @ R.T
    fest(
        "hoehle_schaedel",
        lambda p: np.minimum(oberschaedel(p), kiefer(p)),
        (-4.2, -5.6, -8.8),
        (4.2, 6.2, 4.2),
        0.034,
        "hoehle_knochen",
        schmutz,
        R=(0.05, 0.15, 0.5, 1.2),
        teile=[zo, zu],
    )


def rippen():
    """Rippen: x nach außen, Bogen nach unten"""
    for i, (L, b) in enumerate(((5.6, 0.9), (4.2, 0.8))):
        w = np.linspace(0.15, 2.75, 12)
        pts = np.stack([np.sin(w) * L * 0.42, -(1 - np.cos(w)) * L * 0.42 * b, 0.25 * np.sin(w * 1.3) * L * 0.2], 1)
        r = np.interp(np.linspace(0, 1, 12), [0, 0.08, 0.3, 0.8, 1], [0.24, 0.19, 0.17, 0.13, 0.05]) * L / 5
        fest(
            f"hoehle_rippe{i}",
            lambda p: poly(p * V(1, 1, 0.72), pts * V(1, 1, 0.72), list(r)) + rauer_knochen(p, 0.5),
            (-0.5, pts[:, 1].min() - 0.4, -0.6),
            (pts[:, 0].max() + 0.4, 0.5, 1.2),
            0.03,
            "hoehle_knochen",
            schmutz,
            R=(0.05, 0.15),
        )


def gerippe():
    schaedel()
    rippen()
