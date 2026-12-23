"""Seile, Leiter, Balken, Mauer und Haken. python art/labor/klettern/dinge.py"""

import os, sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from form import F
import maserung
from sdf import box, cone, cyl, ev, mesh, noise, smin, st, torus
from skraw import Part, write

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
M = ROOT + "/games/labor/models/"
maserung.HOLZ |= {"klettern_holz", "klettern_stamm"}


def farbe(P, N, f, var=2.0, maske=None, weit=(0.02, 0.07, 0.25)):
    ao = np.ones(len(P), F)
    for R in weit:
        ao *= 0.55 + 0.45 * np.clip(ev(f, P + N * R) / R, 0, 1) ** 0.8
    m = np.zeros(len(P), F) if maske is None else maske
    return np.stack([ao.clip(0.2, 1), 0 * ao, 0.5 + 0.5 * noise(P, var, 3), m], 1)


def seil(name, lang, r, glied, dreh):
    """Gedrehtes Seil aus drei Litzen, hängt von 0 nach unten, eine Kette von Knochen je `glied` Meter"""
    ring, schritt = 15, 0.016
    n = int(round(lang / schritt)) + 1
    y = np.linspace(0, lang, n)
    a = np.arange(ring + 1) / ring * 2 * np.pi
    A, Y = np.meshgrid(a, y)
    w = 3 * (A - Y * 2 * np.pi / dreh)
    # Drei runde Litzen, unten ein Knoten und ein offenes Ende
    R = r * (0.80 + 0.26 * np.abs(np.cos(w / 2)) ** 0.7)
    knoten = np.exp(-(((Y - lang + 0.16) / 0.035) ** 4))
    R = R * (1 + 1.5 * knoten) + 0.3 * r * st(lang - 0.09, lang, Y) * (0.5 + 0.5 * np.sin(A * 5))
    P = np.stack([R * np.cos(A), -Y, R * np.sin(A)], -1).astype(F)
    dA, dY = np.gradient(P, axis=1), np.gradient(P, axis=0)
    N = np.cross(dA, dY)
    N *= np.sign((N * P * [1, 0, 1]).sum(-1, keepdims=True).mean())
    N /= np.linalg.norm(N, axis=-1)[..., None] + 1e-9
    m = ring + 1
    g = (np.arange(n - 1)[:, None] * m + np.arange(ring)[None]).ravel()
    T = np.concatenate([np.stack([g, g + 1, g + m], 1), np.stack([g + 1, g + m + 1, g + m], 1)])
    p, q = P.reshape(-1, 3), N.reshape(-1, 3)
    if (np.cross(p[T[:, 1]] - p[T[:, 0]], p[T[:, 2]] - p[T[:, 0]]) * q[T[:, 0]]).sum() < 0:
        T = T[:, ::-1]
    ao = 0.45 + 0.55 * np.abs(np.cos(w / 2))
    C = np.stack([ao, 0 * ao, 0.5 + 0.4 * np.sin(Y * 5 + A), 0.5 * knoten], -1).reshape(-1, 4)
    uv = np.stack([A / (2 * np.pi) * 3, Y / (6 * r)], -1).reshape(-1, 2)
    k = int(round(lang / glied)) + 1
    bones = [
        dict(name=f"spine_{i:02d}", parent=i - 1, pos=[0, 0 if i == 0 else -lang / (k - 1), 0], rot=[0, 0, 0, 1])
        for i in range(k)
    ]
    x = (Y / lang * (k - 1)).ravel()
    i = np.clip(np.floor(x), 0, k - 2)
    f = st(0, 1, (x - i).astype(F))
    J = np.stack([i, i + 1, 0 * i, 0 * i], 1)
    W = np.stack([1 - f, f, 0 * f, 0 * f], 1)
    write(M + name + ".skraw", [Part("klettern_seil", p, q, T, uv, C, J, W)], bones)


