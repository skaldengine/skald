"""Flammenbrauen, Gesichtsrand und Mähne, fertige Maske"""

import numpy as np

from held_form import Form
from sdf import V
from .gesicht import augenhoehlen, falten, grundform, lider, lippen, maul, reisszaehne, stirn_nase
from .masse import M0, maehne, werkzeug


def brauen(K, haft):
    """Brauen: Flammenlocken, nach außen oben geschwungen"""
    for j, (x0, y0, L, w, r) in enumerate(
        [
            (0.9, 2.9, 2.5, 66, 0.60),
            (1.9, 3.2, 3.2, 54, 0.68),
            (3.0, 3.7, 3.7, 47, 0.70),
            (4.1, 4.2, 4.0, 42, 0.66),
            (5.1, 4.6, 4.1, 38, 0.60),
        ]
    ):
        t = np.linspace(0, 1, 6)
        a = np.radians(w + (28 * t**2 - 10 * t) * 1.7)
        x = x0 + np.cumsum(np.r_[0, np.cos(a[1:]) * L / 5])
        y = y0 + np.cumsum(np.r_[0, np.sin(a[1:]) * L / 5])
        K(
            haft(np.c_[x, y, 11.5 - 0.17 * x**2], 0.15 + 0.65 * np.sin(np.pi * t), glatt=6),
            r * np.array([0.55, 1.0, 1.0, 0.8, 0.5, 0.06]),
            0.10,
            form=1.45,
            flach=0.75,
            rillen=2,
            tief=0.0005,
            tag=3,
        )
    K(
        [(0.65, 2.05, 11.4), (2.0, 2.45, 12.3), (3.7, 3.45, 11.7), (5.4, 4.5, 10.0), (7.0, 5.7, 7.6), (8.1, 7.2, 5.6)],
        [0.30, 0.62, 0.72, 0.66, 0.48, 0.06],
        0.12,
        form=1.45,
        flach=0.75,
        rillen=2,
        tief=0.0005,
        tag=3,
    )


def rand_maehne(S, K, haft):
    """Herzförmiger Gesichtsrand, dahinter Mähne in drei Lagen"""
    pts = np.array(
        [
            (-90, 0, -10.2, 9.2),
            (-70, 2.6, -9.9, 8.2),
            (-48, 5.1, -8.3, 6.8),
            (-25, 6.9, -5.4, 5.6),
            (-5, 7.5, -2.2, 5.8),
            (15, 7.3, 1.2, 6.2),
            (32, 7.4, 4.4, 5.6),
            (48, 6.2, 6.9, 5.4),
            (64, 4.0, 7.9, 6.0),
            (78, 1.7, 7.2, 7.2),
            (90, 0, 6.4, 7.9),
        ]
    )
    rand = lambda a: np.array([np.interp(a, pts[:, 0], pts[:, k]) for k in (1, 2, 3)])
    K(haft([rand(a) for a in np.linspace(-90, 90, 25)], 0.16, glatt=2), [0.44] * 25, 0.22, form=1.4, tag=5, n=110)
    maehne(S, K, haft, rand, 4, 3, bis=30)


def maske():
    """Grimmiges Affengesicht aus Bronze. Marken: 0 Bronze, 1 Zahn, 2 Zahnfleisch, 3 Haarlocken, 4 Innenseite, 5
    Wulstrand"""
    S = Form()
    M = V(0, M0, 0)
    P, E, K, haft = werkzeug(S, M)
    grundform(E)
    augenhoehlen(E)
    stirn_nase(E, K)
    R = maul(S, P, E, K)
    reisszaehne(K, R)
    lippen(K)
    falten(K, haft)
    lider(S, E, K)
    haft.basis = S.stand()
    brauen(K, haft)
    haft.basis = None
    rand_maehne(S, K, haft)
    # Alte Hiebnarbe über Braue und Wange, nur rechts
    haft.basis = None
    K(
        haft([(-6.6, 4.6, 8), (-5.6, 2.2, 8.5), (-5.3, -0.4, 9), (-4.6, -2.6, 9.5)]),
        [0.1] * 4,
        sp=False,
        amp=0.0016,
        breit=0.0011,
    )
    # Schmiedespuren
    S.rauh(0.00040, 55, 3, 2)
    S.rauh(0.00004, 210, 2, 5)
    S.schale(0.0042, 0.001)
    S.ebene((0, 1.66, -0.006), (0, 0.10, 1), 0.002)
    return S
