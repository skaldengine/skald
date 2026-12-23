"""Langhaar des Pferds: Mähne, Schopf, Schweif, Wimpern."""

import numpy as np
import pferd_form as W
import sdf as S
from fell import einheit
from grund import F, V
from langhaar import STUFEN, an_ketten, baender, heraus

st = S.st
HAAR = "vierbeiner_pferd_haar"
SK = W.skelett()


def maehne(rng, zahl=6500):
    K = np.array(W.KAMM, F)
    t = np.sort(rng.random(zahl)).astype(F) * (len(K) - 1)
    i = np.minimum(t.astype(int), len(K) - 2)
    r = K[i] + (K[i + 1] - K[i]) * (t - i)[:, None]
    lang = (0.30 + 0.05 * np.sin(t * 1.9)) * rng.uniform(0.72, 1.1, zahl).astype(F)
    # Büschel: Nachbarn laufen zusammen
    b = np.sin(np.floor(t * 9) * 12.9) * 43758.5
    b = (b - np.floor(b) - 0.5).astype(F)
    x, luft = rng.normal(size=(2, zahl)).astype(F)
    s = STUFEN[None]
    quer = V(0, 0.55, -0.83)
    links = rng.random(zahl) < 0.06
    weg = (
        r[:, None]
        + V(1, 0, 0)
        * (0.012 * x[:, None] * (1 - s) + 0.13 * np.sin(s * 1.5) * np.where(links, -0.8, 1)[:, None])[..., None]
        + V(0, 1, 0) * (0.030 * np.sin(np.minimum(s * 5, np.pi)) - lang[:, None] * s**1.25)[..., None]
        + quer * ((0.040 * b[:, None] + 0.010 * x[:, None]) * np.sin(s * 2.2) - 0.05 * s)[..., None]
    ).astype(F)
    weg[:, 1:] = heraus(
        weg[:, 1:], W.koerper, (0.006 + 0.016 * np.abs(luft) * np.where(links, 0.4, 1)).clip(0, 0.04)[:, None]
    )
    weg[:, 0] = heraus(weg[:, :1], W.koerper, -0.004)[:, 0]
    aus = einheit(np.stack([np.where(links, -1, 1) * np.ones(zahl), 0.6 + 0 * t, 0 * t], 1).astype(F))
    nrm = einheit((aus[:, None] * (0.3 + s)[..., None] + V(0, 1, 0) * (1 - s)[..., None]).reshape(-1, 3)).reshape(
        zahl, 6, 3
    )
    g = an_ketten(
        SK,
        (t - 0.5).clip(0, 4),
        [[f"mane{c}_{k}" for k in range(3)] for c in range(5)],
        ("neck_0", "neck_1", "neck_1", "neck_2", "neck_3"),
    )
    art = 0.10 + 0.16 * np.abs(luft) + 0.20 * (b > 0.3)
    return baender(weg, nrm.astype(F), g, 0.0026 * rng.uniform(0.7, 1.3, zahl).astype(F), art.astype(F), HAAR, rng)


def schopf(rng, zahl=900):
    a = rng.uniform(-1, 1, zahl).astype(F)
    lang = rng.uniform(0.16, 0.30, zahl).astype(F)
    s = STUFEN[None]
    x = 0.022 * a[:, None] + (0.030 * a[:, None] + 0.010 * rng.normal(size=(zahl, 1))) * np.sin(s * 2.0)
    q = np.stack(
        np.broadcast_arrays(
            x, 0.085 + 0.02 * np.sin(s * 3) - 0.02 * s, 0.005 + 0.012 * rng.random((zahl, 1)) + lang[:, None] * s
        ),
        -1,
    )
    weg = (W.KOPF + q @ W.KR.T).astype(F)
    weg[:, 1:] = heraus(weg[:, 1:], W.kopf, 0.004 + 0.014 * rng.random((zahl, 1)).astype(F))
    nrm = np.broadcast_to(einheit((W.HOCH + V(0, 0.2, 0))[None])[0], weg.shape).astype(F)
    g = an_ketten(SK, np.zeros(zahl, F), [[f"forelock_{k}" for k in range(3)]], ("head",))
    return baender(weg, nrm, g, np.full(zahl, 0.0024, F), 0.1 + 0.15 * rng.random(zahl).astype(F), HAAR, rng)


