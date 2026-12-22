"""Wo der Held gehen darf, aus den fertigen Szenen gemessen. Das gemeinsame Stück hat in beiden Listen dieselben Zahlen.
-> games/klamm/werte/{weg,stollen,gang}.toml. Vorher: python art/klamm_weg.py (der Weg draußen bis zum Mund)"""

import os
import tomllib

import numpy as np
from scipy.ndimage import binary_closing, gaussian_filter

from hoehle.ausgabe import M, SPIEL
from hoehle_dinge.werkstatt import lade
from hoehle_form import boden
from .linie import GETEILT, NAHT, VERSATZ, lage, punkt

G = 0.08
X0, Z0, NX, NZ = -26.0, 8.0, 560, 1500
OHNE = ("hoehle_arena", "hoehle_ring", "hoehle_treppe", "hoehle_himmel", "hoehle_mantel", "gang_huelle", "gang_zeichen",
        "fern_", "gang_fahnen", "gang_halme", "gang_wassernetz")  # fmt: skip


def hindernisse():
    """Karte: wo steht etwas zwischen Knie und Kopf?"""
    H = np.zeros((NX, NZ), bool)
    gx, gz = np.meshgrid(X0 + G * (np.arange(NX) + 0.5), Z0 + G * (np.arange(NZ) + 0.5), indexing="ij")
    B = boden(gx, gz)
    cache = {}
    E = []
    for name, weg in (("klamm", VERSATZ), ("hoehle", 0 * VERSATZ)):
        for e in tomllib.load(open(SPIEL + f"scenes/{name}.toml", "rb"))["entity"]:
            x, _, z = np.add(e.get("pos", [0, 0, 0]), weg)
            vorn = e.get("model", "").startswith("gang_vorn") or z > 110 and lage(x, z)[0] < GETEILT[0]
            if name == "hoehle" or vorn:
                E.append((e, weg))
    for e, weg in E:
        m = e.get("model")
        if not m or m.startswith(OHNE) or e.get("rt") is False or not os.path.exists(M + m + ".skraw"):
            continue
        if m not in cache:
            P, _, _, _, T, _, _ = lade(m)
            cache[m] = np.concatenate([P, P[T].mean(1)])
        a, b, c = np.radians(e.get("rot", [0, 0, 0]))
        Ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
        Rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
        Rz = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
        P = (cache[m] * np.array(e.get("scale", 1), float)) @ (Ry @ Rx @ Rz).T + e.get("pos", [0, 0, 0]) + weg
        i, j = np.floor((P[:, 0] - X0) / G).astype(int), np.floor((P[:, 2] - Z0) / G).astype(int)
        o = (i >= 0) & (i < NX) & (j >= 0) & (j < NZ)
        h = P[o, 1] - B[i[o], j[o]]
        o2 = (h > 0.30) & (h < 1.95)
        H[i[o][o2], j[o][o2]] = True
    return binary_closing(H, iterations=2), B


