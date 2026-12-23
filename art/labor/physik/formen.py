"""Grundkörper für den Abrisshof: Steine, Balken, Gedrehtes, Ringe und Tuch. Alles geschlossene Netze in Metern,
y nach oben, damit die Engine sie zerbrechen kann."""

import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
import numpy as np

from maserung import oct
from rauschen import noise
from skraw import Part

EISEN, HOLZ, SEIL = "physik_eisen", "physik_holz", "physik_seil"


def normalen(p, t):
    n = np.zeros_like(p)
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    for k in range(3):
        np.add.at(n, t[:, k], f)
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-12)


def drehen(p, grad=(0, 0, 0)):
    """Drehung um y, x, z wie in den Szenen"""
    y, x, z = np.radians(grad)
    c, s = np.cos, np.sin
    ry = np.array([[c(y), 0, s(y)], [0, 1, 0], [-s(y), 0, c(y)]])
    rx = np.array([[1, 0, 0], [0, c(x), -s(x)], [0, s(x), c(x)]])
    rz = np.array([[c(z), -s(z), 0], [s(z), c(z), 0], [0, 0, 1]])
    return p @ (ry @ rx @ rz).T


def wuerfel(n):
    """Würfel −1..1 aus n×n Feldern je Seite, an den Kanten verschweißt"""
    g = np.linspace(-1, 1, n + 1)
    a, b = np.meshgrid(g, g, indexing="ij")
    a, b = a.ravel(), b.ravel()
    P, T, o = [], [], 0
    i = np.arange(n)
    q = (i[:, None] * (n + 1) + i).ravel()
    for ax in range(3):
        for s in (-1, 1):
            p = np.zeros((len(a), 3))
            p[:, ax], p[:, (ax + 1) % 3], p[:, (ax + 2) % 3] = s, a, b
            v = np.stack([q, q + n + 1, q + n + 2, q, q + n + 2, q + 1], 1).reshape(-1, 3)
            T.append((v if s > 0 else v[:, ::-1]) + o)
            P.append(p)
            o += len(p)
    p, inv = np.unique(np.round(np.concatenate(P), 7), axis=0, return_inverse=True)
    return p, inv.ravel()[np.concatenate(T)]


def kasten(half, rund, n, seed=0, rau=0.0, macken=0.0, welle=0.0):
    """Quader mit runden Kanten, `rau` = feines Relief, `macken` = Abplatzer an Kanten, `welle` = schiefe Flächen"""
    half = np.asarray(half, float)
    p, t = wuerfel(n)
    # Zu den Kanten hin dichter, dort sitzt die Rundung
    p = np.sign(p) * (1 - (1 - np.abs(p)) ** 1.5)
    p = p * half
    kern = np.clip(p, -(half - rund), half - rund)
    d = p - kern
    l = np.linalg.norm(d, axis=1)[:, None].clip(1e-9)
    p = kern + d / l * np.minimum(l, rund)
    kante = np.sort(np.abs(p) / half, axis=1)[:, 1]
    nrm = normalen(p, t)
    s = np.random.RandomState(seed).uniform(-40, 40, 3)
    if welle:
        p = p + nrm * (noise(p + s, 1.6 / half.max(), 2)[:, None] * welle)
    if macken:
        m = noise(p * 1.0 + s * 1.7, 3.2 / half.mean() ** 0.5, 3)
        p = p - nrm * (np.clip(m - 0.05, 0, 1) * np.clip((kante - 0.72) / 0.28, 0, 1) * macken)[:, None]
    if rau:
        p = p + nrm * (noise(p + s * 0.6, 14, 4, 0.55)[:, None] * rau)
    return p, t, kante


def teil(mat, p, t, kante=None, uv=None, ton=0.5, maske=0.0):
    """Fertiges Stück mit Farbe: AO, Schnee, Ton, Maske"""
    n = len(p)
    c = np.zeros((n, 4))
    c[:, 0] = 1.0
    c[:, 2] = ton
    c[:, 3] = maske
    return Part(mat, p, normalen(p, t), t, uv, c)


