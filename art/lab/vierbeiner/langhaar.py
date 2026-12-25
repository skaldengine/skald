"""Langes Haar: Mähne, Schopf und Schweif als Bänder, die an Knochenketten hängen und mit ihnen schwingen."""

import numpy as np
import sdf as S
from fell import einheit
from grund import F, Part

STUFEN = np.array([0.0, 0.14, 0.32, 0.52, 0.76, 1.0], F)


def baender(weg, normale, gewicht, breite, art, stoff, rng, wind=0.4):
    """`weg` (n, 6, 3): Stützen von der Wurzel zur Spitze. `gewicht`: (Knochen (n, 6, 4), Anteil (n, 6, 4))"""
    n, k = weg.shape[:2]
    lauf = einheit(np.gradient(weg, axis=1).reshape(-1, 3)).reshape(n, k, 3)
    eigen = rng.normal(size=(n, 1, 3)).astype(F)
    quer = einheit(np.cross(lauf, normale + 0.8 * eigen).reshape(-1, 3)).reshape(n, k, 3)
    b = breite[:, None] * np.array([0.8, 1.0, 1.0, 0.85, 0.55, 0.0], F)
    p = np.stack([weg - quer * b[..., None] / 2, weg + quer * b[..., None] / 2], 2)
    # Je Band fünf Paare und eine Spitze
    pos = np.concatenate([p[:, :5].reshape(n, 10, 3), weg[:, 5:6]], 1)
    zwei = lambda x: np.concatenate([np.repeat(x[:, :5], 2, 1), x[:, 5:6]], 1)
    nrm = einheit((normale + 0.35 * eigen).reshape(-1, 3)).reshape(n, k, 3)
    tr = []
    for i in range(4):
        a = 2 * i
        tr += [[a, a + 1, a + 2], [a + 2, a + 1, a + 3]]
    tr.append([8, 9, 10])
    tris = (np.array(tr)[None] + np.arange(n)[:, None, None] * 11).reshape(-1, 3)
    u = zwei(np.broadcast_to(STUFEN, (n, 6)))
    v = np.broadcast_to((art + 0.05 * eigen[:, 0, 0]).clip(0.004, 0.79)[:, None], u.shape)
    col = np.zeros((n, 11, 4), F)
    col[..., 0] = (0.45 + 0.55 * np.minimum(u * 3, 1)) * (0.85 + 0.15 * eigen[:, :1, 1].clip(-1, 1))
    col[..., 2] = (0.5 + 0.22 * eigen[:, :1, 2]).clip(0, 1)
    col[..., 3] = u**1.5 * wind
    j, w = gewicht
    return Part(
        stoff,
        pos.reshape(-1, 3),
        zwei(nrm).reshape(-1, 3),
        tris,
        np.stack([u, v], -1).reshape(-1, 2),
        col.reshape(-1, 4),
        zwei(j).reshape(-1, 4),
        zwei(w).reshape(-1, 4),
    )


def an_ketten(SK, lage, ketten, hals):
    """Gewichte: `lage` 0 … Zahl der Ketten − 1 quer, längs nach STUFEN. `hals`: Knochen der Wurzel je Kette"""
    n, m = len(lage), len(ketten)
    a = np.clip(np.floor(lage).astype(int), 0, m - 1)
    b = np.minimum(a + 1, m - 1)
    q = np.clip(lage - a, 0, 1)[:, None]
    tief = STUFEN * len(ketten[0])
    nr = np.array([[SK.name.index(h)] + [SK.name.index(x) for x in k] for h, k in zip(hals, ketten)])
    i = np.clip(np.floor(tief + 0.35).astype(int), 0, nr.shape[1] - 1)
    j = np.stack([np.broadcast_to(x, (n, 6)) for x in (nr[a][:, i], nr[b][:, i])] + [np.zeros((n, 6), int)] * 2, 2)
    w = np.stack(np.broadcast_arrays(1 - q, q, 0 * q, 0 * q), -1)
    w = np.broadcast_to(w, (n, 6, 4)).copy()
    return j.astype(np.uint8), w.astype(F)


def heraus(weg, form, luft):
    """Aus dem Körper schieben: jeder Punkt behält `luft` Abstand zur Haut"""
    p = weg.reshape(-1, 3).copy()
    luft = np.broadcast_to(luft, weg.shape[:2]).reshape(-1)
    for _ in range(4):
        d = S.ev(form, p)
        tief = d < luft
        if not tief.any():
            break
        g = S.grad(form, p[tief], 0.004)
        p[tief] += einheit(g) * (luft[tief] - d[tief])[:, None]
    return p.reshape(weg.shape)
