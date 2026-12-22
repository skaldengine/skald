"""Knochen einer Figur aus ihren Maßen und die Gewichte, mit denen Ecken daran hängen"""

import numpy as np

from sdf import F, V, seg


class Rig:
    """Schulterpunkt, Armlängen, Hüftbreite … daraus entstehen alle Knochen."""

    def __init__(s, sh=(0.185, 1.455, 0.02), arm=(0.29, 0.265), hip=0.095, head=1.585, chest=1.26, neck=1.50):
        d = V(0.60, -0.80, 0)
        s.d = d
        s.A = V(*sh)
        s.E = s.A + d * arm[0]
        s.W = s.E + d * arm[1]
        s.inw = V(-0.80, -0.60, 0)
        s.K = s.W + d * 0.09 - s.inw * 0.012
        s.C = s.W + d * 0.088 + s.inw * 0.020
        s.H = V(hip, 0.93, 0)
        s.N = V(hip + 0.005, 0.50, -0.005)
        s.F = V(hip + 0.01, 0.085, 0.02)
        s.T = V(hip + 0.015, 0.03, -0.12)
        s.b = []
        s.i = {}
        add = s.add
        add("hips", None, (0, 0.96, 0))
        add("spine", "hips", (0, 1.08, 0.01))
        add("chest", "spine", (0, chest, 0.02))
        add("neck", "chest", (0, neck, 0.025))
        add("head", "neck", (0, head, 0.01))
        for n, m in (("l", -1), ("r", 1)):
            x = V(m, 1, 1)
            add("clav_" + n, "chest", V(0.03, s.A[1] - 0.015, 0.01) * x)
            add("arm_" + n, "clav_" + n, s.A * x)
            add("fore_" + n, "arm_" + n, s.E * x)
            add("hand_" + n, "fore_" + n, s.W * x)
            add("fingers_" + n, "hand_" + n, s.K * x)
            add("leg_" + n, "hips", s.H * x)
            add("shin_" + n, "leg_" + n, s.N * x)
            add("foot_" + n, "shin_" + n, s.F * x)
            add("toe_" + n, "foot_" + n, s.T * x)
        s.end = {
            "hips": V(0, 0.90, 0),
            "spine": s.p("chest"),
            "chest": s.p("neck") - V(0, 0.02, 0),
            "neck": s.p("head"),
            "head": s.p("head") + V(0, 0.2, 0),
        }
        for n, m in (("l", -1), ("r", 1)):
            x = V(m, 1, 1)
            s.end |= {
                "clav_" + n: s.A * x,
                "arm_" + n: s.E * x,
                "fore_" + n: s.W * x,
                "hand_" + n: s.K * x,
                "fingers_" + n: (s.K + d * 0.05) * x,
                "leg_" + n: s.N * x,
                "shin_" + n: s.F * x,
                "foot_" + n: s.T * x,
                "toe_" + n: (s.T + V(0.005, 0, -0.09)) * x,
            }
        s.sheets = {}

    def add(s, n, parent, pos):
        s.i[n] = len(s.b)
        s.b.append((n, -1 if parent is None else s.i[parent], np.asarray(pos, F)))

    def p(s, n):
        return s.b[s.i[n]][2]

    def sheet(s, name, parent, grid):
        """grid (Spalten, Reihen+1, 3): Knochen an den Knoten der ersten Reihen"""
        c, r = grid.shape[0], grid.shape[1] - 1
        for a in range(c):
            for b in range(r):
                s.add("%s_%d_%d" % (name, a, b), parent if b == 0 else "%s_%d_%d" % (name, a, b - 1), grid[a, b])
        s.sheets[name] = (c, r)

    def bones(s):
        out = []
        for n, p, x in s.b:
            q = x - (s.b[p][2] if p >= 0 else 0)
            out.append(dict(name=n, parent=p, pos=[float(v) for v in q], rot=[0.0, 0.0, 0.0, 1.0]))
        return out

    # ---- Gewichte
    def weights(s, P, names, k=0.07):
        """Nächste Knochen gewinnen, im Abstand k weich gemischt. names: 'arm' meint beide Seiten"""
        full = []
        for n in names:
            full += [n] if n in s.i else [n + "_l", n + "_r"]
        D = np.stack(
            [
                seg(P, s.p(n), s.end[n])[0]
                + (
                    np.where(P[:, 0] * (1 if n.endswith("_r") else -1) < -0.012, 0.5, 0)
                    if n[-2:] in ("_l", "_r") and not n.startswith("clav")
                    else 0
                )
                for n in full
            ],
            1,
        )
        w = np.clip(1 - (D - D.min(1, keepdims=True)) / k, 0, 1) ** 2
        o = np.argsort(-w, 1)[:, :4]
        w = np.take_along_axis(w, o, 1)
        if w.shape[1] < 4:
            w = np.pad(w, ((0, 0), (0, 4 - w.shape[1])))
            o = np.pad(o, ((0, 0), (0, 4 - o.shape[1])))
        ids = np.array([s.i[n] for n in full])
        return ids[o].astype(np.uint8), w / w.sum(1, keepdims=True)

    def sheet_weights(s, name, u, v, closed=False):
        """u, v in 0..1 über die Bahn"""
        c, r = s.sheets[name]
        a = u * (c if closed else c - 1)
        a0 = np.floor(a).astype(int)
        fa = a - a0
        b = np.clip(v * r - 0.5, 0, r - 1)
        b0 = np.floor(b).astype(int)
        fb = b - b0
        a1 = (a0 + 1) % c if closed else np.minimum(a0 + 1, c - 1)
        a0 = a0 % c if closed else np.minimum(a0, c - 1)
        b1 = np.minimum(b0 + 1, r - 1)
        base = s.i[name + "_0_0"]
        J = np.stack([base + a0 * r + b0, base + a1 * r + b0, base + a0 * r + b1, base + a1 * r + b1], 1)
        W = np.stack([(1 - fa) * (1 - fb), fa * (1 - fb), (1 - fa) * fb, fa * fb], 1)
        return J.astype(np.uint8), W.astype(F)

    @staticmethod
    def blend(a, b, t):
        """zwei Gewichtssätze mischen, die vier stärksten behalten"""
        J = np.concatenate([a[0], b[0]], 1).astype(int)
        W = np.concatenate([a[1] * (1 - t)[:, None], b[1] * t[:, None]], 1)
        o = np.argsort(-W, 1)[:, :4]
        W = np.take_along_axis(W, o, 1)
        return np.take_along_axis(J, o, 1).astype(np.uint8), W / W.sum(1, keepdims=True).clip(1e-6)


def mirror(p):
    return np.stack([np.abs(p[:, 0]), p[:, 1], p[:, 2]], 1)