def leiter(hoch=4.6, breit=0.46, schritt=0.28, erste=0.30, ziel=M + "klettern_leiter"):
    """Zwei gewachsene Stangen, Sprossen darin verkeilt und mit Schnur umwickelt. Rücken an der Wand (z +)"""
    n = int((hoch - 0.25 - erste) / schritt) + 1
    ys = [erste + schritt * i for i in range(n)]
    b = breit / 2 + 0.035

    def holz(p):
        q = p + 0.012 * np.stack([noise(p, (0, 0.7, 0), 2, 0.5, s) for s in (1, 2, 3)], 1)
        d = cone(q, (-b, -0.25, 0), (-b, hoch, 0), 0.043, 0.036)
        d = np.minimum(d, cone(q, (b, -0.25, 0), (b, hoch, 0), 0.041, 0.037))
        for k, y in enumerate(ys):
            s = 0.006 * np.sin(k * 5.1)
            q = p + 0.004 * noise(p, 3, 2, 0.5, 11 + k)[:, None]
            e = cyl(q, (-b - 0.07, y + s, 0), (b + 0.07, y - s, 0), 0.019, 0.004)
            d = np.minimum(d, e)
        d = d + 0.0025 * noise(p, (26, 1.6, 26), 2, 0.5, 7)
        return d

    def schnur(p):
        d = np.full(len(p), 9, F)
        for k, y in enumerate(ys):
            nah = np.abs(p[:, 1] - y) < 0.09
            if not nah.any():
                continue
            for x in (-b, b):
                for w in (-1, 1):
                    q = p[nah] - np.array([x, y, 0], F)
                    v = q[:, 1] * 0.75 + w * q[:, 0] * 0.66
                    r = np.hypot(np.hypot(q[:, 0], q[:, 2]) - 0.046, np.clip(np.abs(v) - 0.012, 0, 1)) - 0.0065
                    d[nah] = np.minimum(d[nah], r)
        return d

    teile = []
    for mat, f, h in (("klettern_holz", holz, 0.011), ("klettern_schnur", schnur, 0.0055)):
        P, N, T = mesh(f, (-b - 0.12, -0.3, -0.09), (b + 0.12, hoch + 0.08, 0.09), h, B=8, grow=2.4)
        g = lambda p: np.minimum(holz(p), schnur(p))
        teile.append(Part(mat, P, N, T, None, farbe(P, N, g, 3.0)))
    write(ziel + ".skraw", teile)


def balken(lang=8.4, r=0.17):
    """Umgestürzter, entrindeter Stamm entlang x, Oberkante auf y = 0"""

    def f(p):
        t = p[:, 0] / lang + 0.5
        rad = r * (1.12 - 0.22 * t)
        y = p[:, 1] + rad + 0.03 * np.sin(p[:, 0] * 0.9) * np.sin(np.pi * t)
        z = p[:, 2] + 0.06 * np.sin(p[:, 0] * 0.7 + 1)
        a = np.arctan2(z, y)
        d = np.hypot(y, z) - rad
        q = np.stack([p[:, 0] * 0.6, np.cos(a) * 1.4, np.sin(a) * 1.4], 1)
        d = d + 0.010 * noise(q, (1.2, 5, 5), 3, 0.5, 3) + 0.006 * np.abs(noise(q, (0.8, 14, 14), 2, 0.5, 4))
        # Aststummel und oben etwas abgetreten
        for x, w in ((-2.6, 1.9), (-0.7, -2.0), (1.5, 2.4), (3.0, -1.5)):
            c = np.array([x, -r, 0], F)
            v = np.array([0.35, np.cos(w), np.sin(w)], F)
            d = smin(d, cone(p, c, c + v * (r + 0.13), 0.055, 0.035), 0.05)
        d = np.maximum(d, (p[:, 1] - 0.0) * 0.9)
        return np.maximum(d, np.abs(p[:, 0]) - lang / 2 + 0.05 * noise(p, 6, 2))

    P, N, T = mesh(f, (-lang / 2 - 0.1, -0.7, -0.5), (lang / 2 + 0.1, 0.1, 0.5), 0.022, B=10, grow=2.4)
    moos = st(0.2, 0.9, N[:, 1]) * st(-0.1, 0.4, noise(P, 1.3, 4, 0.55, 9)) * st(0.05, 0.12, np.abs(P[:, 2]) + 0.05)
    write(M + "klettern_balken.skraw", [Part("klettern_stamm", P, N, T, None, farbe(P, N, f, 1.0, moos))])


