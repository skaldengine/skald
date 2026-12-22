"""Gürtelscheibe und Unterarmschiene"""

import numpy as np

from held_form import Form, nz, spirale
from sdf import V
from ..form import PROF, R, o_
from ..kopf import Umbau


def gurt_f(th, y, off):
    y = np.broadcast_to(y, np.shape(th))
    p = np.array(PROF)
    a, b, z = [np.interp(y, p[:, 0], p[:, k]) + (off if k < 3 else 0) for k in (1, 2, 3)]
    s, c_ = np.sin(th), np.cos(th)
    k = (np.abs(s) ** 2.3 + np.abs(c_) ** 2.3) ** (-1 / 2.3)
    return np.stack([s * k * a, y, -c_ * k * b + z], -1)


def schnalle():
    """Gürtelscheibe: durchbrochener Jadering in Bronze, zwei Fische des Quellwassers. Marken 2 Bronze,
    1 Gold, 5 Jade"""
    S = Form(False)
    S.zyl((0, 0, 0), (0, 0, 1), 0.046, 0.0045, 0.0015, tag=2)
    S.ring((0, 0, 0.003), (0, 0, 1), 0.046, 0.0055, 0.001, tag=1)
    S.ring((0, 0, 0.0035), (0, 0, 1), 0.028, 0.0105, 0.0006, tag=5, sq=(1, 1))
    S.ell((0, 0, 0.0045), (0.0105, 0.0105, 0.0065), 0.0004, tag=1)
    S.ring((0, 0, 0.0045), (0, 0, 1), 0.0135, 0.0018, 0.0004, tag=1)
    for i in range(18):
        a = i / 18 * 2 * np.pi
        S.ell((np.cos(a) * 0.0395, np.sin(a) * 0.0395, 0.0055), (0.0026,) * 3, 0.0003, tag=1)
        S.kurve(
            [
                (np.cos(a + b) * (0.022 + 0.013 * b), np.sin(a + b) * (0.022 + 0.013 * b), 0.013)
                for b in np.linspace(0, 0.9, 6)
            ],
            0.001,
            amp=0.0010,
            breit=0.0011,
        )
    for s in (-1, 1):
        S.kurve(
            [
                (s * 0.044, 0.012, 0),
                (s * 0.058, 0.018, 0.0),
                (s * 0.068, 0.008, 0.0),
                (s * 0.064, -0.006, 0),
                (s * 0.054, -0.004, 0),
            ],
            [0.0075, 0.0065, 0.0055, 0.0045, 0.0015],
            0.003,
            tag=2,
            form=1.7,
        )
        S.kurve(
            [(s * 0.044, -0.012, 0), (s * 0.056, -0.020, 0.0), (s * 0.066, -0.022, 0.0)],
            [0.006, 0.0048, 0.001],
            0.003,
            tag=2,
            form=1.7,
        )
    S.rauh(0.0004, 60, 3, 3)
    return S


def spange():
    """Unterarmschiene links: Bronzemanschette mit Jadebändern und Wellen"""
    S = Form(False)
    q = lambda h: R.E + (R.W - R.E) * h
    v = V(0, 0, -1)
    X = lambda h, w, r: q(h) + (o_ * np.cos(w) + v * np.sin(w)) * r
    S.kurve([q(0.22), q(0.5), q(0.86)], [0.0455, 0.0385, 0.0290], glatt=False, tag=2)
    for h, r, k in (
        (0.235, 0.0465, 1),
        (0.845, 0.0305, 1),
        (0.29, 0.0440, 5),
        (0.79, 0.0315, 5),
        (0.335, 0.0445, 1),
        (0.75, 0.0335, 1),
    ):
        S.kurve(
            [X(h, w, r - 0.001) for w in np.linspace(0, 2 * np.pi, 26)],
            0.0040 if k == 1 else 0.0052,
            0.0006,
            tag=k,
            n=60,
        )
    for i in range(3):
        for j in range(5):
            w0 = j * 2 * np.pi / 5 + i * 0.6
            h0 = 0.43 + 0.105 * i
            r = 0.0402 - 0.0095 * (h0 - 0.43) / 0.3
            s = spirale((0, 0), 0.36, 0.05, 90, 1.4, 16)[::-1]
            S.kurve(
                [X(h0 + a * 0.13, w0 + b, r) for a, b in np.r_[s, [[0.25, 0.55], [0.0, 0.95]]]],
                [0.0010] + [0.0021] * 16 + [0.0006],
                0.0006,
                tag=1,
                form=1.6,
            )
    S.auf()
    S.kurve([q(0.1), q(0.5), q(1.0)], [0.0445, 0.0355, 0.0225], glatt=False, tag=4)
    S.zu(0.0008, 1)
    S.ebene(q(0.225), -R.d, 0.001)
    S.ebene(q(0.86), R.d, 0.001)
    S.rauh(0.0005, 40, 3, 2)
    return Umbau(
        S, lambda p: 0.0003 * nz(p, 120, 2), m=lambda p, m: np.where((m == 2) & (nz(p, 24, 4, 0.6, 3) > 0.28), 6, m)
    )
