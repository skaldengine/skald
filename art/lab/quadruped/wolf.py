import os
import sys

import base as G
import numpy as np
import sdf as S
import wolf_form as W
from fur import hairs
from base import F, Part, V, noise
from cloths import BARE, MUZZLE

st = S.st
SKIN, FUR = "quadruped_wolf_skin", "quadruped_wolf_fur"
SK = W.skeleton()


def headplace(p):
    q = W.inside_head(p)
    q[:, 0] = np.abs(q[:, 0])
    return q


def furkind(p, n, head):
    x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
    r = noise(p, 7, 3, 0.55, 3)
    a = 0.42 + 0.27 * st(0.64, 0.77, y + 0.04 * r) - 0.27 * st(0.60, 0.47, y + 0.03 * r)
    a = np.where(y < 0.47, 0.17 - 0.06 * st(0.40, 0.15, y), a)
    a += 0.12 * st(0.05, 0.0, np.abs(x - 0.10)) * st(-0.33, -0.36, z) * st(0.52, 0.42, y) * st(0.14, 0.2, y)
    throat = st(-0.30, -0.48, z) * st(0.05, 0.75, -n[:, 1] - 0.6 * n[:, 2])
    a = a * (1 - 0.75 * throat) + 0.05 * throat
    a += 0.10 * st(0.10, 0.02, x) * st(-0.60, -0.40, z) * st(-0.05, -0.30, z) * st(0.70, 0.78, y)
    s = st(0.52, 0.60, z)
    a = a * (1 - s) + s * (0.38 + 0.16 * st(-0.2, 0.7, n[:, 2]) + 0.30 * st(0.44, 0.36, y))
    if head:
        q = headplace(p)
        b = 0.42 + 0.10 * st(0.02, 0.06, q[:, 1])
        b = b - 0.40 * st(0.004, -0.022, q[:, 1]) * st(-0.02, 0.04, q[:, 2])
        b = b - 0.12 * st(0.10, 0.16, q[:, 2])
        b = b + 0.22 * st(0.014, 0.004, q[:, 0]) * st(0.09, 0.15, q[:, 2]) * st(-0.01, 0.005, q[:, 1])
        patch = S.ln((q - V(0.022, 0.040, 0.100)) / V(1, 1, 1.4))
        b = b - 0.20 * st(0.018, 0.006, patch)
        ear = st(0.052, 0.066, q[:, 1]) * st(0.02, 0.03, q[:, 0])
        b = b * (1 - ear) + ear * (0.30 + 0.22 * st(0.08, 0.11, q[:, 1]))
        w = st(-0.05, -0.01, q[:, 2])
        a = a * (1 - w) + b * w
    return (a + 0.035 * r).clip(0.01, 0.79).astype(F)


def furlength(p, n, head):
    y, z = p[:, 1], p[:, 2]
    l = 0.052 + 0.012 * st(0.70, 0.79, y) + 0.004 * st(0.55, 0.45, y)
    l = l + 0.036 * st(-0.22, -0.40, z) * st(0.50, 0.62, y)
    leg = st(0.50, 0.40, y)
    l = l * (1 - leg) + leg * (0.021 + 0.022 * st(0.05, 0.4, n[:, 2]) * st(0.18, 0.34, y))
    l = np.where(y < 0.075, 0.013, l)
    s = st(0.53, 0.60, z) * st(0.30, 0.34, y)
    l = l * (1 - s) + s * 0.068
    if head:
        q = headplace(p)
        b = 0.026 - 0.0150 * st(0.045, 0.125, q[:, 2])
        b = b + 0.046 * st(0.026, 0.055, q[:, 0]) * st(0.08, 0.01, q[:, 2]) * st(0.03, -0.01, q[:, 1])
        b = b + 0.012 * st(-0.03, -0.05, q[:, 1]) * st(0.10, 0.02, q[:, 2])
        ear = st(0.050, 0.064, q[:, 1]) * st(0.02, 0.03, q[:, 0])
        b = b * (1 - ear) + ear * 0.011
        w = st(-0.06, 0.0, q[:, 2])
        l = l * (1 - w) + b * w
    return l.astype(F)


