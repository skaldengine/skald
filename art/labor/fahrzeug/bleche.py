"""Bleche und Scheiben: teilt Rumpf und Dach an echten Fugen auf. Jede Region ist eine Funktion, innen negativ."""

import numpy as np
from scipy.spatial import cKDTree
from form import Mesh, cut, disc, polygon, split
from karosse import WHEEL, body, body_top, roof, roof_top

GAP = 0.0019
STEP = 0.0105


def both(*f):
    return lambda p, n: np.max([g(p, n) for g in f], axis=0)


def either(*f):
    return lambda p, n: np.min([g(p, n) for g in f], axis=0)


def but(f, *g):
    return lambda p, n: np.max([f(p, n)] + [-q(p, n) for q in g], axis=0)


def side(poly, r=0.02):
    f = polygon(poly, r)
    return lambda p, n: f(p[:, 2], p[:, 1])


def top(poly, r=0.02):
    f = polygon(poly, r)
    return lambda p, n: f(p[:, 0], p[:, 2])


def front(poly, r=0.02):
    f = polygon(poly, r)
    return lambda p, n: f(p[:, 0], p[:, 1])


def where(f):
    return lambda p, n: f(*p.T)


# ---- Öffnungen des Rumpfs ------------------------------------------------------------------------
arches = either(
    *(
        both(where(lambda x, y, z, a=a, r=r, q=q: disc(a, r, q)(z, y)), where(lambda x, y, z: 0.60 - x))
        for a, (r, q) in WHEEL.items()
    )
)
# Unter dem Dach liegt kein Blech
cabin = both(where(lambda x, y, z: y - roof_top(x, z) + 0.004), where(lambda x, y, z: 0.6 - y))
floor = both(where(lambda x, y, z: y - 0.285), lambda p, n: 0.62 + n[:, 1])
mouth = both(
    front([(-0.5, 0.175), (0.44, 0.175), (0.50, 0.275), (0.42, 0.335), (-0.5, 0.335)], 0.032),
    where(lambda x, y, z: z + 1.9),
)
gill = both(
    front([(0.555, 0.180), (0.780, 0.205), (0.745, 0.395), (0.600, 0.345)], 0.03),
    where(lambda x, y, z: z + 1.62),
    lambda p, n: (n[:, 2] + 0.45) * 0.2,
)
scoop = both(
    side([(0.72, 0.475), (0.845, 0.450), (0.885, 0.700), (0.800, 0.690)], 0.03), where(lambda x, y, z: 0.6 - x)
)
lamp = both(
    lambda p, n: polygon(
        [(0.545, 0.0), (0.615, -0.055), (0.80, 0.075), (0.835, 0.235), (0.75, 0.215), (0.60, 0.095)], 0.026
    )(p[:, 0], (p[:, 2] + 1.90) * 0.72 + (p[:, 1] - 0.60) * 0.70),
    where(lambda x, y, z: z + 1.45),
    where(lambda x, y, z: 0.5 - y),
)
light = both(
    front([(-0.6, 0.712), (0.70, 0.712), (0.800, 0.735), (0.808, 0.765), (-0.6, 0.752)], 0.010),
    where(lambda x, y, z: 1.80 - z),
)
vent = both(
    front([(0.50, 0.42), (0.78, 0.45), (0.80, 0.60), (0.74, 0.62), (0.56, 0.53)], 0.03), where(lambda x, y, z: 1.80 - z)
)
skirt = both(
    front([(-1, 0.10), (0.70, 0.10), (0.735, 0.30), (0.52, 0.385), (-1, 0.385)], 0.02), where(lambda x, y, z: 1.70 - z)
)
holes = either(arches, cabin, floor, mouth, gill, scoop, lamp, light, vent, skirt)

# ---- Teile des Rumpfs ----------------------------------------------------------------------------
nose_line = side(
    [(-3, -1), (-1.60, -1), (-1.60, 0.30), (-1.64, 0.46), (-1.80, 0.585), (-1.95, 0.606), (-3, 0.606)], 0.0
)
bonnet = both(
    top([(-0.7, -2.4), (0.50, -2.4), (0.535, -1.70), (0.625, -1.05), (0.60, -0.55), (-0.7, -0.55)], 0.03),
    where(lambda x, y, z: 0.5 - y),
)
door = both(
    side([(-0.700, 0.235), (0.530, 0.235), (0.660, 0.520), (0.615, 0.90), (-0.655, 0.90), (-0.735, 0.60)], 0.05),
    where(lambda x, y, z: 0.58 - x),
)
tail_line = side([(3, -1), (1.62, -1), (1.62, 0.33), (1.70, 0.560), (1.82, 0.672), (3, 0.690)], 0.0)
hatch = both(
    top([(-0.7, 0.9), (0.52, 0.9), (0.545, 1.70), (0.50, 1.985), (-0.7, 1.985)], 0.04), where(lambda x, y, z: 0.6 - y)
)
sill = both(where(lambda x, y, z: y - 0.228), where(lambda x, y, z: np.abs(z) - 1.0), where(lambda x, y, z: 0.6 - x))
flap = both(where(lambda x, y, z: disc(0.0, 0.0, 0.074)(z + 0.98, x - 0.775)), where(lambda x, y, z: 0.7 - y))


def stripe(p):
    """Zwei Rennstreifen von der Nase bis zum Heck, jeder mit einer feinen Linie daneben"""
    x = np.abs(p[:, 0])
    return np.minimum(np.abs(x - 0.150) - 0.085, np.abs(x - 0.262) - 0.007)


