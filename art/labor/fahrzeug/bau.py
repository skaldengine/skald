"""Baukasten für Bauten an der Strecke: Quader mit gebrochenen Kanten, Rohre, Tafeln."""

import os, sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path[:0] = [HERE, os.path.join(ROOT, "art")]
from schilder import N as SHEET, PLACE
from skraw import Part, write

MODELS = os.path.join(ROOT, "games", "labor", "models")


class Bau:
    def __init__(s):
        s.v = {}

    def quad(s, mat, p, uv=None, n=None):
        """Ecken gegen den Uhrzeiger, von außen gesehen"""
        p = np.asarray(p, float)
        n = np.cross(p[1] - p[0], p[2] - p[0]) if n is None else np.asarray(n, float)
        s.v.setdefault(mat, []).append((p, np.tile(n / np.linalg.norm(n), (len(p), 1)), uv or [(0, 0)] * len(p)))

    def box(s, mat, a, b, r=0.012, turn=None, skip=""):
        """Quader von a bis b mit gebrochenen Kanten. `turn`: 3×3 um die Mitte"""
        a, b = np.minimum(a, b).astype(float), np.maximum(a, b).astype(float)
        c, h = (a + b) / 2, (b - a) / 2
        r = min(r, h.min() * 0.45)
        m = np.eye(3) if turn is None else turn
        E = np.eye(3)
        ring = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
        for k in range(3):
            u, w = E[(k + 1) % 3], E[(k + 2) % 3]
            for g in (-1, 1):
                if "xyz"[k] + ("+" if g > 0 else "-") in skip:
                    continue
                q = [E[k] * g * h[k] + u * i * (h @ u - r) + w * j * (h @ w - r) for i, j in ring[::g]]
                s.quad(mat, [c + m @ x for x in q])
            # Kanten längs k
            for i, j in ring:
                n1, n2 = u * i, w * j
                p1 = n1 * h + n2 * (h - r)
                p2 = n1 * (h - r) + n2 * h
                e = E[k] * (h[k] - r)
                q = [p1 - e, p1 + e, p2 + e, p2 - e]
                if np.dot(np.cross(q[1] - q[0], q[2] - q[0]), n1 + n2) < 0:
                    q = q[::-1]
                s.quad(mat, [c + m @ x for x in q])

    def tube(s, mat, a, b, r, n=10, cap=True):
        a, b = np.asarray(a, float), np.asarray(b, float)
        d = (b - a) / np.linalg.norm(b - a)
        u = np.cross(d, [0, 1, 0] if abs(d[1]) < 0.9 else [1, 0, 0])
        u /= np.linalg.norm(u)
        w = np.cross(d, u)
        t = np.linspace(0, 2 * np.pi, n + 1)
        k = [u * np.cos(x) + w * np.sin(x) for x in t]
        for i in range(n):
            p = np.array([a + k[i] * r, a + k[i + 1] * r, b + k[i + 1] * r, b + k[i] * r])
            s.v.setdefault(mat, []).append((p, np.array([k[i], k[i + 1], k[i + 1], k[i]]), [(0, 0)] * 4))
        if cap:
            for i in range(n):
                s.quad(mat, [b, b + k[i] * r, b + k[i + 1] * r])

    def sign(s, name, p, rep=1.0, dx=0.0):
        """Fläche mit einem Feld aus `schilder.py`. Ecken: unten links, unten rechts, oben rechts, oben links"""
        x, y, w, h = PLACE[name]
        u0, v0, u1, v1 = (x + 2) / SHEET, (y + 2) / SHEET, (x + w * rep - 2) / SHEET, (y + h - 2) / SHEET
        s.quad("fahrzeug_schild", p, [(u0 + dx, v1), (u1 + dx, v1), (u1 + dx, v0), (u0 + dx, v0)])

    def save(s, name):
        parts = []
        for mat, qs in s.v.items():
            pos = np.concatenate([q[0] for q in qs])
            nrm = np.concatenate([q[1] for q in qs])
            uv = np.concatenate([np.asarray(q[2], float) for q in qs])
            tri, o = [], 0
            for q in qs:
                tri += [(o, o + 1, o + 2)] + ([(o, o + 2, o + 3)] if len(q[0]) == 4 else [])
                o += len(q[0])
            # Unten staubig und dunkler
            ao = np.clip(0.72 + 0.28 * pos[:, 1] / 0.8, 0.72, 1)
            col = np.stack([ao, 0 * ao, 0.5 + 0 * ao, 0 * ao], -1)
            parts.append(Part(mat, pos, nrm, tri, uv, col))
        write(os.path.join(MODELS, f"fahrzeug_{name}.skraw"), parts)
        print(name, sum(len(p.tris) for p in parts), "Dreiecke")


def turn(axis, deg):
    c, s = np.cos(np.radians(deg)), np.sin(np.radians(deg))
    x, y, z = [[1, 0, 0], [0, c, -s], [0, s, c]], [[c, 0, s], [0, 1, 0], [-s, 0, c]], [[c, -s, 0], [s, c, 0], [0, 0, 1]]
    return np.array({"x": x, "y": y, "z": z}[axis])


def front(x0, x1, y0, y1, z):
    """Ecken einer Tafel, die nach -z schaut"""
    return [(x1, y0, z), (x0, y0, z), (x0, y1, z), (x1, y1, z)]
