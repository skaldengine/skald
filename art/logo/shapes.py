import numpy as np, math
from shapely.geometry import Polygon, Point, LineString, box
from shapely.ops import unary_union
from shapely import affinity


def bogen(cx, cy, r, a, b, n=120):
    t = np.radians(np.linspace(a, b, n))
    return np.c_[cx + r * np.cos(t), cy + r * np.sin(t)]


def band(p, w):
    d = np.gradient(p, axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    n = np.c_[-d[:, 1], d[:, 0]]
    w = np.asarray(w)[:, None] / 2
    return Polygon(np.r_[p + n * w, (p - n * w)[::-1]]).buffer(0)


def pfad(g):
    gs = getattr(g, "geoms", [g])
    o = ""
    for q in gs:
        if q.geom_type != "Polygon":
            continue
        for r in [q.exterior, *q.interiors]:
            c = list(r.simplify(0.05).coords)[:-1]
            o += "M" + "L".join(f"{x:.2f} {y:.2f}" for x, y in c) + "Z"
    return o


def laenge(p):
    return np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]


def glatt(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


# --- Rabe: ein S, oben Schnabel, unten Schwungfedern
def rabe():
    r = 43
    o = bogen(128, 85, r, -8, -270, 160)
    u = bogen(128, 171, r, -90, 150, 160)
    p = np.r_[o, u[1:]]
    s = laenge(p)
    L = s[-1]
    t = s / L
    w = 20 + 18 * np.sin(np.pi * np.clip(t, 0, 1)) ** 0.8 + 6 * glatt(t, 0.6, 0.95)
    k = band(p, w)
    kopf = Point(140, 60).buffer(31, 128)
    # Schnabel: zwei Bögen, die sich in einer Spitze treffen
    ob = [(150, 31.5), (176, 33), (203, 48), (221, 84)]

    def bez(a, b, c, d, n=60):
        q = np.linspace(0, 1, n)[:, None]
        a, b, c, d = map(np.array, (a, b, c, d))
        return (1 - q) ** 3 * a + 3 * (1 - q) ** 2 * q * b + 3 * (1 - q) * q * q * c + q**3 * d

    oben = bez((140, 29), (178, 27), (210, 46), (222, 92))
    unten = bez((222, 92), (204, 74), (186, 74), (160, 84))
    schn = Polygon(np.r_[oben, unten, [(140, 80)]]).buffer(0)
    k = unary_union([k, kopf, schn])
    k = k.buffer(5, 64).buffer(-5, 64)
    return k


def bez(a, b, c, d, n=60):
    q = np.linspace(0, 1, n)[:, None]
    a, b, c, d = map(np.array, (a, b, c, d))
    return (1 - q) ** 3 * a + 3 * (1 - q) ** 2 * q * b + 3 * (1 - q) * q * q * c + q**3 * d


def rabe2():
    r = 43
    o = bogen(128, 85, r, -60, -270, 160)
    u = bogen(128, 171, r, -90, 62, 100)
    p = np.r_[o, u[1:]]
    t = laenge(p)
    t /= t[-1]
    w = np.interp(t, [0, 0.25, 0.55, 0.8, 1], [40, 36, 41, 45, 46])
    k = band(p, w)
    kopf = Point(141, 61).buffer(32, 128)
    oben = bez((138, 29.2), (180, 24), (214, 44), (226, 98))
    unten = bez((226, 98), (206, 78), (188, 75), (158, 88))
    k = unary_union([k, kopf, Polygon(np.r_[oben, unten, [(140, 80)]]).buffer(0)])
    federn = []
    for i, (off, ende) in enumerate([(15.6, 196), (0, 172), (-15.4, 146)]):
        a = bogen(128, 171, r + off, 30, ende, 160)
        s = laenge(a)
        s /= s[-1]
        b = 13.2 * np.where(s < 0.62, 1, np.sqrt(np.clip(1 - ((s - 0.62) / 0.38) ** 2, 0, 1)))
        federn.append(band(a, np.maximum(b, 0.05)))
    k = unary_union([k, *federn])
    # Rückenlinie zum Kopf glätten
    k = k.buffer(1.2, 32).buffer(-1.2, 32)
    auge = Point(150, 57).buffer(6.2, 64)
    lid = LineString([(138, 51), (163, 57)]).buffer(1.4)
    return k.difference(auge)


def feder():
    # Klinge, Schreibfeder und Flamme in einem: spitze Linse, von einer S-Linie geteilt
    R = 150
    h = math.sqrt(R * R - (R - 54) ** 2)
    L = Point(128 - (R - 54), 128).buffer(R, 256).intersection(Point(128 + (R - 54), 128).buffer(R, 256))
    top, bot = 128 - h, 128 + h
    m = np.r_[
        bez((128, top - 6), (128, top + 30), (176, 92), (128, 128), 120),
        bez((128, 128), (80, 164), (128, bot - 30), (128, bot + 6), 120)[1:],
    ]
    naht = band(m, np.full(len(m), 9.0))
    li = Polygon(np.r_[m, [(-50, bot + 6), (-50, top - 6)]]).buffer(0)
    a = L.intersection(li).difference(naht)
    b = L.difference(li).difference(naht)
    f = lambda g: affinity.scale(affinity.rotate(g, 24, origin=(128, 128)), 1.02, 1.02, origin=(128, 128))
    return f(a), f(b)


def falte():
    # Ein gefaltetes Band, das ein S ergibt: jede Fläche ein eigener Ton
    P = lambda *q: Polygon(q)
    return [
        (P((188, 44), (214, 82), (112, 82), (76, 44)), 0),
        (P((76, 44), (112, 82), (84, 112), (42, 86)), 1),
        (P((42, 86), (84, 112), (214, 170), (172, 144), (84, 104)), 2),
    ]


F = dict(rabe=rabe2, feder=feder)
if __name__ == "__main__":
    import json

    a, b = feder()
    d = dict(rabe=pfad(rabe2()), fa=pfad(a), fb=pfad(b))
    json.dump(d, open("pfade.json", "w"))
    G = "#F2A541"
    D = "#0F1217"
    W = "#F4EFE6"

    def sv(inn, s, bg, rx=56):
        return f'<svg width="{s}" height="{s}" viewBox="0 0 256 256">' \
            f'<rect width="256" height="256" rx="{rx}" fill="{bg}"/>{inn}</svg>'

    def ra(c):
        return f'<path fill-rule="evenodd" fill="{c}" d="{d["rabe"]}"/>'

    def fe(c1, c2):
        return f'<path fill="{c1}" d="{d["fa"]}"/><path fill="{c2}" d="{d["fb"]}"/>'

    h = '<!doctype html><meta charset=utf-8>' \
        '<body style="margin:0;background:#8a8f98;font:600 14px sans-serif;padding:16px;width:1100px">'
    for n, x in [("A Rabe", ra), ("B Feder", None)]:

        def m(c, c2=None):
            return ra(c) if x else fe(c, c2 or c)

        h += (
            f'<h3>{n}</h3><div style="display:flex;gap:16px;align-items:end">'
            + sv(m(G, W), 320, D)
            + sv(m(D), 200, G)
            + sv(m(D, "#B4691A"), 200, W)
            + sv(m(G, W), 64, D)
            + sv(m(G, W), 32, D)
            + sv(m(G, W), 16, D)
            + "</div>"
        )
    open("probe.html", "w").write(h)
