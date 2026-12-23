"""Form der Karosserie: Rumpf und Dach als zwei B-Spline-Flächen je Hälfte (x >= 0), dazu Kotflügellippen, Sicken und
die Mulde der Tür als Verschiebung. Maße in Metern, Vorderachse bei z = -1.30, Hinterachse bei 1.30."""

import numpy as np
from spline import A, Surface, through

FRONT, REAR = -1.30, 1.30
WHEEL = {FRONT: (0.343, 0.376), REAR: (0.361, 0.396)}  # Halbmesser von Rad und Radlauf

Z = [-2.05, -1.70, -1.30, -0.85, -0.40, 0.20, 0.80, 1.30, 1.70, 2.10]
wide = through(Z, [0.835, 0.915, 0.945, 0.915, 0.900, 0.905, 0.945, 0.975, 0.955, 0.880])
low = through(Z, [0.125, 0.112, 0.105, 0.105, 0.105, 0.105, 0.108, 0.125, 0.170, 0.250])
crest = through(Z, [0.600, 0.690, 0.772, 0.780, 0.775, 0.790, 0.832, 0.872, 0.862, 0.822])
hood = through(Z, [0.585, 0.655, 0.722, 0.775, 0.800, 0.800, 0.818, 0.842, 0.852, 0.840])
# Fällt langsamer als 1 m je Meter, sonst faltet sich die Fläche an der Ecke
bow = through([-2.17, -1.9, -1.55, -1.15], [0.37, 0.28, 0.11, 0.0])
tail = through([1.45, 1.95, 2.15], [0.0, 0.17, 0.20])


def section(z, mid=None, flat=1.0, slim=1.0):
    """Umriss bei z von der Mitte unten über die Seite zur Mitte oben. `flat` drückt ihn zur Höhe `mid` zusammen"""
    w, l, c, h = float(wide(z)) * slim, float(low(z)), float(crest(z)), float(hood(z))
    # Die breiteste Stelle bleibt unter der Schulter, auch wo die Haube tief liegt: sonst faltet sich die Fläche
    m = min(0.545, c - 0.165)
    p = [
        (0.0, l),
        (0.45 * w, l),
        (0.80 * w, l),
        (0.925 * w, l + 0.012),
        (0.965 * w, l + 0.075),
        (0.970 * w, 0.36),
        (1.000 * w, m),
        (0.992 * w, c - 0.125),
        (0.955 * w, c - 0.032),
        (0.850 * w, c + 0.016),
        (0.700 * w, c + 0.004),
        (0.540 * w, (c + h) / 2 - 0.006),
        (0.330 * w, h - 0.001),
        (0.150 * w, h + 0.004),
        (0.0, h + 0.004),
    ]
    p = A(p)
    if mid is not None:
        p[:, 1] = mid + (p[:, 1] - mid) * flat
    q = np.zeros((len(p), 3))
    q[:, 0], q[:, 1] = p[:, 0], p[:, 1]
    q[:, 2] = z + (float(bow(z)) - float(tail(z))) * np.abs(p[:, 0] / w) ** 2.3 * w / 0.9
    return q


def body_net():
    rows = []
    for z, f, s in [(-2.165, 0.0, 0.95), (-2.165, 0.45, 0.95), (-2.155, 0.80, 0.96), (-2.115, 0.965, 0.985)]:
        # Die Kappe schließt sich in der Höhe der breitesten Stelle, sonst läuft ihr Rand zurück
        rows.append(section(z, float(crest(z)) - 0.165, f, s))
    rows += [section(z) for z in np.r_[-2.02, -1.92, np.linspace(-1.80, 1.80, 19), 1.92, 2.02]]
    for z, f, s in [(2.105, 0.97, 0.99), (2.150, 0.86, 0.98), (2.150, 0.50, 0.97), (2.140, 0.0, 0.97)]:
        rows.append(section(z, 0.545, f, s))
    return A(rows)


