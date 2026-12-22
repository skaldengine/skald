"""Neue Form des Leibs, Lage auf seiner Oberfläche und die Narben"""

import numpy as np

from .masse import GLIED, PI, gl, rau, ss, wink

# ---------------- Der neue Leib: Halbbreite, Höhe nach oben und unten entlang der Wirbelsäule, darauf Muskeln. phi = 0
# oben, ±pi am Bauch
ZS = np.array([-1, 0, 2, 4, 6.2, 8.5, 12, 16, 19.5, 22.6, 25.5, 29, 33, 37, 40, 42])
BR = np.array([0.66, 0.66, 0.66, 0.76, 1.06, 1.12, 1.10, 1.04, 0.90, 1.02, 0.88, 0.74, 0.56, 0.37, 0.20, 0.12])
OB = np.array([0.72, 0.72, 0.74, 0.86, 1.12, 1.14, 1.06, 1.00, 0.90, 1.02, 0.90, 0.76, 0.58, 0.38, 0.21, 0.12])
UN = np.array([0.70, 0.70, 0.78, 0.98, 1.34, 1.50, 1.42, 1.24, 0.96, 1.02, 0.88, 0.72, 0.54, 0.35, 0.20, 0.12])


def leib(z, phi):
    from scipy.interpolate import PchipInterpolator as I

    w, o, u = I(ZS, BR)(z), I(ZS, OB)(z), I(ZS, UN)(z)
    s, c = np.sin(phi), np.cos(phi)
    k = np.where(c > 0, o, u)
    n = 2.25
    r = (np.abs(s / w) ** n + np.abs(c / k) ** n) ** (-1 / n)
    a = np.abs(phi)
    # Schulterblatt, Oberarm, Brustmuskel, Keule, Rippen, Rückgrat mit Furche daneben
    r = r * (
        1
        + 0.24 * gl(z, 6.4, 1.5) * gl(a, 1.15, 0.42)
        - 0.07 * gl(z, 8.6, 0.5) * gl(a, 1.25, 0.5)
        + 0.12 * gl(z, 5.6, 1.6) * gl(a, 2.2, 0.4)
        + 0.26 * gl(z, 22.4, 1.6) * gl(a, 1.25, 0.48)
        - 0.07 * gl(z, 24.9, 0.7) * gl(a, 1.3, 0.5)
        - 0.06 * gl(z, 20.2, 1.0) * gl(a, 1.7, 0.5)
    )
    rip = np.sin((z + 0.55 * a) * 2 * PI / 0.92)
    r = r * (1 + 0.020 * rip * ss(7.4, 9, z) * ss(19, 16, z) * gl(a, 1.55, 0.55))
    r = r * (1 + 0.055 * gl(a, 0, 0.16) - 0.045 * gl(a, 0.42, 0.20) * ss(0, 5, z))
    p = np.stack([z * 1.0, s * 2 + 9, c * 2], -1)
    return r * (
        1
        + 0.045 * rau(p.reshape(-1, 3), 0.55, 3, 2).reshape(np.shape(r))
        + 0.02 * rau(p.reshape(-1, 3), 1.7, 2, 5).reshape(np.shape(r))
    )


def ort(z, phi, h=0.0):
    r = leib(z, phi)
    e = 0.02
    r1, r0 = leib(z, phi + e), leib(z, phi - e)
    z1, z0 = leib(z + 0.05, phi), leib(z - 0.05, phi)
    s, c = np.sin(phi), np.cos(phi)
    er = np.stack([s, c, 0 * s], -1)
    ep = np.stack([c, -s, 0 * s], -1)
    ez = np.array([0, 0, 1.0])
    tp = er * ((r1 - r0) / (2 * e))[..., None] + ep * r[..., None]
    tz = er * ((z1 - z0) / 0.1)[..., None] + ez
    tp /= np.linalg.norm(tp, axis=-1)[..., None]
    tz /= np.linalg.norm(tz, axis=-1)[..., None]
    n = np.cross(tz, tp)
    n /= np.linalg.norm(n, axis=-1)[..., None]
    n *= np.sign((n * er).sum(-1))[..., None]
    return er * r[..., None] + ez * np.asarray(z)[..., None] + n * np.asarray(h)[..., None], n, tz, tp, r


def spine(z):
    q = np.clip(z / GLIED, 0, 46.999)
    i = np.floor(q).astype(int)
    f = q - i
    J = np.zeros((len(z), 4), np.uint8)
    G = np.zeros((len(z), 4))
    J[:, 0] = i
    J[:, 1] = i + 1
    f = ss(0, 1, f)
    G[:, 0] = 1 - f
    G[:, 1] = f
    return J, G


# ---- Narben: (z, phi, Länge, Breite, Drehung)
def narben():
    r = np.random.default_rng(7)
    L = [
        (7.6, 0.95, 2.6, 0.34, 0.5),
        (7.9, 1.25, 2.4, 0.26, 0.55),
        (8.3, 1.55, 2.0, 0.22, 0.6),
        (15.5, -1.2, 3.4, 0.5, -0.35),
        (3.1, -0.9, 1.5, 0.22, 0.9),
        (27.5, 1.0, 2.2, 0.40, 0.2),
        (12.2, 0.6, 1.4, 0.3, -0.8),
    ]
    for _ in range(26):
        L.append(
            (r.uniform(1.5, 36), r.uniform(-1.8, 1.8), r.uniform(0.3, 1.3), r.uniform(0.10, 0.30), r.uniform(-1.2, 1.2))
        )
    return L


NARBEN = narben()


def narbe(z, phi, R):
    m = np.zeros_like(z)
    for a, b, l, w, d in NARBEN:
        n = np.abs(z - a) < 3
        if not n.any():
            continue
        x, y = z[n] - a, wink(phi[n] - b) * R[n]
        u = x * np.cos(d) + y * np.sin(d)
        v = -x * np.sin(d) + y * np.cos(d) + 0.10 * np.sin(u * 3 + a)
        k = 1 - np.sqrt((u / (l / 2)) ** 2 + (v / (w / 2 + 0.05)) ** 2)
        m[n] = np.maximum(m[n], np.clip(k * 2.2, 0, 1))
    return m