def mauer(breit=5.2, hoch=0.90, dick=0.46):
    """Rest einer Mauer aus behauenen Steinen, die Deckplatten liegen genau auf `hoch`"""
    R = np.random.RandomState(5)
    steine = []
    y = -0.35
    for h in (0.27, 0.25, 0.24, 0.27, 0.22):
        x = -breit / 2 - R.uniform(0, 0.3)
        while x < breit / 2:
            w = R.uniform(0.34, 0.72)
            oben = y + h > hoch - 0.02
            steine.append((x + w / 2, y + h / 2, w / 2 - 0.008, h / 2 - (0.0 if oben else 0.006), R.randint(1 << 30)))
            x += w
        y += h

    def f(p):
        d = np.full(len(p), 9, F)
        w = 0.012 * noise(p, 4, 3, 0.55, 3) + 0.03 * np.clip(noise(p, 2.1, 2, 0.5, 4) - 0.35, 0, 1)
        for x, y, a, b, k in steine:
            nah = (np.abs(p[:, 0] - x) < a + 0.25) & (np.abs(p[:, 1] - y) < b + 0.25)
            if not nah.any():
                continue
            r = np.random.RandomState(k)
            q = p[nah] - np.array([x, y, r.uniform(-0.02, 0.02)], F)
            t = r.uniform(-0.03, 0.03)
            q = np.stack([q[:, 0] + t * q[:, 2], q[:, 1], q[:, 2] - t * q[:, 0]], 1)
            tief = dick / 2 + (0.03 if y + b > hoch - 0.03 else r.uniform(-0.03, 0.0))
            rauh = w[nah] * (0.35 if y + b > hoch - 0.03 else 1)
            d[nah] = np.minimum(d[nah], box(q, (0, 0, 0), (a, b, tief), 0.028) + rauh)
        return d

    P, N, T = mesh(f, (-breit / 2 - 0.5, -0.4, -0.45), (breit / 2 + 0.7, hoch + 0.1, 0.45), 0.022, B=10, grow=2.4)
    moos = st(0.3, 0.9, N[:, 1]) * st(-0.2, 0.3, noise(P, 1.6, 4, 0.55, 9))
    moos = moos + 0.6 * st(0.25, -0.2, P[:, 1]) * st(-0.2, 0.4, noise(P, 2, 3))
    C = farbe(P, N, f, 1.5, moos.clip(0, 1))
    for t in range(2):
        k = P[T].mean(1)[:, 0] < 0
        k = k if t == 0 else ~k
        v, i = np.unique(T[k], return_inverse=True)
        write(M + f"klettern_mauer{t}.skraw", [Part("klettern_mauer", P[v], N[v], i.reshape(-1, 3), None, C[v])])


def haken():
    """Geschmiedeter Ring an einem Bolzen, der Ring liegt am Ursprung"""
    from sdf import rot

    def f(p):
        d = torus(p, (0, 0.06, 0), 0.062, 0.013, rot("x", 90))
        d = smin(d, cyl(p, (0, 0.11, 0), (0, 0.42, 0), 0.017, 0.003), 0.012)
        d = np.minimum(d, cyl(p, (0, 0.17, 0), (0, 0.19, 0), 0.06, 0.006))
        return d + 0.0022 * noise(p, 40, 3)

    P, N, T = mesh(f, (-0.1, -0.05, -0.1), (0.1, 0.45, 0.1), 0.0055, B=8, grow=2.4)
    write(M + "klettern_haken.skraw", [Part("klettern_eisen", P, N, T, None, farbe(P, N, f, 9.0, None, (0.01, 0.03)))])


if __name__ == "__main__":
    os.makedirs(M, exist_ok=True)
    seil("klettern_seil", 7.4, 0.021, 0.2, 0.17)
    seil("klettern_leine", 13.0, 0.013, 0.25, 0.11)
    haken()
    balken()
    mauer()
    leiter()
    # Für den Aufstieg in der Klamm
    leiter(hoch=6.5, ziel=ROOT + "/games/klamm/models/klettern_leiter")
