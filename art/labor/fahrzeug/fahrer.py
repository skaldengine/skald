"""Die Person am Steuer: Anzug, Helm, Hände am Lenkrad. Fahrerplatz links."""

import numpy as np
from form import Mesh
from spline import A
from koerper import bend, join, loft, rounded, tube

SEAT = A([-0.37, 0.0, 0.0])
WHEEL_AT, WHEEL_TILT = A([-0.37, 0.715, -0.335]), 24


def person():
    """Mensch im Overall mit Helm, sitzend"""

    def limb(p, r, n=16):
        return tube(bend(p, 6), np.interp(np.linspace(0, 1, len(bend(p, 6))), np.linspace(0, 1, len(r)), r), n)

    body = loft(
        [
            np.c_[rounded(w, d, min(w, d) * 0.46, 6) * [1, 1], np.zeros(28)][:, [0, 2, 1]] + [0, y, z]
            for y, z, w, d in [
                (0.29, 0.06, 0.30, 0.24),
                (0.36, 0.10, 0.34, 0.25),
                (0.48, 0.16, 0.33, 0.23),
                (0.62, 0.21, 0.39, 0.24),
                (0.72, 0.25, 0.42, 0.22),
                (0.785, 0.275, 0.32, 0.16),
                (0.82, 0.285, 0.14, 0.12),
            ]
        ],
        60,
    )
    suit = [body]
    glove, boot = [], []
    for s in (-1, 1):
        hand = A([s * 0.165, 0.735, -0.325])
        suit.append(
            limb(
                [
                    (s * 0.175, 0.735, 0.25),
                    (s * 0.255, 0.60, 0.10),
                    (s * 0.235, 0.62, -0.10),
                    hand * [1, 1, 1] + [0, -0.01, 0.075],
                ],
                [0.062, 0.052, 0.045, 0.034],
            )
        )
        glove.append(
            limb(
                [
                    hand + [0, -0.01, 0.080],
                    hand + [0, 0.0, 0.03],
                    hand + [-s * 0.012, 0.022, -0.012],
                    hand + [-s * 0.03, 0.012, -0.03],
                ],
                [0.036, 0.040, 0.034, 0.018],
            )
        )
        suit.append(
            limb(
                [(s * 0.09, 0.32, 0.05), (s * 0.13, 0.42, -0.36), (s * 0.12, 0.30, -0.62), (s * 0.11, 0.22, -0.78)],
                [0.092, 0.075, 0.058, 0.045],
            )
        )
        boot.append(
            limb(
                [(s * 0.11, 0.235, -0.76), (s * 0.11, 0.19, -0.83), (s * 0.11, 0.25, -0.93), (s * 0.11, 0.30, -0.965)],
                [0.048, 0.050, 0.040, 0.026],
            )
        )
    c = A([0, 0.985, 0.235])
    a = np.linspace(0, 2 * np.pi, 40, endpoint=False)
    helmet = []
    for t in np.linspace(0.06, np.pi - 0.62, 22):
        y, k = np.cos(t) * 0.142, np.sin(t)
        x, z = 0.122 * k * np.cos(a), 0.150 * k * np.sin(a)
        chin = np.clip(-y / 0.142, 0, 1) * np.clip(-np.sin(a), 0, 1) * 0.030
        helmet.append(np.c_[c[0] + x, c[1] + y + np.zeros(40), c[2] + z - chin])
    helmet = loft(helmet, 60)
    visor = []
    for t in np.linspace(1.12, 1.80, 9):
        b = np.linspace(-np.pi * 0.90, -np.pi * 0.10, 25)
        y, k = np.cos(t) * 0.142, np.sin(t)
        visor.append(
            np.c_[
                c[0] + 0.1245 * k * np.cos(b),
                c[1] + y + np.zeros(25),
                c[2] + 0.1525 * k * np.sin(b) - np.clip(-y / 0.142, 0, 1) * np.clip(-np.sin(b), 0, 1) * 0.030,
            ]
        )
    visor = loft(visor, 60, closed=False)
    if (visor.nrm @ A([0, 0, -1])).sum() < 0:
        visor = Mesh(visor.pos, -visor.nrm, visor.tri[:, ::-1], visor.uv)
    return join(suit), join(glove + boot), helmet, visor
