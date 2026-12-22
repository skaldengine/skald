"""Legt die Waren auf den Tisch und setzt den Stand zusammen"""

import numpy as np

from dorf import glaslaterne, tl, varia
from .aufbau import gestell, holzwerk, naegel, plane, seile
from .waren import TISCH, apfel, ballen, brot, eisen, kaese, kohl, korb, krug, wurst
from .werkzeug import viele


def fuelle(A, r, c, R_, n, y0):
    """Äpfel in Spiralen in einen Korb häufen"""
    for i in range(n):
        a = 2.4 * i
        q = R_ * np.sqrt((i + 0.4) / n) * 0.86
        rr = r.uniform(0.034, 0.043)
        A.append(
            (
                (c[0] + q * np.cos(a), y0 + 0.075 * (1 - (q / R_) ** 2) + r.uniform(0, 0.03), c[2] + q * np.sin(a)),
                rr,
                apfel(rr),
            )
        )


def esswaren(r, L):
    """Äpfel, Brote, Käse und Kohl auf den Tisch; Würste hängen darüber"""
    for x, z_, R_ in ((-1.15, 0.42, 0.21), (-0.62, 0.38, 0.185), (-0.95, 0.82, 0.17)):
        L["korb"].append(((x, TISCH, z_), 0.25, korb(R_, 0.15)))
        fuelle(L["apfel"], r, (x, 0, z_), R_, 30, TISCH + 0.13)
        fuelle(L["apfel"], r, (x, 0, z_), R_ * 0.6, 9, TISCH + 0.185)
    for i in range(8):
        L["brot"].append(
            (
                (
                    -0.18 + 0.17 * (i % 4) + r.uniform(-0.02, 0.02),
                    TISCH + 0.045 + 0.085 * (i // 4),
                    0.45 + 0.10 * (i // 4) + r.uniform(-0.04, 0.04),
                ),
                0.2,
                brot(r.uniform(0.12, 0.155), 80 + r.uniform(-14, 14), i),
            )
        )
    for i in range(4):
        L["brot"].append(
            (
                (-0.05 + 0.24 * i, TISCH + 0.04, 0.84 + r.uniform(-0.03, 0.03)),
                0.2,
                brot(r.uniform(0.085, 0.11), r.uniform(0, 180), i + 20),
            )
        )
    for i, (x, z_, h, q) in enumerate(((0.86, 0.42, 0.055, 0.165), (0.88, 0.43, 0.05, 0.15), (1.22, 0.55, 0.06, 0.14))):
        L["kaese"].append(((x, TISCH + 0.055 + (0.105 if i == 1 else 0), z_), 0.2, kaese(q, h, 1.2 + i * 2)))
    for i in range(6):
        L["kohl"].append(
            (
                (1.02 + 0.17 * (i % 3), TISCH + 0.075 + 0.10 * (i // 3), 0.86 - 0.05 * (i // 3)),
                0.13,
                kohl(r.uniform(0.080, 0.098), i),
            )
        )
    return [tl(wurst, (-1.4, 1.6, 0.75), (0.8, 2.3, 1.1), 0.0040, "wurst")]


def hausrat(r, L):
    """Krüge und Körbe, dazu Stoffballen und Eisen"""
    for i in range(9):
        h = r.uniform(0.17, 0.33)
        L["ton"].append(
            (
                (
                    -1.32 + 0.21 * (i % 5) + r.uniform(-0.02, 0.02),
                    TISCH,
                    0.30 + 0.34 * (i // 5) + r.uniform(-0.03, 0.03),
                ),
                h * 1.05,
                krug(h, r.uniform(0, 6)),
            )
        )
    for x, z_, R_ in ((0.02, 0.82, 0.19), (1.25, 0.80, 0.17)):
        L["korb"].append(((x, TISCH, z_), 0.25, korb(R_, 0.13)))
        fuelle(L["apfel"], r, (x, 0, z_), R_, 24, TISCH + 0.11)

    return [
        tl(ballen, (0, 0.85, 0.0), (1.4, 1.35, 0.75), 0.0055, "stoffballen", varia(0.5, 0.5, 2.6)),
        tl(eisen, (-1.4, 1.6, 0.75), (0.5, 2.3, 1.1), 0.0045, "altes_eisen"),
    ]


WAREN = (("korb", 0.0042), ("apfel", 0.0044), ("brot", 0.0050), ("kaese", 0.0060), ("ton", 0.0045), ("kohl", 0.0048))


def stand(s):
    """Marktstand: gerade Nummern verkaufen Essen, ungerade Hausrat"""
    r = np.random.RandomState(s)
    PF, QU, B, V_ = gestell(r)
    O = [
        tl(holzwerk(s, PF + QU, B, V_), (-2.2, -0.3, -1.25), (2.2, 2.95, 1.35), 0.0068, "altes_holz", varia()),
        tl(naegel(B, V_), (-1.7, 0.6, 0.05), (1.7, 0.95, 1.1), 0.0035, "altes_eisen"),
        tl(seile(PF), (-2.7, -0.02, -1.1), (2.7, 2.75, 2.3), 0.0052, "grip"),
    ]
    O += plane(s)
    L = {m: [] for m, _ in WAREN}
    O += esswaren(r, L) if s % 2 == 0 else hausrat(r, L)
    for m, h in WAREN:
        if L[m]:
            f = lambda p, L=L[m]: viele(p, L, 0.10)
            O.append(tl(f, (-1.75, 0.85, 0), (1.75, 1.6, 1.15), h, m, varia(0.5, 0.5, 5)))
    return O + glaslaterne((1.42, 0.905, 0.30), 0.85)
