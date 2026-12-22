"""Umhang, rechter Ärmel und Halstuch"""

import numpy as np

from held_form import Form, nz
from held_ruestung import PROF, R
from sdf import V, st
from .koerper import huelle
from .simulation import sim


def umhang():
    """Schwerer Wollumhang: oben in Falten gelegt, hängt frei hinter Schultern und Rücken"""
    n, m = 190, 170
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(0, 1, m), indexing="ij")
    u = u.ravel()
    v = v.ravel()
    L = 1.20
    b = 0.37 + 0.50 * v
    S = np.stack([u * b, 0 * u, v * L + 0.10 * u * u * v], 1)  # Schnitt: unten doppelt so weit
    th = u * 1.36 - 0.10
    w = np.pi * (9 * u + 1.1 * np.sin(u * 2.3 + 0.7) + 0.45 * np.sin(u * 7.1 + 2))
    hub = 0.55 + 0.45 * np.sin(u * 5.3 + 1) * np.sin(u * 11.7)
    oben = np.sin(w) * 0.020 * hub
    r = np.stack(
        [np.sin(th) * 0.208, 1.452 - 0.012 * u * u - 0.010 * np.sin(w * 0.5) ** 2 - 0 * v, 0.036 + np.cos(th) * 0.150],
        1,
    )
    d = np.stack([np.sin(th), 0 * u, np.cos(th)], 1)
    P = r + d * (oben + 0.03 * st(0, 0.15, v) + v * (0.16 + 0.05 * np.abs(u) + 0.05 * np.sin(u * 3 + 1)))[:, None]
    P[:, 1] -= v * L * 0.95
    P += (
        d
        * (
            np.sin(w * 0.72 + 1.3 * np.sin(u * 9) + v * 1.5) * 0.036 * st(0.0, 0.4, v) * hub
            + 0.016 * nz(np.stack([u * 3, v * 3, 0 * u], 1), 1, 2, s=3)
        )[:, None]
    )
    fest = (v < 1e-6) * 1.0
    K = huelle(schoss=1)
    return sim(
        "umhang",
        P,
        S,
        fest,
        (n, m),
        (K, (-0.36, 0.05, -0.28), (0.36, 1.54, 0.30), 0.012),
        150,
        10,
        0.30,
        120,
        3.0,
        nach=14,
    )


def aermel():
    """Rechter Ärmel, zu lang und zu weit geschnitten, an beiden Enden gehalten: staucht sich am Ellbogen"""
    n, m = 110, 130
    w, v = np.meshgrid(np.arange(n) / n * 2 * np.pi, np.linspace(0, 1, m), indexing="ij")
    w = w.ravel()
    v = v.ravel()
    o = -R.inw
    A, E, H = R.A - R.d * 0.01, R.E, R.E + (R.W - R.E) * 0.42
    l1 = np.linalg.norm(E - A)
    l2 = np.linalg.norm(H - E)
    s = v * (l1 + l2)
    c_ = np.where(s[:, None] < l1, A + R.d * s[:, None], E + R.d * (s - l1)[:, None])
    r = np.interp(v, [0, 0.12, 0.45, 0.7, 0.9, 1], [0.066, 0.072, 0.070, 0.067, 0.056, 0.045])
    D = np.cos(w)[:, None] * o + np.sin(w)[:, None] * V(0, 0, -1)
    q = np.stack([np.cos(w) * 1.3, np.sin(w) * 1.3, v * 5], 1)
    f = np.sin(v * 2 * np.pi * 8 + 1.3 * np.sin(w + 0.6) + 1.6 * nz(q, 1, 2, s=1))
    hub = (
        0.0115
        * st(0, 0.06, v)
        * st(1, 0.95, v)
        * (0.45 + 0.75 * np.exp(-(((v - 0.70) / 0.17) ** 2)) + 0.35 * nz(q, 1.3, 2, s=5))
    )
    P = c_ + D * (r + f * hub + 0.002)[:, None]
    S = np.stack([np.cos(w) * r * 1.18, v * (l1 + l2) * 1.36, np.sin(w) * r * 1.18], 1)
    K = Form(False)
    K.kurve([R.A - R.d * 0.05, R.A + R.d * 0.12, R.E, R.W], [0.058, 0.050, 0.047, 0.036], glatt=False)
    return sim(
        "aermel",
        P,
        S,
        ((v < 0.001) | (v > 0.999)) * 1.0,
        (n, m),
        (K, (0.10, 0.95, -0.08), (0.56, 1.55, 0.10), 0.008),
        110,
        10,
        0.20,
        70,
        1.1,
        zu=True,
    )


def halstuch(innen=True):
    """Halstuch in zwei Lagen: weiter Schlauch, etwas zu groß geschnitten, der auf Kragen und Brust in Falten sackt"""
    for k, (nm, r0, r1, y0, y1, L) in enumerate(
        (("halstuch", 0.084, 0.150, 1.545, 1.425, 0.185), ("halstuch2", 0.080, 0.122, 1.578, 1.485, 0.135))
    ):
        n, m = 150, 56
        u, v = np.meshgrid(np.arange(n) / n, np.linspace(0, 1, m), indexing="ij")
        u = u.ravel()
        v = v.ravel()
        th = u * 2 * np.pi
        s, c_ = np.sin(th), -np.cos(th)
        q = np.stack([s * 1.5, c_ * 1.5, v * 2.5 + k * 7], 1)
        r = (
            r0
            + (r1 - r0) * v**0.8
            + 0.012 * np.sin(v * np.pi)
            + 0.007
            * st(0, 0.2, v)
            * np.sin(2 * np.pi * 2.2 * v + 1.6 * np.sin(th + 1 + k * 2) + 2.2 * nz(q, 1, 2, s=7 + k))
        )
        y = (
            y0
            + (y1 - y0) * v**1.5
            + 0.010 * np.sin(v * np.pi)
            - 0.016 * v * (c_ < 0) * c_ * c_
            + 0.008 * np.sin(th * 2 + k) * v
        )
        P = np.stack([s * r * 1.04, y, c_ * r * 1.02 + 0.016], 1)
        w = (r0 + (r1 - r0) * v**0.8 + 0.006) * 1.06
        S = np.stack([s * w, -v * L, c_ * w], 1)
        K = Form()
        K.rumpf([q for q in PROF if q[0] < 1.52], 0.022 + 0.012 * k)
        K.kurve([(0, 1.42, 0.02), (0, 1.62, 0.012)], [0.075, 0.066], 0.03, sp=False)
        K.quader((0, 1.36, 0.02), (0.22, 0.075, 0.06), 0.05, 0.05, sp=False)
        r = sim(
            nm,
            P,
            S,
            (v < 0.013) * 1.0,
            (n, m),
            (K, (-0.30, 1.15, -0.24), (0.30, 1.66, 0.26), 0.007),
            60,
            10,
            0.15,
            70,
            9,
            zu=True,
            reibung=14,
            nach=16,
        )
    return r
