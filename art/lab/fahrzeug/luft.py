"""Was Luft führt: Heckflügel, Frontlippe, Schweller, Diffusor, Auspuff."""

import numpy as np
from spline import A
from karosse import body
from koerper import bend, box, facing, join, loft, revolve, rounded, turn


def airfoil(chord, thick, camber, n=17):
    t = np.linspace(0, 1, n) ** 1.6
    y = 5 * thick * (0.2969 * np.sqrt(t) - 0.126 * t - 0.3516 * t**2 + 0.2843 * t**3 - 0.1036 * t**4)
    c = -camber * 4 * t * (1 - t)
    up, down = np.c_[t, c + y], np.c_[t, c - y]
    return np.r_[up[::-1], down[1:-1]] * chord


def wing():
    """Heckflügel auf zwei Schwanenhälsen, mit Endplatten und Abrisskante"""
    f = airfoil(0.275, 0.13, 0.055)
    rings = []
    for x in np.linspace(-0.80, 0.80, 25):
        k = 1 - 0.18 * (abs(x) / 0.80) ** 3
        a = np.radians(9 + 3 * np.cos(np.pi * x / 1.6))
        q = f * k
        z, y = q[:, 0] * np.cos(a) + q[:, 1] * np.sin(a), -q[:, 1] * 0 + q[:, 0] * np.sin(a) + q[:, 1]
        rings.append(np.c_[np.full(len(q), x), 1.155 + y - 0.012 * np.cos(np.pi * x / 1.6), 1.925 + z])
    blade = loft(rings, 60)
    ends = []
    for s in (-1, 1):
        o = A(
            [(1.895, 1.215), (2.17, 1.245), (2.215, 1.215), (2.20, 1.075), (2.13, 1.040), (1.97, 1.055), (1.90, 1.12)]
        )
        ends.append(loft([np.c_[np.full(7, s * 0.803 + x), o[:, 1], o[:, 0]] for x in (-0.003, 0.003)], 30))
    necks = []
    for s in (-1, 1):
        c = bend([(0.850, 1.86), (0.965, 1.845), (1.09, 1.875), (1.185, 1.945), (1.198, 2.005)], 7)
        w = np.interp(np.linspace(0, 1, len(c)), [0, 0.4, 1], [0.075, 0.042, 0.050])
        d = np.gradient(c, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        ring = []
        for (y, z), h, (dy, dz) in zip(c, w, d):
            o = rounded(0.012, 2 * h * 0.5, 0.004, 3)
            ring.append(np.c_[s * 0.36 + o[:, 0], y - dz * o[:, 1], z + dy * o[:, 1]])
        necks.append(loft(ring, 45))
        necks.append(box((0.040, 0.010, 0.12), 0.004).moved((s * 0.36, 0.868, 1.862), turn("x", 3)))
    return blade, join(ends), join(necks)


def outline(y, at_nose, n=33):
    """Vorderkante des Bugs in der Draufsicht bei Höhe y"""
    p = body.at(np.linspace(0.0, 0.30, 400).repeat(80), np.tile(np.linspace(0.05, 0.5, 80), 400), False)
    p = p[np.abs(p[:, 1] - y) < 0.012]
    x = np.linspace(0, 0.86, n)
    z = A([p[np.abs(p[:, 0] - q) < 0.02][:, 2].min() if (np.abs(p[:, 0] - q) < 0.02).any() else np.nan for q in x])
    good = ~np.isnan(z)
    return x, np.interp(x, x[good], z[good])


def splitter():
    x, z = outline(0.145, True)
    z = np.convolve(np.pad(z, 3, "edge"), np.ones(7) / 7, "valid")
    x, z = np.r_[-x[:0:-1], x], np.r_[z[:0:-1], z]
    rings = [
        A(
            [
                (q, 0.098, r - 0.040),
                (q, 0.104, r - 0.046),
                (q, 0.110, r - 0.040),
                (q, 0.114, r + 0.10),
                (q, 0.098, r + 0.10),
            ]
        )
        for q, r in zip(x, z)
    ]
    lip = loft(rings, 40)
    return lip


def skirts():
    out = []
    for s in (-1, 1):
        r = [
            A(
                [
                    (s * 0.86, 0.098),
                    (s * (0.955 + 0.02 * np.sin(t * np.pi)), 0.100),
                    (s * (0.958 + 0.02 * np.sin(t * np.pi)), 0.107),
                    (s * 0.86, 0.118),
                ]
            )
            for t in np.linspace(0, 1, 15)
        ]
        out.append(loft([np.c_[q, np.full(4, z)] for q, z in zip(r, np.linspace(-0.90, 0.90, 15))], 40))
    return join(out)


def diffuser():
    r = []
    for x in np.linspace(-0.70, 0.70, 15):
        r.append(
            A(
                [
                    (x, 0.120, 1.55),
                    (x, 0.200, 1.90),
                    (x, 0.315, 2.13),
                    (x, 0.330, 2.13),
                    (x, 0.215, 1.89),
                    (x, 0.135, 1.55),
                ]
            )
        )
    plate = loft(r, 40)
    fins = []
    for x in (-0.52, -0.31, -0.105, 0.105, 0.31, 0.52):
        o = A([(1.60, 0.112), (2.08, 0.132), (2.165, 0.20), (2.165, 0.318), (1.90, 0.205), (1.60, 0.128)])
        fins.append(loft([np.c_[np.full(6, x + d), o[:, 1], o[:, 0]] for d in (-0.004, 0.004)], 30))
    back = box((0.98, 0.12, 0.02), 0.004).moved((0, 0.375, 2.03))
    return plate + join(fins), back


def exhaust():
    pipe, inner = [], []
    for s in (-1, 1):
        p = [(0.0, 0.050), (0.235, 0.052), (0.240, 0.050), (0.236, 0.0465), (0.10, 0.045)]
        pipe.append(revolve(p, 40).moved((s * 0.066, 0.392, 1.955), turn("y", -90)))
        inner.append(revolve([(0.05, 0.0), (0.05, 0.046)], 24).moved((s * 0.066, 0.392, 1.955), turn("y", -90)))
    m = join(inner)
    m.nrm[:] = [0, 0, 1]
    return join(pipe), facing(m)
