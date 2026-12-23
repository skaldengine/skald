"""Höhle der Laborszene `bild`: ein Gang, der sich nach vorn zur Felswand weitet, und sein Boden.
Aufruf im Projektordner: python art/labor/bild/hoehle.py"""

import os, struct, sys

HIER = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HIER, "..", ".."))
import leise
import numpy as np
import skraw
from rauschen import noise

ZIEL = os.path.join(HIER, "..", "..", "..", "games", "labor")
MUND = np.array([-1.9, 0.0, 33.0])  # Mitte der Öffnung, sie schaut nach −z


def st(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


class Gelaende:
    def __init__(s):
        b = open(os.path.join(ZIEL, "terrain.hgt"), "rb").read()
        s.n, s.start, s.weite = struct.unpack("<Iff", b[4:16])
        s.h = np.frombuffer(b, "<f4", s.n * s.n, 16).reshape(s.n, s.n)  # [z][x]

    def __call__(s, x, z):
        u, v = [np.clip((k - s.start) / s.weite, 0, s.n - 1.001) for k in (x, z)]
        i, j = u.astype(int), v.astype(int)
        u, v = u - i, v - j
        a = s.h[j, i] * (1 - u) + s.h[j, i + 1] * u
        return a * (1 - v) + (s.h[j + 1, i] * (1 - u) + s.h[j + 1, i + 1] * u) * v


def achse(s):
    """Mitte des Gangs nach s Metern: erst gerade, dann ein Bogen nach rechts, damit es hinten dunkel ist"""
    x = MUND[0] + 7.0 * st(7, 24, s) + 0.5 * np.sin(s * 0.45) * st(3, 8, s)
    return np.stack([x, np.zeros_like(s), MUND[2] + s - 2.2 * st(9, 26, s)], -1)


def netz(ns, nt):
    i = np.arange(ns - 1)[:, None] * nt + np.arange(nt - 1)[None]
    i = i.ravel()
    return np.concatenate([np.stack([i, i + 1, i + nt], -1), np.stack([i + 1, i + nt + 1, i + nt], -1)])


def normalen(p, tris):
    n = np.zeros_like(p)
    f = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
    for k in range(3):
        np.add.at(n, tris[:, k], f)
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-9)


def gang(g):
    # Vorn weitet sich der Gang zur Wand: t < 0 läuft auf der Stelle nach außen
    s = np.concatenate([np.linspace(-1, 0, 190)[:-1], np.linspace(0, 27, 520)])
    t = np.linspace(0, 2 * np.pi, 460)
    S, T = np.meshgrid(s, t, indexing="ij")
    vorn = np.clip(-S, 0, 1)
    tief = np.maximum(S, 0)
    m = achse(tief.ravel()).reshape(*S.shape, 3)
    seite, hoch = np.sin(T), np.cos(T)
    weit = 1.95 + 0.5 * np.sin(tief * 0.37 + 1) + 1.1 * st(15, 21, tief)
    ende = np.sqrt(np.clip(1 - np.clip((tief - 22.5) / 4.5, 0, 1) ** 2, 1e-4, 1))
    weit = weit * ende + 15.0 * vorn**1.35
    hoehe = (2.7 + 0.5 * np.sin(tief * 0.52) + 1.5 * st(15, 21, tief)) * ende + 13.0 * vorn**1.35
    p = m.copy()
    # Unten flacher, wie ausgespült
    p[..., 0] += seite * weit
    p[..., 1] = 0.5 + np.where(hoch > 0, hoch * (hoehe - 0.5), hoch * 1.3)
    p[..., 2] -= 1.6 * st(0, 0.35, vorn) * (1 - 0.5 * hoch)
    p[..., 1] += g(m[..., 0], np.maximum(m[..., 2], MUND[2]))
    q = p.reshape(-1, 3)
    tris = netz(*S.shape)
    n = normalen(q, tris)
    # Schichten und Brocken
    lage = q @ np.array([0.18, 1.0, 0.12])
    verzug = noise(q, 0.35, 3, seed=1)
    stufe = lage * 1.7 + 1.4 * verzug
    kante = np.abs(stufe - np.round(stufe)) * 2
    grob = noise(q, 0.42, 3, seed=2)
    block = 1 - np.abs(noise(q, (0.9, 1.5, 0.9), 3, seed=3)) * 2
    fein = noise(q, 3.1, 4, 0.55, seed=4)
    weg = 0.62 * grob + 0.24 * block + 0.16 * (st(0.0, 0.55, kante) - 0.6) + 0.085 * fein
    q = q + n * weg[:, None] * (1 + 0.5 * vorn.ravel()[:, None])
    # Draußen große Vorsprünge statt gleichmäßiger Wellen
    v = st(0.12, 0.5, vorn.ravel())[:, None]
    q = q + n * v * (2.6 * noise(q, 0.11, 3, seed=11) + 1.1 * noise(q, (0.3, 0.12, 0.3), 2, seed=12))[:, None]
    # Der Weg bleibt frei: keine Nase ragt in den Raum, in dem jemand geht
    mm = m.reshape(-1, 3)
    unten = g(q[:, 0], q[:, 2])
    quer, ueber = q[:, 0] - mm[:, 0], q[:, 1] - unten
    drin = (np.abs(quer) < 1.45) & (ueber < 2.6) & (ueber > 0.35) & (S.ravel() > -0.3)
    decke = drin & (hoch.ravel() > 0.75)
    q[decke, 1] = unten[decke] + 2.6 + 0.25 * (ueber[decke] - 2.6)
    wand = drin & ~decke
    q[wand, 0] = mm[wand, 0] + np.sign(seite.ravel()[wand]) * (1.45 + 0.2 * (np.abs(quer[wand]) - 1.45))
    n = normalen(q, tris)
    moos = st(0.25, 0.8, n[:, 1] + 0.5 * noise(q, 1.3, 3, seed=5)) * st(9, -1, S.ravel())
    ritze = np.clip(0.75 + 0.5 * block - 0.35 * (1 - st(0, 0.3, kante)), 0.35, 1)
    farbe = np.stack([ritze, np.zeros_like(moos), 0.5 + 0.5 * noise(q, 0.6, 2, seed=6), moos], -1)
    return skraw.Part("bild_fels", q, n, tris, col=farbe)