def platz(L, H, B, weit=4.5):
    """Freier Raum links und rechts der Linie, eine halbe Schulter abgezogen"""
    T = np.gradient(L, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    N = np.stack([-T[:, 1], T[:, 0]], 1)
    k = lambda p: (np.clip(((p - [X0, Z0]) / G).astype(int), 1, [NX - 2, NZ - 2])).T
    y0 = B[tuple(k(L))]
    W = np.zeros((len(L), 2))
    for a, s in enumerate((-1, 1)):
        offen = np.ones(len(L), bool)
        for u in np.arange(0, weit, 0.05):
            i, j = k(L + N * s * (u + 0.38))
            zu = np.zeros(len(L), bool)
            for di in (-1, 0, 1):
                for dj in (-1, 0, 1):
                    zu |= H[i + di, j + dj]
            offen &= ~zu & (np.abs(B[i, j] - y0) < 0.75)
            W[offen, a] = u
    return W, N


def strecke():
    H, B = hindernisse()
    s = np.arange(-0.4, 136.0, 0.1)
    L = punkt(s)[:, [0, 2]]
    vor = np.arange(L[-1, 1] - 0.1, 12.0, -0.1)  # noch ein Stück in die Arena, dort gilt dann der Kreis
    L = np.vstack([L, np.stack([L[-1, 0] * np.clip((vor - 12.0) / 6, 0, 1), vor], 1)])
    for _ in range(3):  # die Mitte weicht aus, wo etwas steht
        W, N = platz(L, H, B)
        v = (
            gaussian_filter((W[:, 1] - W[:, 0]) / 2, 9, mode="nearest")
            * np.clip((np.arange(len(L)) * 0.1 - 1.4) / 3, 0, 1)
            * (L[:, 1] > 30)
        )
        L = L + N * v[:, None]
        L = np.stack([gaussian_filter(L[:, a], 3, mode="nearest") for a in (0, 1)], 1)
    l = np.r_[0, np.cumsum(np.hypot(*np.diff(L, axis=0).T))]
    t = np.arange(0, l[-1], 0.5)
    L = np.stack([np.interp(t, l, L[:, a]) for a in (0, 1)], 1)
    W, _ = platz(L, H, B)
    enger = lambda w: np.minimum.reduce([np.roll(w, k) for k in (-1, 0, 1)])
    W = np.stack([gaussian_filter(enger(W[:, a]), 0.8, mode="nearest") for a in (0, 1)], 1)
    W = np.maximum(W, 0.22)
    m = lage(L[:, 0], L[:, 1])[0]
    eng = [(round(float(a), 1), w.round(2).tolist()) for a, w in zip(m, W) if w.sum() < 0.8]
    print("Gang", len(L), "Stationen, eng:", eng)
    zeilen = lambda P, W: "".join(f"  [{x:.2f}, {z:.2f}, {a:.2f}, {b:.2f}],\n" for (x, z), (a, b) in zip(P, W))
    # Klamm: draußen gemessen, drinnen von hier
    alt = np.array(tomllib.load(open(SPIEL + "werte/weg.toml", "rb"))["weg"])
    mund = L[0] - VERSATZ[[0, 2]]
    alt = alt[: np.argmin(np.hypot(*(alt[:, :2] - mund).T))]
    alt = alt[np.hypot(*(alt[:, :2] - mund).T) > 0.45]
    gemein = m < GETEILT[1] - 1.0
    P = np.vstack([alt[:, :2], L[gemein] - VERSATZ[[0, 2]]])
    open(SPIEL + "werte/weg.toml", "w", newline="\n").write(
        "# Von art/klamm_weg.py und art/gang.py strecke gemessen: x, z, Platz zur einen und zur anderen Seite "
        "(links, rechts in Laufrichtung)\nweg = [\n" + zeilen(P, np.vstack([alt[:, 2:], W[gemein]])) + "]\n"
    )
    drin = m > GETEILT[0] + 1.0
    open(SPIEL + "werte/stollen.toml", "w", newline="\n").write(
        "# Von art/gang.py strecke gemessen: x, z, Platz zur einen und zur anderen Seite "
        "(links, rechts in Laufrichtung)\n"
        "weg = [\n" + zeilen(L[drin], W[drin]) + "]\n"
    )
    # Meter ab dem Mund = Meter der Strecke − nullpunkt
    bogen = lambda P: np.r_[0, np.cumsum(np.hypot(*np.diff(np.round(P, 2), axis=0).T))]
    a, b = bogen(P), bogen(L[drin])
    klamm = float(np.interp(m[drin][0], m[gemein], a[len(alt) :]) - m[drin][0])
    hoehle = float(-m[drin][0])
    ende = a[len(alt) :][gemein.nonzero()[0] == np.argmax(drin)][0]
    print("Prüfung: Naht liegt in beiden bei", round(ende + b[60] - klamm, 2), round(b[60] - hoehle, 2))
    text = open(SPIEL + "werte/gang.toml", encoding="utf8").read().split("# ---- gemessen")[0].rstrip()
    v = ", ".join(f"{x:g}" for x in VERSATZ)
    open(SPIEL + "werte/gang.toml", "w", encoding="utf8", newline="\n").write(
        text + f"\n\n# ---- gemessen von art/gang.py strecke, nicht von Hand ändern\n[mass]\nversatz = [{v}]"
        f"          # Ort in der Höhle = Ort in der Klamm + versatz\nnaht = {NAHT:.2f}"
        "                     # hier wechselt die Szene, Meter ab dem Mund\n"
        f"klamm = {klamm:.2f}                   # Mund auf der Strecke werte/weg.toml\n"
        f"hoehle = {hoehle:.2f}                   # und auf werte/stollen.toml, liegt davor\n"
    )