def schweif(rng, zahl=6500):
    C = np.array(W.SCHWEIF + [(0, 0.34, 0.97)], F)
    bogen = np.concatenate([[0], np.cumsum(S.ln(np.diff(C, axis=0)))])
    ort = lambda l: np.stack([np.interp(l, bogen, C[:, k]) for k in range(3)], -1).astype(F)
    wurzel = (rng.random(zahl) ** 1.3 * 0.40).astype(F)
    al = rng.uniform(0, 2 * np.pi, zahl).astype(F)
    ende = (wurzel + rng.uniform(0.62, 0.98, zahl)).clip(0.7, bogen[-1] + 0.02).astype(F)
    r = np.sqrt(rng.random(zahl)).astype(F)
    s = STUFEN[None]
    l = wurzel[:, None] + (ende - wurzel)[:, None] * s
    dick = np.interp(l, [0, 0.15, 0.4, 0.75, 1.0, 1.2], [0.030, 0.040, 0.066, 0.078, 0.055, 0.018])
    rad = np.where(s < 0.05, np.interp(l, [0, 0.4], [0.030, 0.010]), dick * (0.35 + 0.65 * r[:, None]))
    b = np.sin(np.floor(al * 6) * 78.2) * 0.4
    w = al[:, None] + b[:, None] * s
    aus = np.stack([np.cos(w), 0.0 * w, np.sin(w)], -1).astype(F)
    weg = (ort(l) + aus * rad[..., None]).astype(F)
    tief = (l / bogen[-1] * 7).clip(0, 6.999)
    n = [SK.name.index(f"tail_{k}") for k in range(7)]
    i = np.floor(tief).astype(int)
    f = tief - i
    j = np.zeros((zahl, 6, 4), np.uint8)
    j[..., 0], j[..., 1] = np.array(n)[i.clip(0, 6)], np.array(n)[(i + 1).clip(0, 6)]
    ww = np.zeros((zahl, 6, 4), F)
    ww[..., 0], ww[..., 1] = 1 - st(0.5, 1, f), st(0.5, 1, f)
    art = (0.08 + 0.22 * rng.random(zahl) ** 2 + 0.12 * (wurzel < 0.1)).astype(F)
    return baender(
        weg,
        einheit(aus.reshape(-1, 3) + V(0, 0.15, 0)).reshape(aus.shape),
        (j, ww),
        0.0030 * rng.uniform(0.7, 1.3, zahl).astype(F),
        art,
        HAAR,
        rng,
    )


def wimpern(rng):
    """Obere Lidkante, an beiden Augen"""
    teile = []
    for v in (-1, 1):
        n = 90
        a = rng.uniform(0.25, 2.9, n).astype(F)
        R = S.rot("y", 72) @ np.eye(3, dtype=F)
        q = np.stack([0.021 * np.cos(a), 0.0150 * np.sin(a), 0 * a + 0.0195], 1) @ R.T + W.AUGE
        aus = einheit(np.stack([0.35 * np.cos(a), 0.30 + 0 * a, 0.9 + 0 * a], 1).astype(F) @ R.T)
        s = STUFEN[None, :, None]
        k = q[:, None] + aus[:, None] * 0.017 * s + V(0, 1, 0) * (0.004 * s * s - 0.003 * s)
        k = k * V(v, 1, 1)
        weg = (W.KOPF + k @ W.KR.T).astype(F)
        j = np.zeros((n, 6, 4), np.uint8)
        j[..., 0] = SK.name.index("head")
        w = np.zeros((n, 6, 4), F)
        w[..., 0] = 1
        teile.append(
            baender(
                weg,
                np.broadcast_to(W.HOCH.astype(F), weg.shape),
                (j, w),
                np.full(n, 0.0010, F),
                np.full(n, 0.02, F),
                HAAR,
                rng,
                0,
            )
        )
    return teile