ROUND = 0.02, 0.555, 0.150  # z, y, Halbmesser


def roundel(p):
    """Kreis für die Startnummer auf der Tür"""
    d = np.hypot(p[:, 2] - ROUND[0], p[:, 1] - ROUND[1]) - ROUND[2]
    return np.where(p[:, 0] > 0.6, d, 1.0)


PANELS = {
    "nose": but(nose_line, holes),
    "bonnet": but(bonnet, nose_line, holes),
    "door": but(door, holes, sill),
    "sill": but(sill, holes),
    "flap": but(flap, nose_line, bonnet, holes),
    "wing": but(where(lambda x, y, z: z + 0.10), nose_line, bonnet, door, sill, flap, holes),
    "hatch": but(hatch, tail_line, holes),
    "tail": but(tail_line, hatch, holes),
    "quarter": but(where(lambda x, y, z: 0.10 - z), tail_line, hatch, door, sill, holes),
}

# ---- Dach ----------------------------------------------------------------------------------------
above = where(lambda x, y, z: body_top(x, z) - y + 0.002)
screen = both(
    where(lambda x, y, z: z + 0.02),
    front([(-1, 0.82), (0.60, 0.795), (0.660, 0.822), (0.520, 1.085), (0.46, 1.128), (-1, 1.176)], 0.04),
    lambda p, n: n[:, 0] - 0.80,
)
window = both(
    side(
        [
            (-0.640, 0.838),
            (0.640, 0.858),
            (0.900, 0.965),
            (0.720, 1.045),
            (0.330, 1.098),
            (-0.02, 1.092),
            (-0.24, 1.020),
        ],
        0.034,
    ),
    where(lambda x, y, z: 0.42 - x),
)
window_rear = both(
    top([(-1, 0.78), (0.44, 0.80), (0.40, 1.36), (0.36, 1.46), (-1, 1.50)], 0.07), where(lambda x, y, z: 0.8 - y)
)
glass = either(screen, window, window_rear)
FRAME = 0.012


def build():
    """{(Teil, Werkstoff): Netz} der Hälfte mit x > 0"""
    out = {}
    for name, r in PANELS.items():
        out[name, "paint"] = cut(body, r, STEP, gap=GAP)
    out["roof", "paint"] = cut(roof, both(above, but(where(lambda x, y, z: x * 0 - 1), glass)), STEP, gap=GAP)
    for name, r in dict(screen=screen, window=window, window_rear=window_rear).items():
        inside = lambda p, n, r=r: r(p, n) + FRAME
        out[name, "glass"] = cut(roof.inner(0.0035), both(above, inside), 0.014, wrap=0.0008, depth=0.003)
        out[name, "seal"] = cut(roof.inner(0.0028), both(above, but(r, inside)), 0.007, wrap=0.001, depth=0.012)
    # Hinter den Fugen ist es dunkel, nicht hell
    solid = but(where(lambda x, y, z: x * 0 - 1), either(arches, cabin, mouth, gill, scoop, lamp, vent, skirt))
    out["liner", "under"] = unfold(cut(body.inner(0.013), solid, 0.02, edge=False))
    frame = both(above, but(where(lambda x, y, z: x * 0 - 1), lambda p, n: glass(p + n * 0.022, n) - 0.012))
    out["pillars", "trim"] = flip(cut(roof.inner(0.022), frame, 0.02, edge=False))
    out["floor", "under"] = cut(body, both(floor, but(where(lambda x, y, z: x * 0 - 1), arches)), 0.03, edge=False)
    out["lamp", "clear"] = cut(body.inner(0.001), lamp, 0.010, gap=GAP, wrap=0.001, depth=0.006)
    out["light", "tail"] = cut(body.inner(0.004), light, 0.009, gap=GAP, wrap=0.002, depth=0.012)
    for name in ("nose", "bonnet", "roof", "hatch", "tail", "door"):
        a, b = split(out[name, "paint"], roundel if name == "door" else stripe)
        out[name, "number" if name == "door" else "second"], out[name, "paint"] = a, b
    # Von außen gesehen steht die Zahl aufrecht, u läuft auf dieser Seite nach vorn
    m = out["door", "number"]
    m.uv = np.c_[0.5 - (m.pos[:, 2] - ROUND[0]) / 2 / ROUND[2], 0.5 - (m.pos[:, 1] - ROUND[1]) / 2 / ROUND[2]]
    return out


def unfold(m):
    """In engen Kehlen stülpt sich die Innenfläche um und steht aus dem Blech heraus: diese Dreiecke weg"""
    _, p, n = body.grid(((0, 1), (0, 1)), (900, 560))
    p, n = p.reshape(-1, 3), n.reshape(-1, 3)
    mid = m.pos[m.tri].mean(1)
    _, i = cKDTree(p).query(mid)
    m.tri = m.tri[((mid - p[i]) * n[i]).sum(1) < -0.007]
    return m


def flip(m):
    return Mesh(m.pos, -m.nrm, m.tri[:, ::-1], m.uv)


if __name__ == "__main__":
    import os, sys, time

    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    import skraw

    t = time.time()
    parts = []
    for (name, mat), m in build().items():
        print(f"{name:12} {mat:8} {len(m.tri):7} {time.time() - t:5.1f} s")
        m = m.both()
        parts.append(skraw.Part("fahrzeug_" + mat, m.pos, m.nrm, m.tri, m.uv))
    skraw.write(sys.argv[1], parts)
