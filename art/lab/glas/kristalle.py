"""Gewachsenes: Kristallgruppen, Bernstein mit Einschluss, Jade, Eiswand."""

import numpy as np
from formen import huelle, kanten, schreiben, bewegt, drehung
import sdf
from rauschen import noise


def saeule(mat, rng, laenge, dick):
    """Quarz: sechs Flächen, ungleich breit, schiefe Spitze"""
    a = np.arange(6) * np.pi / 3 + rng.uniform(-0.12, 0.12, 6)
    r = dick * rng.uniform(0.82, 1.12, 6)
    f = np.stack([np.cos(a), np.sin(a)], 1)
    p = []
    hoch = laenge * rng.uniform(0.70, 0.86, 6)
    for i in range(6):
        for y, k in ((-0.25 * laenge, 0.86), (hoch[i], 1.0)):
            p.append((f[i, 0] * r[i] * k, y, f[i, 1] * r[i] * k))
    for _ in range(2):
        x, z = rng.uniform(-0.22, 0.22, 2) * dick
        p.append((x, laenge * rng.uniform(0.97, 1.0), z))
    return huelle(mat, p, 2.0)


def gruppe(name, mat, seed, n, gross, streu, fuss):
    rng = np.random.RandomState(seed)
    teile = []
    for k in range(n):
        g = gross * (1.0 if k == 0 else rng.uniform(0.22, 0.78) ** 1.1)
        w = rng.uniform(0, 360)
        kipp = 4 if k == 0 else rng.uniform(12, 52)
        R = drehung(y=w) @ drehung(x=kipp)
        d = streu * (0 if k == 0 else rng.uniform(0.3, 1))
        ort = np.array([np.sin(np.radians(w)) * d, 0.0, np.cos(np.radians(w)) * d])
        teile.append(bewegt(saeule(mat, rng, g, g * rng.uniform(0.115, 0.19)), ort, R))
    # Muttergestein darunter
    r = streu * 1.55

    def fels(p):
        q = p / np.array([r, fuss, r], np.float32)
        d = (sdf.ln(q) - 1) * fuss
        return d + 0.10 * fuss * noise(p * 7 / r + 3, 3) + 0.05 * fuss * noise(p * 23 / r, 2)

    pos, nrm, tri = sdf.mesh(fels, (-r * 1.2, -fuss * 1.3, -r * 1.2), (r * 1.2, fuss * 1.3, r * 1.2), r / 22)
    import skraw

    teile.append(skraw.Part("glas_fels", pos, nrm, tri))
    schreiben(name, teile)


def klumpen(name, mat, seed, halb, rau, h, dazu=()):
    halb = np.asarray(halb, np.float32)

    def f(p):
        q = p / halb
        d = (sdf.ln(q) - 1) * halb.min()
        return d + rau * halb.min() * (
            noise(p / halb.max() * 1.6 + seed, 2) + 0.35 * noise(p / halb.max() * 5 + seed, 2)
        )

    pos, nrm, tri = sdf.mesh(f, -halb * 1.5, halb * 1.5, h)
    import skraw

    schreiben(name, [skraw.Part(mat, pos, nrm, tri), *dazu])


def kaefer():
    """Einschluss im Bernstein: ein Käfer aus drei Eiern und sechs Beinen"""

    def f(p):
        x = p.copy()
        x[:, 0] = np.abs(x[:, 0])
        d = sdf.smin(
            sdf.ell(p, (0, 0, 0.004), (0.0042, 0.0030, 0.0070)),
            sdf.ell(p, (0, 0.0002, -0.0045), (0.0034, 0.0026, 0.0032)),
            0.001,
        )
        d = sdf.smin(d, sdf.ell(p, (0, -0.0002, -0.0085), (0.0022, 0.0018, 0.0020)), 0.0006)
        for z, w in ((-0.004, -0.005), (0.001, 0.001), (0.005, 0.007)):
            d = np.minimum(
                d,
                sdf.poly(
                    x,
                    [(0.003, -0.001, z), (0.0075, 0.001, z + w * 0.5), (0.0105, -0.003, z + w)],
                    [0.0005, 0.0004, 0.00025],
                ),
            )
        return np.minimum(
            d, sdf.poly(x, [(0.0008, 0, -0.010), (0.003, 0.001, -0.014), (0.0055, 0.0005, -0.0155)], 0.00025)
        )

    pos, nrm, tri = sdf.mesh(f, (-0.013, -0.006, -0.018), (0.013, 0.006, 0.014), 0.00035)
    import skraw

    return skraw.Part("glas_kaefer", pos, nrm, tri)


def eiswand():
    """Geschmolzener Block: gewellte Vorderseite, Zapfen am oberen Rand. Grob genug für das volle Strahlennetz"""
    zapf = np.random.RandomState(5)
    z = [(zapf.uniform(-2.0, 2.0), zapf.uniform(0.25, 0.9), zapf.uniform(0.05, 0.11)) for _ in range(17)]

    def f(p):
        d = sdf.box(p, (0, 1.75, 0), (2.15, 1.85, 0.62), 0.28)
        d = (
            d
            + 0.16 * noise(p * np.array([0.9, 0.45, 0.9], np.float32) + 4, 2)
            + 0.035 * noise(p * np.array([3.2, 1.1, 3.2], np.float32), 2)
        )
        for x, l, r in z:
            d = sdf.smin(d, sdf.cone(p, (x, 3.45, 0.62), (x, 3.45 - l, 0.70), r, 0.008), 0.10)
        return d

    pos, nrm, tri = sdf.mesh(f, (-2.7, -0.4, -1.1), (2.7, 4.0, 1.15), 0.085)
    import skraw

    schreiben("eiswand", [skraw.Part("glas_eis", pos, nrm, tri)])


def alle():
    gruppe("quarz0", "glas_quarz", 3, 11, 0.34, 0.085, 0.05)
    gruppe("quarz1", "glas_quarz", 8, 9, 0.26, 0.075, 0.045)
    gruppe("amethyst0", "glas_amethyst", 21, 15, 1.55, 0.42, 0.26)
    gruppe("amethyst1", "glas_amethyst", 34, 12, 1.05, 0.36, 0.22)
    klumpen("bernstein", "glas_bernstein", 2, (0.030, 0.021, 0.034), 0.16, 0.0021, [kaefer()])
    klumpen("jade", "glas_jade", 9, (0.045, 0.030, 0.038), 0.10, 0.0026)
    eiswand()
