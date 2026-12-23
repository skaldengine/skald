"""Himmelsschlange: ein langes Flossentier, das durch die Wolken schwimmt. Zeigt freie Wesen ohne Boden: Knochenkette
für den Leib, Flossen zum Schlagen, Barteln und Schwanzschleier, die von selbst nachwehen.
python art/labor/himmel/schlange.py -> games/labor/models/himmel_schlange.skraw     Haut: schlange_haut.py"""

import numpy as np
from schlange_form import AUGE_S, AUGE_W, GLIED, GLIEDER, KIEFER, NACKEN, ROOT, flaeche, lage, maul, oben, ss, unten
from skraw import Part, write

F = np.float32
PI = np.pi
KNOCHEN, NR = [], {}


def knochen(name, eltern, ort):
    """ort in Metern im Modell. Alle Knochen stehen unverdreht"""
    e = NR.get(eltern, -1)
    ab = np.array(ort, float)
    NR[name] = len(KNOCHEN)
    KNOCHEN.append(dict(name=name, parent=e, ort=ab))


def skelett():
    for i in range(GLIEDER):
        knochen(f"spine_{i:02}", f"spine_{i - 1:02}", (0, 0, i * GLIED))
    knochen("head", "spine_00", (0, 0, -0.1))
    knochen("jaw", "head", (0, -0.18, KIEFER - NACKEN))
    for s, x in (("l", -1), ("r", 1)):
        for k, a in enumerate((0.8, 3.4, 6.0)):
            knochen(f"fin_{s}_{k}", f"fin_{s}_{k - 1}" if k else "spine_04", (x * a, -0.15, 3.6 + 0.9 * k))
        for k, a in enumerate((0.7, 2.2)):
            knochen(f"keel_{s}_{k}", f"keel_{s}_{k - 1}" if k else "spine_27", (x * a, -0.25, 23.2 + 0.7 * k))
        for k in range(8):
            knochen(f"whisker_{s}_{k}", f"whisker_{s}_{k - 1}" if k else "head", bartel(x, k / 8))
    for k in range(5):
        knochen(f"plume_{k}", f"plume_{k - 1}" if k else f"spine_{GLIEDER - 1}", (0, 0, 39.7 + 1.5 * k))
    raus = []
    for b in KNOCHEN:
        rel = b["ort"] - (KNOCHEN[b["parent"]]["ort"] if b["parent"] >= 0 else 0)
        raus.append(dict(name=b["name"], parent=b["parent"], pos=[float(q) for q in rel], rot=[0.0, 0.0, 0.0, 1.0]))
    return raus


def bartel(x, t):
    """Weg einer Bartel vom Maul nach hinten, t 0..1"""
    t = np.asarray(t, float)
    aus = 0.50 + 1.5 * np.sin(np.minimum(t * 1.5, PI / 2)) - 0.5 * t
    return np.stack([x * aus, -0.16 - 0.9 * t**1.4, 0.55 - NACKEN + 7.5 * t**1.15], -1)


def netz(P):
    """Gitter -> Ecken, Normalen, Dreiecke"""
    nu, nv = P.shape[:2]
    i = np.arange(nu * nv).reshape(nu, nv)
    a, b, c, d = i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    p = P.reshape(-1, 3)
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    n = np.zeros_like(p)
    for k in range(3):
        np.add.at(n, t[:, k], f)
    return p, n, t


def kette(z, namen, orte):
    """Zwei Knochen je Ecke, in der Mitte eines Glieds ganz bei ihm"""
    k = np.interp(z, orte, np.arange(len(orte))) - 0.5
    i = np.clip(np.floor(k), 0, len(orte) - 1).astype(int)
    f = np.clip(k - i, 0, 1) * (i < len(orte) - 1)
    nr = np.array([NR[n] for n in namen])
    j = np.zeros((len(z), 4), np.uint8)
    w = np.zeros((len(z), 4), F)
    j[:, 0], j[:, 1] = nr[i], nr[np.minimum(i + 1, len(orte) - 1)]
    w[:, 0], w[:, 1] = 1 - f, f
    return j, w


def ruecken(z):
    return kette(z, [f"spine_{i:02}" for i in range(GLIEDER)], np.arange(GLIEDER) * GLIED)


def farbe(n, ao, wind=0.0):
    return np.stack([np.broadcast_to(ao, n), np.zeros(n), np.full(n, 0.5), np.full(n, wind)], 1)