def mesh(f, lo, hi, h, textile, only=None, never=(), reach=0.022):
    p, n, t = S.mesh(f, lo, hi, h)
    j, w, stroke = SK.skin(p, reach, only, never)
    col = np.tile(np.array([1, 0, 0.5, 0], F), (len(p), 1))
    col[:, 2] = 0.5 + 0.35 * noise(p, 60, 2, 0.6, 5)
    return Part(textile, p, n, t, None, col, j, w), stroke


def cone(a, b, r, textile, bone, n=10, art=0.5, crooked=(0, 0, 0)):
    a, b, crooked = V(*a), V(*b), V(*crooked)
    oh = S.look(b - a)
    P, N, T = [], [], []
    rings = 5
    for i in range(rings):
        t = i / rings
        c = a + (b - a) * t + crooked * t * (1 - t) * 4
        for k in range(n):
            w = 2 * np.pi * k / n
            d = oh[:, 0] * np.cos(w) + oh[:, 2] * np.sin(w)
            P.append(c + d * r * (1 - t) ** 0.7)
            N.append(d)
    P.append(b), N.append((b - a) / np.linalg.norm(b - a))
    for i in range(rings - 1):
        for k in range(n):
            q = [i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k]
            T += [[q[0], q[2], q[1]], [q[0], q[3], q[2]]]
    T += [[(rings - 1) * n + k, len(P) - 1, (rings - 1) * n + (k + 1) % n] for k in range(n)]
    P = np.array(P, F)
    T = np.array(T)
    m = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    off = (m * np.array(N, F)[T].mean(1)).sum(1) < 0
    T[off] = T[off][:, ::-1]
    j = np.zeros((len(P), 4), np.uint8)
    j[:, 0] = SK.name.index(bone)
    return Part(textile, P, np.array(N, F), T, np.tile(np.array([0.6, art], F), (len(P), 1)), None, j)


def eyeball(*a):
    return eyeball_on(SK, *a)


def eyeball_on(SK, place, r, before, textile, bone):
    n, m = 40, 24
    th, al = np.meshgrid(np.linspace(0, np.pi, m), np.linspace(0, 2 * np.pi, n + 1), indexing="ij")
    R = S.look(V(*before))
    d = np.stack([np.sin(th) * np.cos(al), np.cos(th), np.sin(th) * np.sin(al)], -1).reshape(-1, 3).astype(F) @ R.T
    dent = 1 + 0.10 * np.exp(-((th.reshape(-1) / 0.55) ** 2))
    P = V(*place) + d * r * dent[:, None].astype(F)
    i = np.arange((m - 1) * (n + 1)).reshape(m - 1, n + 1)[:, :-1].reshape(-1)
    T = np.concatenate([np.stack([i, i + 1, i + n + 2], 1), np.stack([i, i + n + 2, i + n + 1], 1)])
    k = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    off = (k * d[T].mean(1)).sum(1) < 0
    T[off] = T[off][:, ::-1]
    uv = np.stack([al / (2 * np.pi), th / np.pi], -1).reshape(-1, 2)
    j = np.zeros((len(P), 4), np.uint8)
    j[:, 0] = SK.name.index(bone)
    return Part(textile, P, d, T, uv, None, j)


