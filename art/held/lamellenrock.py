"""Lamellen um Bauch und Hüfte"""

import numpy as np

from held_form import Form
from held_ruestung import PROF
from sdf import F, V
from .knochen import fest, glatt_w, rock_w, schoss
from .platten import lamellen
from .schnur import band
from .stueck import gussteil
from .verzeichnis import baue


def ring_auf(f, y, off, n=720):
    """Umfang einer Fläche f(th, y, off) nach Bogenlänge: Funktion Länge → Winkel, Gesamtlänge"""
    th = np.linspace(0, 2 * np.pi, n + 1)
    P = f(th, y, off)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    return (lambda s: np.interp(np.asarray(s) % L[-1], L, th)), L[-1]


def reihe(f, y, off, s, B, H, seed, w, neig=0.10, **k):
    """Lamellen an den Bogenlängen s einer Fläche; neig kippt den unteren Rand über die nächste Reihe"""
    th = ring_auf(f, y, off)[0](s)
    e = 0.01
    P = f(th, np.full(len(th), y), off + 0.0016 * (np.arange(len(th)) % 2))
    X_ = f(th + e, np.full(len(th), y), off) - f(th - e, np.full(len(th), y), off)
    X_ /= np.linalg.norm(X_, axis=1)[:, None]
    Y = f(th, np.full(len(th), y + 0.01), off) - f(th, np.full(len(th), y - 0.01), off)
    Y /= np.linalg.norm(Y, axis=1)[:, None]
    Z = np.cross(X_, Y)
    aus = P * V(1, 0, 1)
    m = (Z * aus).sum(1) < 0
    X_[m] *= -1
    Z[m] *= -1
    c_, s_ = np.cos(neig), np.sin(neig)
    Y = Y * c_ - Z * s_
    return lamellen(P.astype(F), X_, Y, B, H, 0.16, seed, w=w, **k)


def bauch_f(th, y, off):
    y = np.broadcast_to(y, np.shape(th))
    p = np.array(PROF)
    a, b, z = [np.interp(y, p[:, 0], p[:, k]) + (off if k < 3 else 0) for k in (1, 2, 3)]
    s, c_ = np.sin(th), np.cos(th)
    k = (np.abs(s) ** 2.3 + np.abs(c_) ** 2.3) ** (-1 / 2.3)
    return np.stack([s * k * a, y, -c_ * k * b + z], -1)


@baue
def lamellen_():
    out = []
    w = glatt_w(["hips", "spine", "chest"], 0.06)
    for i in range(5):
        y = 1.158 - 0.0305 * i
        off = (0.0135, 0.0205, 0.0235, 0.0250, 0.0260)[i]
        L = ring_auf(bauch_f, y, off)[1]
        n = int(L / 0.0275)
        out += reihe(bauch_f, y, off, (np.arange(n) + 0.5 * (i % 2)) * L / n, 0.0325, 0.046, 40 + i, w, oben=i == 0)
    # Beintaschen: zwei vorn, zwei hinten, vorn Platz für den Schurz
    for i in range(9):
        y = 0.940 - 0.0385 * i
        L = ring_auf(schoss, y, 0)[1]
        f = ring_auf(schoss, y, 0)[0]
        q = np.linspace(0, L * 0.99999, 2000)
        t = np.degrees(f(q))
        wl = lambda a: np.interp(a, t, q)
        for j, (a0, a1) in enumerate(((26 + 0.5 * i, 84), (90, 168), (192, 270), (276, 334 - 0.5 * i))):
            if i == 8 and j in (1, 2):
                continue
            s0, s1 = wl(a0), wl(a1)
            n = int(round((s1 - s0) / 0.0300))
            s = s0 + (np.arange(n) + 0.5) * (s1 - s0) / n
            s = s if i % 2 == 0 else np.r_[s - (s1 - s0) / n / 2, s1]
            out += reihe(schoss, y, 0.0, s, 0.0355, 0.056, 60 + i * 5 + j, rock_w, neig=0.115, oben=i == 0)
    # Einfassung der Taschen in Leder mit Bronzeknöpfen
    kn = Form(False)
    for j, (a0, a1, yu) in enumerate(((24, 86, 0.594), (88, 170, 0.632), (190, 272, 0.632), (274, 336, 0.594))):
        vo = np.linspace(0, 4.2, 30)
        a = np.radians(
            np.r_[
                a0 + vo * (a0 == 24),
                np.linspace(a0 + 4.2 * (a0 == 24), a1 - 4.2 * (a1 == 336), 50),
                a1 - (vo * (a1 == 336))[::-1],
            ]
        )
        y = np.r_[np.linspace(0.975, yu, 30), np.full(50, yu), np.linspace(yu, 0.975, 30)]
        P = schoss(a, y, 0.0045)
        N = P * V(1, 0, 1)
        N = N / np.linalg.norm(N, axis=1)[:, None]
        k = np.ones(len(P), bool)
        k[[29, 79]] = 0
        P, N = P[k], N[k]
        P = np.stack([np.convolve(np.pad(P[:, q], 2, "edge"), np.ones(5) / 5, "valid") for q in range(3)], 1)
        out.append(band(P, N, 0.017, 0.0042, rock_w, "h_leder"))
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        for s in np.arange(0.03, L[-1], 0.042):
            i = np.searchsorted(L, s).clip(0, len(P) - 1)
            kn.ell(P[i] + N[i] * 0.0040, (0.0042,) * 3)
    out += gussteil(kn, ((-0.32, 0.55, -0.28), (0.32, 1.0, 0.28)), 0.0012, 18000, {0: "h_bronze"}, rock_w)

    # Nackenschutz: vier Reihen am Helmrand, nach unten ausgestellt
    def nack(th, y, off):
        v = (1.632 - np.asarray(y)) / 0.13
        return np.stack(
            [
                np.sin(th) * (0.0985 + 0.050 * v + off),
                np.broadcast_to(y, np.shape(th)),
                -np.cos(th) * (0.116 + 0.046 * v + off) + 0.010 + 0.012 * v,
            ],
            -1,
        )

    for i in range(4):
        y = 1.603 - 0.027 * i
        t = np.linspace(68 + 3 * i, 292 - 3 * i, 400)
        P = nack(np.radians(t), y, 0)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        n = int(L[-1] / 0.0262)
        th = np.radians(np.interp((np.arange(n) + 0.5 * (i % 2) + 0.25) * L[-1] / n, L, t))
        f, LL = ring_auf(nack, y, 0)
        s = np.interp(th, f(np.linspace(0, LL * 0.99999, 3000)), np.linspace(0, LL, 3000))
        out += reihe(
            nack,
            y,
            0,
            s,
            0.0305,
            0.041,
            120 + i,
            (lambda i: lambda P: fest(P, head=1 - 0.13 * i, neck=0.13 * i))(i),
            neig=0.12,
            oben=i == 0,
        )
    return out