def leib():
    t = np.linspace(0, 1, 1000)
    s = np.maximum(lage(t), 0.0006)
    w = np.linspace(-PI, PI, 129)
    S, W = np.meshgrid(s, w, indexing="ij")
    P = flaeche(S, W)
    P[..., 2] -= NACKEN
    p, n, tr = netz(P)
    # Die Naht am Bauch: beide Ränder bekommen dieselbe Normale
    N = n.reshape(P.shape)
    N[:, 0] = N[:, -1] = N[:, 0] + N[:, -1]
    n = N.reshape(-1, 3)
    if (n[:, 1] * p[:, 1]).sum() < 0:
        n, tr = -n, tr[:, ::-1]
    uv = np.stack(np.broadcast_arrays((W / (2 * PI) + 0.5), t[:, None]), -1).reshape(-1, 2)
    j, g = ruecken(p[:, 2])
    z = p[:, 2] + NACKEN
    kopf = ss(3.5, 2.7, z)
    kinn = ss(-0.02, 0.05, np.abs(W).ravel() - maul(z)) * ss(KIEFER, KIEFER - 0.5, z)
    g[:, :2] *= (1 - kopf)[:, None]
    j[:, 2], j[:, 3] = NR["head"], NR["jaw"]
    g[:, 2], g[:, 3] = kopf * (1 - kinn), kopf * kinn
    return Part("himmel_schlange", p, n, tr, uv, farbe(len(p), 1.0), j, g)


def flosse(wurzel, rand, strahlen, gewichte, bauch=0.0, nb=24, je=6, bild=8):
    """Haut zwischen Strahlen. wurzel(a), rand(a): Linien, a 0..1 von vorn nach hinten. bauch wölbt sie nach oben"""
    a = np.linspace(0, 1, strahlen * je + 1)
    b = np.linspace(0, 1, nb)
    R, M = wurzel(a), rand(a)
    falte = np.abs(np.sin(PI * strahlen * a))
    M = R + (M - R) * (1 - 0.07 * falte)[:, None]
    B = b[None, :, None]
    P = R[:, None] + (M - R)[:, None] * B
    quer = np.gradient(R, axis=0)
    hoch = np.cross(quer, M - R)
    hoch /= np.linalg.norm(hoch, axis=1)[:, None].clip(1e-6)
    P = P + hoch[:, None] * (bauch * np.sin(PI * B * 0.9) + 0.05 * (falte - 0.5)[:, None, None] * ss(0, 0.3, B))
    p, n, t = netz(P)
    A, C = np.meshgrid(a, b, indexing="ij")
    uv = np.stack([C, A * strahlen / bild], -1).reshape(-1, 2)
    j, g = gewichte(p, C.ravel())
    return Part("himmel_flosse", p, n, t, uv, farbe(len(p), 0.55 + 0.45 * ss(0, 0.16, C.ravel())), j, g)


def bezier(a, *q):
    q = [np.array(x, float) for x in q]
    a = a[:, None]
    return (1 - a) ** 2 * q[0] + 2 * a * (1 - a) * q[1] + a * a * q[2]


def an_seite(s, w):
    """Linie auf der Haut, etwas unter ihr"""
    p = flaeche(s, np.full_like(s, w)) * np.array([0.94, 0.94, 1])
    p[:, 2] -= NACKEN
    return p


def seitlich(name, x, orte, glied):
    """Gewichte einer Flosse: am Leib das Rückgrat, dann die eigene Kette nach außen"""

    def g(p, b):
        j, w = ruecken(p[:, 2] * 0 + glied * GLIED + 0.4)
        k, v = kette(np.abs(p[:, 0]), [f"{name}_{i}" for i in range(len(orte))], orte)
        an = ss(0, 0.14, b)[:, None]
        j[:, 2:], w[:, 2:] = k[:, :2], v[:, :2] * an
        w[:, :2] *= 1 - an
        return j, w

    return g