def boden(g):
    s = np.linspace(-0.9, 26.5, 460)
    b = np.linspace(-3.7, 3.7, 130)
    S, B = np.meshgrid(s, b, indexing="ij")
    m = achse(S.ravel()).reshape(*S.shape, 3)
    x, z = m[..., 0] + B, m[..., 2]
    q = np.stack([x, np.zeros_like(x), z], -1).reshape(-1, 3)
    h = g(q[:, 0], q[:, 2]) - 0.16 + 0.24 * st(-0.4, 1.8, S.ravel())
    h += 0.07 * noise(q, 0.8, 2, seed=8) + 0.028 * noise(q, 3.7, 3, seed=9)
    h += 0.12 * st(1.1, 2.4, np.abs(B.ravel()))
    q[:, 1] = h
    tris = netz(*S.shape)[:, ::-1]
    n = normalen(q, tris)
    if n[:, 1].mean() < 0:
        tris, n = tris[:, ::-1], -n
    nass = st(-0.1, 0.35, noise(q, 0.55, 2, seed=10) - 0.25 * st(0.5, 1.6, np.abs(B.ravel())))
    farbe = np.stack([st(3.4, 1.4, np.abs(B.ravel())) * 0.4 + 0.6, 0 * nass, 0.5 + 0 * nass, nass], -1)
    return skraw.Part("bild_boden", q, n, tris, col=farbe)


g = Gelaende()
teil = gang(g)
# Innen ist vorn: die Flächen schauen zur Mitte des Gangs
mitte = achse(np.full(1, 12.0))[0] + [0, 1.4, 0]
nah = np.linalg.norm(teil.pos - mitte, axis=1) < 4
if ((mitte - teil.pos[nah]) * teil.nrm[nah]).sum(1).mean() < 0:
    teil.tris, teil.nrm = teil.tris[:, ::-1], -teil.nrm
skraw.write(os.path.join(ZIEL, "models", "bild_hoehle.skraw"), [teil])
skraw.write(os.path.join(ZIEL, "models", "bild_boden.skraw"), [boden(g)])
k = np.linspace(0, np.pi, 17)
l = np.linspace(0, 2 * np.pi, 25)
K, L = np.meshgrid(k, l, indexing="ij")
kugel = np.stack([np.sin(K) * np.cos(L), np.cos(K), np.sin(K) * np.sin(L)], -1).reshape(-1, 3)
for name in ("bild_lampe", "bild_lampe_kalt"):
    lampe = skraw.Part(name, kugel * [0.05, 0.07, 0.05], kugel, netz(17, 25)[:, ::-1])
    skraw.write(os.path.join(ZIEL, "models", name + ".skraw"), [lampe])
for t in (0, 6, 12, 18, 23):
    p = achse(np.array([float(t)]))[0]
    print("Mitte nach %2d m: x %.2f  y %.2f  z %.2f" % (t, p[0], g(p[:1], p[2:])[0], p[2]))
