"""Arm- und Beinschiene"""

import numpy as np

from held_form import Form, spirale
from sdf import F, V
from .zierrat import R


def arm_xyz(h, w, r):
    """Punkt am rechten Unterarm: h = Lage 0 Ellbogen … 1 Handgelenk, w = Winkel in Grad (0 außen, 90 vorn), r
    Abstand"""
    a, b = R.E, R.W
    o = -R.inw
    w = np.radians(w)
    return a + (b - a) * h + o * np.cos(w) * r + V(0, 0, -1) * np.sin(w) * r


def armschiene():
    """Rechte Armschiene: getriebenes Blech außen, Leder innen mit Schnürung. Marken: 0 Eisen, 1 Bronze, 5 Leder, 6
    Schnur"""
    S = Form(False)
    a, b = R.E, R.W
    o = -R.inw
    L = float(np.linalg.norm(b - a))
    q = lambda h: a + (b - a) * h
    prof = [(0.10, 0.0600), (0.22, 0.0590), (0.45, 0.0555), (0.75, 0.0475), (0.97, 0.0440)]
    leib = lambda T, off, tag=0: T.kurve(
        [q(h) for h, _ in prof], [r + off for _, r in prof], tag=tag, n=24, flach=0.94, up=o
    )
    leib(S, -0.0035, 5)
    S.schale(0.004)
    S.ebene(q(0.10), -R.d, 0.002)
    S.ebene(q(0.985), R.d, 0.002)
    S.auf()
    leib(S, 0.0025)
    S.kurve(
        [q(0.10) + o * 0.050, q(0.5) + o * 0.052, q(0.97) + o * 0.040], [0.010, 0.012, 0.008], 0.018, form=1.5, up=o
    )
    S.kurve(
        [q(0.13) + o * 0.055, q(-0.02) + o * 0.072, q(-0.12) + o * 0.080],
        [0.030, 0.026, 0.010],
        0.02,
        form=1.6,
        flach=0.35,
        up=o,
    )
    B = S.stand()
    f = lambda P, heb=0.0: (
        lambda P0, D: B.treffer(P0 + D * 0.13, -D, 0.2) + D * np.broadcast_to(np.asarray(heb, F), len(P0))[:, None]
    )(np.array([arm_xyz(h, w, 0) for h, w in P], F), np.array([arm_xyz(h, w, 1.0) - arm_xyz(h, w, 0) for h, w in P], F))
    # Bänder, Randleisten, Ranken
    for h in (0.27, 0.60, 0.88):
        w = np.linspace(-112, 112, 30)
        S.kurve(f([(h + 0.03 * np.cos(np.radians(x)), x) for x in w], 0.0002), 0.0030, 0.0008, tag=1, form=1.6)
        S.kurve(f([(h + 0.035 + 0.03 * np.cos(np.radians(x)), x) for x in w], 0.0002), 0.0014, 0.0005, tag=1)
    for h0, g in ((0.44, 1.0), (0.745, 0.82)):
        for sg in (-1, 1):
            s = spirale((0, 0), 1.35 * g, 0.22, 90, -1.35 * sg, 24)
            s = np.r_[s[::-1], [[-0.9 * g * sg, 1.6 * g], [-2.2 * g * sg, 1.1 * g], [-3.2 * g * sg, 1.6 * g]]] * [1, 1]
            S.kurve(
                f([(h0 - 0.004 - y / 100 / L * 1.0, sg * (24 * g + 0) - x * 11.0) for x, y in s], 0.0004),
                np.r_[np.full(20, 0.0030), np.linspace(0.0030, 0.0004, 7)],
                0.0006,
                tag=1,
                form=1.45,
            )
    S.kurve(
        f([(h, 0) for h in np.linspace(0.0, 0.97, 16)], 0.0008),
        np.r_[np.linspace(0.001, 0.0036, 4), np.full(12, 0.0036)],
        0.0008,
        tag=1,
        form=1.4,
    )
    for h in (0.335, 0.665):
        for x in (-84, -52, 52, 84):
            S.ell(f([(h + 0.03 * np.cos(np.radians(x)), x)], 0.0006)[0], (0.0036,) * 3, 0.0004, tag=1)
    S.schale(0.0055, 0.001)
    # Zuschnitt des Blechs: Innenseite offen, am Ellbogen spitz
    S.auf()
    S.ebene(q(0.5) - o * 0.024, -o, 0, 0)
    S.zu(0.003, 2)
    S.ebene(q(0.965), R.d, 0.002)
    S.ebene(q(-0.14), -R.d, 0.002)
    S.zu(0, 0)
    # Randwulst handseitig, Lederschnüre innen
    w = np.linspace(-115, 115, 34)
    S.kurve([arm_xyz(0.965, x, 0.0475) for x in w], 0.0034, 0.0008, tag=1)
    for i in range(7):
        h = 0.16 + i * 0.115
        r = np.interp(h, *zip(*prof)) - 0.001
        for s in (-1, 1):
            S.kurve(
                [
                    arm_xyz(h, 180 - s * 32, r + 0.004),
                    arm_xyz(h + 0.05, 180, r + 0.0045),
                    arm_xyz(h + 0.10, 180 + s * 32, r + 0.004),
                ],
                [0.0021] * 3,
                0.0002,
                tag=6,
                rillen=0,
            )
            S.ring(
                arm_xyz(h, 180 - s * 32, r + 0.001),
                arm_xyz(h, 180 - s * 32, 1) - arm_xyz(h, 180 - s * 32, 0),
                0.0036,
                0.0013,
                0.0003,
                tag=1,
            )
    S.rauh(0.0004, 45, 3, 3)
    return S