def build(number):
    torso, ls = mesh(W.body, (-0.2, -0.01, -0.80), (0.2, 0.95, 0.75), 0.0062, SKIN, never=("jaw", "ear_l", "ear_r"))
    c = V(*W.at_head((0, 0, 0.09)))
    head, ks = mesh(W.head, c - 0.22, c + 0.22, 0.0024, SKIN, ("head", "ear_l", "ear_r", "neck_2"), reach=0.012)
    jaw, us = mesh(W.jaw, c - 0.22, c + 0.22, 0.0024, SKIN, ("jaw", "head"), reach=0.010)
    nose, _ = mesh(W.nose, c - 0.22, c + 0.22, 0.0016, "quadruped_nose", ("head",))
    tongue, _ = mesh(W.tongue, c - 0.22, c + 0.22, 0.0024, "quadruped_muzzle", ("jaw",))
    for t, kk in ((torso, False), (head, True), (jaw, True)):
        a = furkind(t.pos, t.nrm, kk)
        t.uv[:] = np.stack([0.30 + 0.20 * noise(t.pos, 90, 2, 0.6, 8), a], 1)
    q = headplace(head.pos)
    eye = S.ln((q - W.EYE) / V(1.45, 1.05, 1.1))
    naked = st(0.0185, 0.0160, eye) * (q[:, 2] > 0.09)
    lip = st(-0.0305, -0.0345, q[:, 1]) * st(0.075, 0.10, q[:, 2])
    palate = (head.nrm @ W.HIGH < -0.8) & (q[:, 2] > 0.07) & (q[:, 1] < -0.030) & (q[:, 0] < 0.022)
    scarf = (q[:, 1] > 0.058) & (q[:, 0] > 0.02) & (head.nrm @ W.BEFORE > 0.15)
    bald = np.maximum(naked, lip)
    head.uv[:, 1] = np.where(palate, MUZZLE, np.where(bald > 0.5, BARE, np.where(scarf, 0.02, head.uv[:, 1])))
    head.col[:, 0] *= np.where(scarf, 0.55, 1)
    q2 = headplace(jaw.pos)
    inside = (jaw.nrm @ W.HIGH > 0.6) & (q2[:, 1] > -0.048)
    rand = q2[:, 1] > -0.0425
    jaw.uv[:, 1] = np.where(inside & (q2[:, 0] < 0.013), MUZZLE, np.where(inside | rand, BARE, 0.02))
    sole = (torso.pos[:, 1] < 0.012) | ((torso.pos[:, 1] < 0.02) & (torso.nrm[:, 1] < -0.5))
    torso.uv[:, 1] = np.where(sole, BARE, torso.uv[:, 1])
    tongue.uv[:] = (0.5, 0.97)
    parts = [torso, head, jaw, nose, tongue]
    ok = lambda *o: W.at_head(o)
    for v in (-1, 1):
        before = W.KR @ (V(v * 0.62, 0.10, 0.78))
        parts.append(
            eyeball(ok(v * W.EYE[0], W.EYE[1], W.EYE[2]), W.EYE_R * W.BIG, before, "quadruped_eye_wolf", "head")
        )
        z = lambda a, b, r, k, m=(0, 0, 0): parts.append(
            cone(ok(a[0] * v, *a[1:]), ok(b[0] * v, *b[1:]), r * W.BIG, "quadruped_tooth", k, crooked=m)
        )
        z((0.0155, -0.033, 0.212), (0.0158, -0.057, 0.216), 0.0042, "head")
        z((0.0135, -0.041, 0.206), (0.0142, -0.0205, 0.219), 0.0038, "jaw")
        for i in range(3):
            z(
                (0.0035 + 0.0042 * i, -0.036, 0.2285 - 0.002 * i),
                (0.0035 + 0.0044 * i, -0.0435, 0.2305 - 0.002 * i),
                0.0021,
                "head",
            )
            z(
                (0.003 + 0.0036 * i, -0.040, 0.2205 - 0.002 * i),
                (0.003 + 0.0038 * i, -0.0330, 0.2225 - 0.002 * i),
                0.0018,
                "jaw",
            )
        for i in range(5):
            t = 0.185 - 0.0185 * i
            z(
                (0.0175 + 0.0022 * i, -0.034, t),
                (0.0175 + 0.0022 * i, -0.046 - 0.0022 * (i in (3, 4)), t - 0.002),
                0.0048,
                "head",
            )
            z((0.0150 + 0.0022 * i, -0.042, t - 0.008), (0.0150 + 0.0022 * i, -0.0315, t - 0.009), 0.0044, "jaw")
        for leg, x, z0 in (("paw", 0.098, -0.350), ("hind", 0.088, 0.485)):
            for dx, l in ((-0.0245, 0.052), (-0.009, 0.068), (0.009, 0.068), (0.0245, 0.052)):
                a = (v * (x + dx * 1.05), 0.017, z0 - l - 0.008)
                b = (v * (x + dx * 1.08), 0.004, z0 - l - 0.027)
                parts.append(
                    cone(a, b, 0.0045, "quadruped_claw", leg + ("_l" if v < 0 else "_r"), 8, BARE, (0, 0.003, 0))
                )
    if number:
        parts += fur(torso, ls, head, ks, jaw, us, np.maximum(bald, palate), inside | rand, sole, number)
    return parts


