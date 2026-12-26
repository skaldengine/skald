import os
import sys

import base as G
import numpy as np
import horse_form as W
import horse_hair as H
import horse_gear as Z
import sdf as S
from fur import unit, hairs
from base import F, Part, V, noise
from wolf import eyeball_on

st = S.st
FUR, HAIR, SK = "quadruped_horse_fur", H.HAIR, H.SK


def headplace(p):
    q = (p - W.HEAD) @ W.KR
    q[:, 0] = np.abs(q[:, 0])
    return q


def stroke_uv(p, j, w):
    a, s = np.zeros((len(SK.name), 3), F), np.tile(V(0, 0, 1), (len(SK.name), 1))
    for g in reversed(SK.limbs):
        a[g[0]], s[g[0]] = g[1], g[5]
    q = unit(np.cross(s, V(1, 0, 0)) + 1e-4)
    d = p[:, None] - a[j]
    u, v = ((d * s[j]).sum(-1) * w).sum(1), ((d * q[j]).sum(-1) * w).sum(1)
    return np.stack([u, v + 0.7 * p[:, 0]], 1) / 0.12


def mesh(f, lo, hi, h, textile, only=None, never=(), reach=0.03):
    p, n, t = S.mesh(f, lo, hi, h)
    j, w, stroke = SK.skin(p, reach, only, never)
    col = np.tile(np.array([1, 0, 0.5, 0], F), (len(p), 1))
    col[:, 2] = 0.5 + 0.30 * noise(p, 9, 3, 0.6, 5)
    return Part(textile, p, n, t, stroke_uv(p, j, w), col, j, w), stroke


def black(p, head):
    y = p[:, 1] + 0.05 * noise(p, 6, 3, 0.6, 9)
    m = st(0.74, 0.50, y)
    if head:
        q = headplace(p)
        m = st(0.40, 0.56, q[:, 2] + 0.03 * noise(p, 14, 2, 0.6, 4))
        m = np.maximum(m, st(0.115, 0.165, S.ln(q - V(0.044, 0.06, 0.012))) * (q[:, 1] > 0.06))
        eye = S.ln((q - W.EYE) / V(1, 1, 1.3))
        m = np.maximum(m, 0.8 * st(0.036, 0.024, eye))
    return m.astype(F)


def embroider(t, head):
    t.col[:, 3] = black(t.pos, head)
    return t


def short(torso, head, ls, ks):
    y, n = torso.pos[:, 1], torso.nrm
    d = st(0.115, 0.135, y) * st(0.215, 0.18, y) * st(0.2, 0.7, n[:, 2])
    out = [
        hairs(
            torso,
            ls * 0 + V(0, -1, 0.5),
            np.full(len(y), 0.055, F),
            d,
            1400,
            np.full(len(y), 0.1, F),
            HAIR,
            0.0016,
            0.35,
            seed=5,
        )
    ]
    d = st(0.075, 0.095, y) * st(0.125, 0.105, y) * (y > 0.07)
    out.append(
        hairs(
            torso,
            ls * 0 + V(0, -1, 0),
            np.full(len(y), 0.020, F),
            d,
            2200,
            np.full(len(y), 0.1, F),
            HAIR,
            0.0014,
            0.30,
            seed=6,
        )
    )
    q = headplace(head.pos)
    stern = S.ln(
        np.stack([q[:, 0] / 1.0, (q[:, 2] - 0.145) / 1.7], 1) + 0.006 * noise(head.pos, 40, 2, 0.6, 2)[:, None]
    )
    d = st(0.026, 0.018, stern) * (head.nrm @ W.HIGH > 0.5)
    l = np.full(len(q), 0.012, F)
    out.append(
        hairs(
            head,
            ks,
            l,
            d + 1e-9,
            5200,
            np.full(len(q), 0.78, F),
            HAIR,
            0.0014,
            0.12,
            seed=7,
            swing=0.1,
            bundle=0.1,
            wind=0,
        )
    )
    ear = (S.ln(q - V(0.05, 0.085, -0.01)) < 0.05) & (q[:, 1] > 0.075) & (head.nrm @ W.BEFORE > 0.1)
    out.append(
        hairs(
            head,
            ks * 0 + W.HIGH + 0.3 * W.BEFORE,
            l * 1.2,
            ear + 1e-9,
            420,
            np.full(len(q), 0.3, F),
            HAIR,
            0.0010,
            0.6,
            seed=8,
        )
    )
    return out