def stein(half, seed, mat="physik_stein", fein=9):
    r = np.random.RandomState(seed)
    half = np.asarray(half, float)
    k = min(half)
    p, t, e = kasten(half, k * 0.22, fein, seed, 0.006, k * 0.30, k * 0.10)
    moos = np.clip(noise(p + seed * 0.37, 2.1, 3) * 1.6 - 0.35, 0, 1)
    return teil(mat, p, t, e, None, r.uniform(0.25, 0.75), moos)


def faser(p, achse):
    a = np.abs(np.asarray(achse, float))
    a = np.round(a, 6)
    return np.repeat((oct(a[None] / np.linalg.norm(a)) + 3), len(p), 0)


def balken(a, b, breit, hoch, seed, mat="physik_holz", fein=7, dreh=0.0):
    """Balken von a nach b mit Maserung längs, gehobelt von Hand"""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b - a
    l = np.linalg.norm(d)
    r = np.random.RandomState(seed)
    p, t, _ = kasten((breit / 2, hoch / 2, l / 2), min(breit, hoch) * 0.10, fein, seed)
    s = r.uniform(-30, 30, 3)
    # Längs langsam, quer schnell: Riefen und Kernrisse laufen mit der Faser
    nrm = normalen(p, t)
    riefe = noise(p * [1, 1, 0.09] + s, 38, 3)
    bogen = noise(p * [0, 0, 1] + s, 0.8, 1)
    p = p + nrm * (riefe * 0.0035)[:, None]
    p[:, 0] += bogen * breit * 0.10
    z = d / l
    x = np.cross([0, 1, 0] if abs(z[1]) < 0.9 else [1, 0, 0], z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    c, si = np.cos(np.radians(dreh)), np.sin(np.radians(dreh))
    m = np.stack([x * c + y * si, y * c - x * si, z])
    p = p @ m + (a + b) / 2
    return teil(mat, p, t, None, faser(p, z), r.uniform(0.3, 0.7), np.clip(riefe, 0, 1))


def stab(a, b, dick, seed, mat="physik_holz", rund=16, lang=14, spitz=1.0):
    """Rundes Holz oder Eisen von a nach b"""
    a, b = np.asarray(a, float), np.asarray(b, float)
    l = np.linalg.norm(b - a)
    w = np.linspace(0, 1, lang + 1)
    prof = np.stack([dick * (1 + (spitz - 1) * w), w * l], 1)
    prof = np.concatenate([[[0, 0]], prof, [[0, l]]])
    p, t = gedreht(prof, rund)
    s = np.random.RandomState(seed).uniform(-30, 30, 3)
    f = np.hypot(p[:, 0], p[:, 2]) > dick * 0.2
    p = p + normalen(p, t) * (noise(p * [1, 0.12, 1] + s, 26, 3) * dick * 0.10 * f)[:, None]
    z = (b - a) / l
    x = np.cross(z, [0, 0, 1] if abs(z[2]) < 0.9 else [1, 0, 0])
    x /= np.linalg.norm(x)
    p = p @ np.stack([x, z, np.cross(x, z)]) + a
    return teil(mat, p, t, None, faser(p, z), 0.3 + 0.4 * (seed * 0.37 % 1))


def gedreht(prof, n):
    """Drehkörper um y aus (Radius, Höhe). Enden mit Radius 0 werden Spitzen"""
    prof = np.asarray(prof, float)
    w = np.arange(n) / n * 2 * np.pi
    P, ring = [], []
    for r, y in prof:
        if r < 1e-6:
            ring.append(np.full(n, len(P)))
            P.append([0, y, 0])
        else:
            ring.append(np.arange(n) + len(P))
            P += [[r * np.cos(a), y, r * np.sin(a)] for a in w]
    T = []
    j = np.arange(n)
    k = (j + 1) % n
    for a, b in zip(ring[:-1], ring[1:]):
        T += [np.stack([a[j], b[j], b[k]], 1), np.stack([a[j], b[k], a[k]], 1)]
    t = np.concatenate(T)
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]
    return np.array(P), t