def flossen():
    teile = []
    for s, x in (("l", -1), ("r", 1)):
        v = lambda *q, x=x: (x * q[0], q[1], q[2])
        w = x * np.radians(97)
        teile.append(
            flosse(
                lambda a, w=w: an_seite(6.2 + 3.5 * a, w),
                lambda a, v=v: bezier(a, v(10.2, 0.6, 9.6), v(5.6, 0.1, 7.2), v(2.1, -0.25, 10.4)),
                22,
                seitlich(f"fin_{s}", x, [0.8, 3.4, 6.0], 4),
                bauch=-x * 0.45,
                nb=40,
            )
        )
        teile.append(
            flosse(
                lambda a, w=w: an_seite(26.0 + 1.9 * a, w),
                lambda a, v=v: bezier(a, v(3.9, 0.0, 26.0), v(2.4, -0.2, 25.2), v(1.0, -0.3, 26.6)),
                12,
                seitlich(f"keel_{s}", x, [0.7, 2.2], 27),
                bauch=-x * 0.2,
            )
        )

    def kamm(a):
        s = 3.7 + 36.0 * a
        h = (0.6 + 1.5 * ss(3.5, 10, s)) * ss(3.6, 4.6, s) * (1 - 0.55 * ss(20, 39, s)) * (1 + 0.10 * np.sin(s * 1.3))
        return an_seite(s, 0.0) + np.stack([0 * h, h, 0.55 * h], -1)

    teile.append(flosse(lambda a: an_seite(3.7 + 36.0 * a, 0.0), kamm, 72, lambda p, b: ruecken(p[:, 2]), nb=14))

    # Schwanzschleier: oben und unten eine lange Fahne
    def schwanz(a):
        s = 39.8 + 3.0 * (1 - np.abs(2 * a - 1))
        p = an_seite(s, 0.0)
        p[:, 1] = np.where(a < 0.5, oben(s), -unten(s)) * 0.9
        return p

    def fahne(a):
        o = bezier(np.clip(a * 2, 0, 1), (0, 4.6, 47.4), (0, 1.3, 41.8), (0, 0.1, 42.3))
        u = bezier(np.clip(a * 2 - 1, 0, 1), (0, 0.1, 42.3), (0, -1.1, 41.8), (0, -3.6, 45.8))
        return np.where((a < 0.5)[:, None], o, u)

    orte = [39.7 + 1.5 * k for k in range(5)]
    teile.append(
        flosse(schwanz, fahne, 30, lambda p, b: kette(p[:, 2], [f"plume_{k}" for k in range(5)], orte), nb=30)
    )
    return teile


def rohr(weg, r, namen, orte):
    n, m = len(weg), 10
    d = np.gradient(weg, axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    q = np.cross(d, (0, 1, 0))
    q /= np.linalg.norm(q, axis=1)[:, None]
    h = np.cross(q, d)
    a = np.linspace(0, 2 * PI, m + 1)
    ring = q[:, None] * np.cos(a)[None, :, None] + h[:, None] * np.sin(a)[None, :, None]
    P = weg[:, None] + ring * r[:, None, None]
    p, nn, t = netz(P)
    if (nn * (P - weg[:, None]).reshape(-1, 3)).sum() < 0:
        nn, t = -nn, t[:, ::-1]
    uv = np.stack(np.broadcast_arrays(0.5 + 0.02 * np.cos(a)[None], np.linspace(0.12, 0.2, n)[:, None]), -1)
    j, w = kette(np.repeat(np.linspace(0, 1, n), m + 1), namen, orte)
    return Part("himmel_schlange", p, nn, t, uv.reshape(-1, 2), farbe(len(p), 1.0), j, w)


def auge(x):
    p = flaeche(np.array([AUGE_S]), np.array([x * AUGE_W]))[0] * np.array([0.90, 0.95, 1])
    p[2] -= NACKEN
    u, v = np.meshgrid(np.linspace(0, PI, 25), np.linspace(0, 2 * PI, 37), indexing="ij")
    # Pol nach außen, leicht nach vorn: dort sitzt die Pupille, uv = Scheibe
    blick = np.array([x * 0.93, 0.18, -0.32])
    blick /= np.linalg.norm(blick)
    q = np.cross(blick, (0, 1, 0))
    q /= np.linalg.norm(q)
    h = np.cross(q, blick)
    k = np.sin(u)[..., None] * (np.cos(v)[..., None] * q + np.sin(v)[..., None] * h) + np.cos(u)[..., None] * blick
    P, n, t = netz(p + 0.165 * k)
    if (n * k.reshape(-1, 3)).sum() < 0:
        t = t[:, ::-1]
    uv = np.stack([0.5 + u / PI * 0.5 * np.cos(v), 0.5 - u / PI * 0.5 * np.sin(v)], -1).reshape(-1, 2)
    j = np.zeros((len(P), 4), np.uint8)
    j[:, 0] = NR["head"]
    return Part("himmel_auge", P, k.reshape(-1, 3), t, uv, farbe(len(P), 1.0), j)


if __name__ == "__main__":
    knochenliste = skelett()
    teile = [leib(), *flossen()]
    t = np.linspace(0, 1, 60)
    for s, x in (("l", -1), ("r", 1)):
        namen = [f"whisker_{s}_{k}" for k in range(8)]
        teile.append(rohr(bartel(x, t), 0.042 * (1 - t) ** 0.7 + 0.006, namen, np.arange(8) / 8))
        teile.append(auge(x))
    write(f"{ROOT}/games/labor/models/himmel_schlange.skraw", teile, knochenliste)