def fur(torso, ls, head, ks, jaw, us, bald, bottom, sole, number):
    out = []
    l = furlength(torso.pos, torso.nrm, False)
    q = headplace(torso.pos)
    inside_head = (S.ln((q - V(0, 0, 0.02)) / V(0.058, 0.056, 0.055)) < 1).astype(F)
    d = (0.045 / l).clip(0.85, 3.0) * (1 - inside_head) * (1 - sole)
    lift = 0.42 + 0.12 * st(0.05, 0.075, l) + 0.10 * st(0.55, 0.62, torso.pos[:, 2])
    lift = np.where(torso.pos[:, 1] < 0.45, 0.42, lift)
    out.append(hairs(torso, ls, l, d, int(number * 0.64), torso.uv[:, 1], FUR, 0.0015, lift, seed=2))
    l = furlength(head.pos, head.nrm, True)
    q = headplace(head.pos)
    ear = st(0.050, 0.062, q[:, 1]) * st(0.02, 0.03, q[:, 0])
    s = (
        ks
        + 0.7
        * np.sign(head.pos[:, :1])
        * V(1, 0, 0)
        * (st(0.0, 0.05, q[:, 0]) * st(0.11, 0.04, q[:, 2]) * (1 - ear))[:, None]
    )
    s = s - V(0, 1, 0) * (0.5 * st(0.01, -0.03, q[:, 1]) * (1 - ear))[:, None]
    d = (0.018 / l).clip(0.8, 2.2) * (1 - bald)
    lift = 0.40 + 0.12 * st(0.018, 0.045, l)
    out.append(
        hairs(head, s, l, d, int(number * 0.33), head.uv[:, 1], FUR, 0.00115, lift, seed=3, swing=0.18, bundle=0.35)
    )
    l = np.full(len(jaw.pos), 0.010, F) + 0.014 * st(0.10, 0.03, headplace(jaw.pos)[:, 2])
    d = (1.0 - bottom).astype(F)
    s = us - V(0, 0.4, 0)
    out.append(
        hairs(
            jaw, s, l, d, int(number * 0.06), jaw.uv[:, 1], FUR, 0.00115, 0.40, seed=4, swing=0.18, bundle=0.35
        )
    )
    return out


if __name__ == "__main__":
    number = int(sys.argv[1]) if len(sys.argv) > 1 else 130000
    parts = build(number)
    G.write(os.path.join(G.TARGET, "models", "quadruped_wolf.skraw"), parts, SK.bone())
    if len(sys.argv) > 2:
        CLAY = {SKIN: (0.45, 0.42, 0.4), FUR: (0.75, 0.7, 0.62), "quadruped_tooth": (1, 1, 0.9)}
        clay = lambda t: CLAY.get(t.mat, (0.12, 0.1, 0.1))
        G.show(sys.argv[2] + "/f_slanted.png", parts, "slanted", 1100, (0, 0.5, -0.15), 1.7, clay)
        G.show(sys.argv[2] + "/f_head.png", parts, "slanted", 900, W.at_head((0, 0, 0.1)), 0.5, clay)