def beinschiene():
    """Rechte Beinschiene mit Mittelgrat, Ranken, Riemen über gewickeltem Leder"""
    S = Form(False)
    a, b = R.N, R.F
    q = lambda h: a + (b - a) * h
    ax = (b - a) / np.linalg.norm(b - a)
    fr = V(0.10, 0, -0.995)
    fr = fr - ax * (fr @ ax)
    fr /= np.linalg.norm(fr)
    sd = np.cross(ax, fr)
    L = float(np.linalg.norm(b - a))
    X = lambda h, w, r: q(h) + (fr * np.cos(np.radians(w)) + sd * np.sin(np.radians(w))) * r
    prof = [(0.02, 0.067), (0.18, 0.070), (0.38, 0.071), (0.62, 0.061), (0.85, 0.052), (0.99, 0.053)]
    mid = lambda h: q(h) + V(0, 0, 0.012) * np.sin(np.clip(h * 1.6, 0, 1) * np.pi)
    leib = lambda T, off, tag=0: T.kurve([mid(h) for h, _ in prof], [r + off for _, r in prof], tag=tag, n=26)
    # Wickel aus Lederstreifen
    leib(S, -0.006, 5)
    for i in range(11):
        h0 = 0.03 + i * 0.088
        S.kurve(
            [
                mid(h0 + 0.05 * t / 360)
                + (fr * np.cos(np.radians(t)) + sd * np.sin(np.radians(t)))
                * (np.interp(h0 + 0.05 * t / 360, *zip(*prof)) - 0.0068)
                for t in range(0, 361, 24)
            ],
            0.0185,
            0.001,
            tag=5,
            flach=0.16,
            form=3.0,
        )
    S.schale(0.006)
    S.ebene(q(0.02), -ax, 0.002)
    S.ebene(q(0.985), ax, 0.002)
    S.auf()
    leib(S, 0.002)
    S.kurve(
        [q(0.02) + fr * 0.058, q(0.4) + fr * 0.066, q(0.8) + fr * 0.050, q(0.95) + fr * 0.050],
        [0.012, 0.014, 0.010, 0.008],
        0.02,
        form=1.4,
        up=fr,
    )
    S.kurve([q(0.10) + fr * 0.06, q(-0.05) + fr * 0.072], [0.040, 0.034], 0.02, flach=0.4, up=fr)
    B = S.stand()
    f = lambda P, heb=0.0: (
        lambda P0, D: B.treffer(P0 + D * 0.14, -D, 0.22) + D * np.broadcast_to(np.asarray(heb, F), len(P0))[:, None]
    )(np.array([mid(h) for h, w in P], F), np.array([X(h, w, 1.0) - X(h, w, 0) for h, w in P], F))
    for h, u in ((0.13, 0.05), (0.50, 0.04), (0.90, 0.03)):
        w = np.linspace(-108, 108, 30)
        S.kurve(f([(h + u * np.cos(np.radians(x)), x) for x in w], 0.0002), 0.0034, 0.0008, tag=1, form=1.6)
        S.kurve(f([(h + 0.026 + u * np.cos(np.radians(x)), x) for x in w], 0.0002), 0.0015, 0.0005, tag=1)
    S.kurve(f([(h, 0) for h in np.linspace(0.02, 0.97, 18)], 0.001), 0.0044, 0.001, tag=1, form=1.4)
    for h0, g in ((0.33, 1.25), (0.70, 1.1)):
        for sg in (-1, 1):
            for k_, (dx, dy, gg) in enumerate(((0, 0, 1.0), (1.9, 2.3, 0.72))):
                gr = g * gg
                s = spirale((0, 0), 1.5 * gr, 0.22, 90, -1.4 * sg, 24)
                s = np.r_[s[::-1], [[-1.1 * gr * sg, 1.7 * gr], [-2.4 * gr * sg, 1.2 * gr], [-3.4 * gr * sg, 1.9 * gr]]]
                S.kurve(
                    f([(h0 + dy / 100 / L - y / 100 / L, sg * (27 * g + dx * 9) - x * 9.0) for x, y in s], 0.0004),
                    np.r_[np.full(20, 0.0034 * gg), np.linspace(0.0034 * gg, 0.0004, 7)],
                    0.0006,
                    tag=1,
                    form=1.45,
                )
    S.schale(0.0055, 0.001)
    S.auf()
    S.ebene(mid(0.5) - fr * 0.016, -fr, 0, 0)
    S.zu(0.003, 2)
    S.ebene(q(-0.06), -ax, 0.002)
    S.ebene(q(0.955), ax, 0.002)
    S.zu(0, 0)
    w = np.linspace(-103, 103, 34)
    S.kurve([mid(0.955) + (X(0.955, x, 1.0) - q(0.955)) * 0.0575 for x in w], 0.0036, 0.0008, tag=1)
    # Riemen mit Schnallen hinten herum
    for h in (0.22, 0.60, 0.84):
        r = np.interp(h, *zip(*prof))
        S.kurve(
            [mid(h) + (X(h, x, 1.0) - q(h)) * (r + 0.0045) for x in np.linspace(82, 278, 22)],
            0.0095,
            0.0004,
            tag=5,
            flach=0.26,
            form=4.0,
        )
        c = mid(h) + (X(h, 128, 1.0) - q(h)) * (r + 0.0072)
        n = X(h, 128, 1.0) - q(h)
        S.ring(c, n, 0.0095, 0.0019, 0.0002, tag=1)
        S.kurve([c - ax * 0.009, c + ax * 0.009], 0.0014, tag=1, glatt=False)
    S.rauh(0.0004, 45, 3, 5)
    return S