def glatt(punkte, je=6):
    """Weiche Kurve durch Punkte (Catmull-Rom)"""
    q = np.asarray(punkte, float)
    q = np.concatenate([[2 * q[0] - q[1]], q, [2 * q[-1] - q[-2]]])
    o = []
    for i in range(1, len(q) - 2):
        for u in np.arange(je) / je:
            a, b, c, d = q[i - 1 : i + 3]
            o.append(0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u**2 + (3 * b - a - 3 * c + d) * u**3))
    return np.array(o + [q[-2]])


def schlauch(weg, dick, n=12, zu=True, mat="physik_eisen", ton=0.5):
    """Rohr entlang eines Wegs, `zu` = Ring"""
    w = np.asarray(weg, float)
    m = len(w)
    d = np.roll(w, -1, 0) - np.roll(w, 1, 0) if zu else np.gradient(w, axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    q = np.eye(3)[np.abs(d).max(0).argmin()]  # die Achse, in die der Weg nie läuft
    x = np.cross(d, q)
    x /= np.linalg.norm(x, axis=1)[:, None]
    y = np.cross(d, x)
    a = np.arange(n) / n * 2 * np.pi
    dick = np.broadcast_to(dick, (m,))
    p = (
        w[:, None] + dick[:, None, None] * (x[:, None] * np.cos(a)[:, None] + y[:, None] * np.sin(a)[:, None])
    ).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(m if zu else m - 1), np.arange(n), indexing="ij")
    i, j = i.ravel(), j.ravel()
    i2, j2 = (i + 1) % m, (j + 1) % n
    t = np.concatenate(
        [np.stack([i * n + j, i2 * n + j2, i2 * n + j], 1), np.stack([i * n + j, i * n + j2, i2 * n + j2], 1)]
    )
    if not zu:
        p = np.concatenate([p, w[[0, -1]]])
        k = np.arange(n)
        e = (m - 1) * n
        t = np.concatenate(
            [
                t,
                np.stack([np.full(n, m * n), (k + 1) % n, k], 1),
                np.stack([np.full(n, m * n + 1), e + k, e + (k + 1) % n], 1),
            ]
        )
    if volumen(p, t) < 0:
        t = t[:, ::-1]
    return teil(mat, p, t, None, None, ton)


def volumen(p, t):
    return np.einsum("ij,ij->", p[t[:, 0]], np.cross(p[t[:, 1]], p[t[:, 2]])) / 6


def tuch(lage, nu, nv, mat, saum=None, muster=None):
    """Einlagiges Tuch: `lage(u, v)` gibt Orte (N,3) für u, v in 0..1. `saum(u, v)` < 0 = weggeschnitten"""
    u, v = np.meshgrid(np.linspace(0, 1, nu + 1), np.linspace(0, 1, nv + 1), indexing="ij")
    u, v = u.ravel(), v.ravel()
    p = lage(u, v)
    i, j = np.meshgrid(np.arange(nu), np.arange(nv), indexing="ij")
    q = (i * (nv + 1) + j).ravel()
    t = np.concatenate([np.stack([q, q + nv + 1, q + nv + 2], 1), np.stack([q, q + nv + 2, q + 1], 1)])
    if saum is not None:
        ok = saum(u, v) >= 0
        t = t[ok[t].all(1)]
        used = np.unique(t)
        neu = np.full(len(p), -1)
        neu[used] = np.arange(len(used))
        p, u, v, t = p[used], u[used], v[used], neu[t]
    c = np.zeros((len(p), 4))
    c[:, 0], c[:, 2] = 1.0, 0.5
    if muster is not None:
        c[:, 3] = muster(u, v)
    return Part(mat, p, normalen(p, t), t, None, c)


def rueck(teile, grad=(0, 0, 0), weg=(0, 0, 0)):
    """Teile drehen und versetzen. Maserung stimmt nur bei Vierteldrehungen"""
    for q in teile:
        q.pos = (drehen(q.pos, grad) + np.asarray(weg, float)).astype(np.float32)
        q.nrm = drehen(q.nrm, grad).astype(np.float32)
    return teile