def reins():
    P = [
        np.array(W.at_head((0.072, -0.080, 0.45)), F),
        V(0.150, 1.50, -1.13),
        V(0.165, 1.48, -0.90),
        V(0.150, 1.56, -0.62),
        V(0.085, 1.66, -0.38),
        V(0.0, 1.655, -0.27),
    ]
    from scipy.interpolate import PchipInterpolator

    n, m = 90, 6
    k = np.linspace(0, len(P) - 1, n)
    W_ = PchipInterpolator(np.arange(len(P)), np.array(P))(k).astype(F)
    run = unit(np.gradient(W_, axis=0))
    ho = unit(np.cross(run, np.broadcast_to(V(1, 0, 0), run.shape)))
    qu = np.cross(ho, run)
    al = np.arange(m) * 2 * np.pi / m
    ring = (
        ho[:, None] * (0.0085 * np.cos(al))[None, :, None] + qu[:, None] * (0.0028 * np.sin(al))[None, :, None]
    ).astype(F)
    pos, nrm = (W_[:, None] + ring).reshape(-1, 3), unit(ring.reshape(-1, 3) * 1.0)
    T = [[i * m + a, i * m + (a + 1) % m, (i + 1) * m + a] for i in range(n - 1) for a in range(m)]
    T += [[i * m + (a + 1) % m, (i + 1) * m + (a + 1) % m, (i + 1) * m + a] for i in range(n - 1) for a in range(m)]
    far = np.concatenate([[0], np.cumsum(S.ln(np.diff(W_, axis=0)))])
    hand = far / np.interp(4, k, far)
    f = np.repeat(np.minimum(hand, 1), m)
    g = np.repeat(np.clip((hand - 1) / (hand[-1] - 1), 0, 1) * 0.5, m)
    out = []
    for v in (1, -1):
        t = np.array(T)
        p, q = pos * V(v, 1, 1), nrm * V(v, 1, 1)
        j, w = np.zeros((len(pos), 4), np.uint8), np.zeros((len(pos), 4), F)
        for s, (b, x) in enumerate(
            (("head", 1 - f), ("rein_r" if v > 0 else "rein_l", f - g), ("rein_l" if v > 0 else "rein_r", g))
        ):
            j[:, s], w[:, s] = SK.name.index(b), x
        c = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
        off = (c * q[t].mean(1)).sum(1) < 0
        t[off] = t[off][:, ::-1]
        out.append(
            Part(
                "quadruped_leather_brown",
                p,
                q,
                t,
                np.stack([np.repeat(k, m) * 2, np.tile(al, n)], 1).astype(F),
                None,
                j,
                w,
            )
        )
    return out


def build():
    rng = np.random.default_rng(3)
    torso, ls = mesh(W.body, (-0.36, 0.035, -1.15), (0.36, 2.05, 1.15), 0.0085, FUR, never=("jaw", "ear_l", "ear_r"))
    c = V(*W.at_head((0, 0, 0.27)))
    head, ks = mesh(W.head, c - 0.42, c + 0.42, 0.0038, FUR, ("head", "ear_l", "ear_r", "neck_3"), reach=0.015)
    jaw, _ = mesh(W.jaw, c - 0.42, c + 0.42, 0.0045, FUR, ("jaw", "head"), reach=0.012)
    hooves, _ = mesh(
        W.hooves,
        (-0.25, -0.01, -0.6),
        (0.25, 0.1, 0.75),
        0.0038,
        "quadruped_hoof",
        ("hoof_l", "hoof_r", "hoofh_l", "hoofh_r"),
    )
    embroider(torso, False), embroider(head, True)
    jaw.col[:, 3] = st(0.38, 0.52, headplace(jaw.pos)[:, 2])
    q = headplace(head.pos)
    head.col[:, 0] *= 1 - 0.85 * st(0.020, 0.008, S.ln(q - V(0.055, -0.004, 0.564)))
    parts = [torso, head, jaw, hooves]
    for v in (-1, 1):
        a = W.at_head(W.EYE * V(v, 1, 1))
        parts.append(eyeball_on(SK, a, W.EYE_R, W.KR @ V(v * 0.93, 0.12, 0.34), "quadruped_eye_horse", "head"))
    parts += [H.mane(rng), H.forelock(rng), H.horsetail(rng), *short(torso, head, ls, ks), *H.lashes(rng)]
    trunk = ("back", "ribs")
    lo, hi = (-0.42, 0.70, -0.40), (0.42, 1.66, 0.42)
    gear = [
        mesh(Z.saddle, lo, hi, 0.0072, "quadruped_leather_brown", trunk, reach=0.1)[0],
        mesh(Z.ceiling, lo, hi, 0.0095, "quadruped_felt", trunk, reach=0.1)[0],
        mesh(Z.iron, lo, hi, 0.0046, "quadruped_iron", trunk, reach=0.1)[0],
        mesh(Z.iron, c - 0.42, c + 0.42, 0.0030, "quadruped_iron", ("head",))[0],
        mesh(Z.bridle, c - 0.42, c + 0.42, 0.0034, "quadruped_leather_brown", ("head", "jaw"), reach=0.012)[0],
        *reins(),
    ]
    for t in gear:
        t.col[:, 3] = 0
    return parts, gear


if __name__ == "__main__":
    parts, gear = build()
    target = lambda n: os.path.join(G.TARGET, "models", n + ".skraw")
    G.write(target("quadruped_horse"), parts, SK.bone())
    G.write(target("quadruped_horse_saddle"), parts + gear, SK.bone())
    if len(sys.argv) > 1:
        CLAY = {
            FUR: (0.55, 0.33, 0.2),
            HAIR: (0.14, 0.11, 0.1),
            "quadruped_leather_brown": (0.45, 0.25, 0.13),
            "quadruped_felt": (0.5, 0.12, 0.1),
        }
        clay = lambda t: CLAY.get(t.mat, (0.3, 0.3, 0.3))
        G.show(sys.argv[1] + "/p1.png", parts + gear, "side", 1200, (0, 1.0, -0.1), 2.6, clay)
        G.show(sys.argv[1] + "/p2.png", parts + gear, "slanted", 1200, (0, 1.0, -0.1), 2.6, clay)
        G.show(sys.argv[1] + "/p3.png", parts + gear, "slanted", 900, tuple(W.at_head((0, 0, 0.27))), 0.9, clay)
        G.show(sys.argv[1] + "/p4.png", parts, "side", 900, tuple(W.at_head((0, 0, 0.27))), 0.9, clay)