def soft(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def bell(x, w):
    return np.exp(-((x / w) ** 2))


def dents(p):
    """Verschiebung der Punkte des Rumpfs"""
    x, y, z = p.T
    d = np.zeros_like(p)
    side = soft(x, 0.66, 0.84) * soft(y, 0.09, 0.20)
    for at, (r, arch) in WHEEL.items():
        q = np.hypot(z - at, y - r) - arch
        # Lippe um das Rad, darüber eine weiche Kehle
        # An der Ecke vor dem Vorderrad läuft die Fläche schon quer: Eine volle Lippe stülpt sie dort um
        lip = 0.020 * (1 - 0.8 * soft(z, at - 0.20, at - 0.36)) if at < 0 else 0.020
        d[:, 0] += side * (lip * bell(q - 0.004, 0.030) - 0.010 * bell(q - 0.085, 0.045)) * soft(q, -0.12, 0.0)
    # Mulde der Tür: beginnt schmal hinter dem Vorderrad und öffnet sich zum Lufteinlass
    along = soft(z, -0.86, -0.35) * soft(z, 1.02, 0.78)
    mid = 0.455 + 0.085 * soft(z, -0.6, 0.8)
    open_ = 0.075 + 0.055 * soft(z, -0.6, 0.8)
    d[:, 0] -= side * along * (0.034 + 0.020 * soft(z, 0.0, 0.8)) * bell(y - mid, open_)
    # Kante darüber
    line = 0.672 + 0.045 * soft(z, -1.0, 1.0)
    d[:, 0] += side * soft(z, -1.05, -0.7) * soft(z, 1.15, 0.7) * 0.007 * bell(y - line, 0.018)
    # Schweller steht unten vor
    d[:, 0] += side * soft(z, -0.92, -0.80) * soft(z, 0.92, 0.80) * 0.016 * bell(y - 0.175, 0.035)
    # Haube: zwei Falten, die zur Nase zusammenlaufen
    top = soft(y, 0.5, 0.62) * soft(x, 0.70, 0.60)
    fold = 0.20 + 0.20 * soft(z, -2.0, -0.7)
    d[:, 1] += top * soft(z, -0.45, -0.7) * soft(z, -2.10, -1.8) * 0.011 * bell(x - fold, 0.035)
    # Abrisskante am Heck
    lip = soft(z, 1.86, 2.04) * soft(y, 0.74, 0.83)
    d[:, 1] += lip * 0.020
    # Der Bug über dem Einlass zieht sich nach innen, die Unterlippe steht vor
    nose = soft(z, -1.75, -2.0)
    d[:, 2] -= nose * 0.030 * bell(y - 0.150, 0.035)
    d[:, 2] += nose * 0.018 * bell(y - 0.475, 0.030)
    # Hinten: Rücklicht liegt in einer Kehle
    back = soft(z, 1.80, 2.0)
    d[:, 2] -= back * 0.030 * bell(y - 0.735, 0.050)
    return d


body = Surface(body_net(), flip=True, warp=dents)

# ---- Dach ------------------------------------------------------------------------------------------------------------
K = [-1.02, -0.80, -0.45, -0.10, 0.20, 0.60, 1.00, 1.40, 1.80]
roof_y = through(K, [0.735, 0.850, 1.040, 1.185, 1.232, 1.205, 1.105, 0.965, 0.835])
rail_y = through(K, [0.700, 0.800, 0.960, 1.095, 1.150, 1.122, 1.020, 0.895, 0.780])
rail_x = through(K, [0.560, 0.590, 0.590, 0.570, 0.565, 0.555, 0.520, 0.470, 0.420])
foot_x = through(K, [0.700, 0.740, 0.790, 0.810, 0.815, 0.810, 0.770, 0.690, 0.600])
foot_y = through(K, [0.640, 0.700, 0.735, 0.740, 0.745, 0.760, 0.780, 0.780, 0.740])


def roof_net():
    rows = []
    for z in np.linspace(K[0], K[-1], 21):
        t, r, x, f, g = (float(q(z)) for q in (roof_y, rail_y, rail_x, foot_x, foot_y))
        p = [
            (f + 0.02, g - 0.06),
            (f, g),
            (f * 0.62 + x * 0.38, g + (r - g) * 0.42),
            (f * 0.20 + x * 0.80, g + (r - g) * 0.82),
            (x * 0.985, r + (t - r) * 0.18),
            (x * 0.86, r + (t - r) * 0.62),
            (x * 0.58, r + (t - r) * 0.90),
            (x * 0.25, t),
            (0.0, t),
        ]
        q = np.zeros((len(p), 3))
        q[:, :2] = p
        # Die Scheibe ist nach vorn gewölbt
        curve = 0.24 * soft(A(z), 0.15, -0.7) + 0.0
        back = 0.10 * soft(A(z), 0.6, 1.5)
        q[:, 2] = z + (curve - back) * np.minimum(q[:, 0] / 0.62, 1.25) ** 2.2
        rows.append(q)
    return A(rows)


roof = Surface(roof_net(), flip=True)


class Heights:
    """Höhe einer Fläche über (x, z), aus einem dichten Raster"""

    def __init__(s, surface, top):
        from scipy.interpolate import griddata

        u, v = np.meshgrid(np.linspace(0, 1, 260), np.linspace(*top, 160), indexing="ij")
        p = surface.at(u.ravel(), v.ravel(), False)
        s.x, s.z = np.linspace(0, 1.0, 126), np.linspace(-2.2, 2.2, 551)
        p = np.r_[p, p[p[:, 0] < 0.05] * [-1, 1, 1]]
        X, Zz = np.meshgrid(s.x, s.z, indexing="ij")
        s.y = griddata(p[:, [0, 2]], p[:, 1], (X, Zz), method="linear", fill_value=-1.0)

    def __call__(s, x, z):
        fx = np.clip(A(x) / s.x[1], 0, len(s.x) - 1.001)
        fz = np.clip((A(z) - s.z[0]) / (s.z[1] - s.z[0]), 0, len(s.z) - 1.001)
        i, j = fx.astype(int), fz.astype(int)
        a, b = fx - i, fz - j
        g = s.y
        return (g[i, j] * (1 - a) + g[i + 1, j] * a) * (1 - b) + (g[i, j + 1] * (1 - a) + g[i + 1, j + 1] * a) * b


body_top = Heights(body, (0.62, 1.0))
roof_top = Heights(roof, (0.0, 1.0))
