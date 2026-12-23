"""Bauten an der Strecke: Startbrücke, Boxen, Tribüne, Bremstafeln, Banden, Streckenposten, Pylone.
Vorn ist -z (zur Strecke), x läuft an ihr entlang, der Boden liegt bei 0; Fundamente reichen darunter."""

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
        at = lambda q: c + m @ (np.asarray(q, float) * h - np.sign(q) * 0)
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
    return np.array({"x": [[1, 0, 0], [0, c, -s], [0, s, c]], "y": [[c, 0, s], [0, 1, 0], [-s, 0, c]]}[axis])


def front(x0, x1, y0, y1, z):
    """Ecken einer Tafel, die nach -z schaut"""
    return [(x1, y0, z), (x0, y0, z), (x0, y1, z), (x1, y1, z)]


def truss(b, mat, a, c, wide, high, step=1.0):
    """Gitterträger längs x"""
    corner = [(y, z) for y in (0, high) for z in (-wide / 2, wide / 2)]
    for y, z in corner:
        b.tube(mat, (a[0], a[1] + y, a[2] + z), (c[0], c[1] + y, c[2] + z), 0.045, 8)
    n = max(1, round((c[0] - a[0]) / step))
    for i in range(n):
        x0, x1 = a[0] + (c[0] - a[0]) * i / n, a[0] + (c[0] - a[0]) * (i + 1) / n
        up = i % 2 == 0
        for z in (-wide / 2, wide / 2):
            b.tube(mat, (x0, a[1] + (0 if up else high), a[2] + z), (x1, a[1] + (high if up else 0), a[2] + z), 0.022, 6)
        for y in (0, high):
            b.tube(mat, (x0, a[1] + y, a[2] + (-1 if up else 1) * wide / 2), (x1, a[1] + y, a[2] + (1 if up else -1) * wide / 2), 0.022, 6)


def tor():
    """Startbrücke: 27 m weit, die Ampel hängt vorn"""
    b, W, H = Bau(), 13.5, 6.2
    for g in (-1, 1):
        for x, z in [(-0.45, -0.45), (0.45, -0.45), (0.45, 0.45), (-0.45, 0.45)]:
            b.tube("fahrzeug_weiss", (g * W + x, -0.4, z), (g * W + x, H + 1.1, z), 0.055, 10)
        for k in range(9):
            y = 0.2 + k * 0.8
            f = 1 if k % 2 else -1
            for z in (-0.45, 0.45):
                b.tube("fahrzeug_weiss", (g * W - 0.45 * f, y, z), (g * W + 0.45 * f, y + 0.8, z), 0.022, 6)
            for x in (-0.45, 0.45):
                b.tube("fahrzeug_weiss", (g * W + x, y, -0.45 * f), (g * W + x, y + 0.8, 0.45 * f), 0.022, 6)
        b.box("fahrzeug_beton", (g * W - 0.9, -0.8, -0.9), (g * W + 0.9, 0.16, 0.9), 0.03)
    truss(b, "fahrzeug_weiss", (-W + 0.45, H, 0), (W - 0.45, H, 0), 0.9, 1.1)
    for z, f in ((-0.56, 1), (0.56, -1)):
        b.box("fahrzeug_schwarz", (-9.7, H - 0.12, z - 0.04), (9.7, H + 1.78, z + 0.04))
        p = front(-9.6, 9.6, H - 0.05, H + 1.3, z - 0.043)
        q = front(-9.6, 9.6, H + 1.3, H + 1.7, z - 0.043)
        if f < 0:
            p, q = [[(-x, y, -zz) for x, y, zz in e] for e in (front(-9.6, 9.6, H - 0.05, H + 1.3, -z - 0.043), front(-9.6, 9.6, H + 1.3, H + 1.7, -z - 0.043))]
        b.sign("title", p)
        b.sign("check", q)
    # Fünf Paare roter Lampen; die Scheiben leuchten über das Material, die Anzeige des Rennens zeigt den Ablauf
    for z in (0.75,):
        b.box("fahrzeug_schwarz", (-1.9, H - 1.15, z - 0.12), (1.9, H - 0.2, z + 0.12), 0.03)
        for k in range(5):
            for y in (H - 0.46, H - 0.88):
                x = (k - 2) * 0.72
                b.tube("fahrzeug_schwarz", (x, y, z + 0.1), (x, y, z + 0.30), 0.17, 18, False)
                b.tube("fahrzeug_lamp_red", (x, y, z + 0.1), (x, y, z + 0.15), 0.145, 18)
    b.save("tor")


def boxen(n=8, wide=6.4):
    """Boxengebäude: Tore unten, darüber verglaster Gang mit auskragendem Dach"""
    b, L, D = Bau(), n * wide, 11.0
    b.box("fahrzeug_beton", (-L / 2 - 0.6, -1.6, -1.2), (L / 2 + 0.6, 0.06, D + 0.6), 0.02)
    b.box("fahrzeug_weiss", (-L / 2, 3.9, 0), (L / 2, 4.75, D), 0.02)
    b.box("fahrzeug_putz", (-L / 2, 0, D - 0.3), (L / 2, 3.9, D), 0.01)
    for i in range(n + 1):
        x = -L / 2 + i * wide
        b.box("fahrzeug_putz", (x - 0.3, 0, 0), (x + 0.3, 3.9, D), 0.02)
    for i in range(n):
        x = -L / 2 + i * wide + 0.3
        w = wide - 0.6
        shut = [0.0, 0.0, 0.62, 1.0, 0.0, 0.8, 0.0, 0.35][i % 8]
        y = 0.06 + (3.5 - 0.06) * shut
        if shut < 1:
            b.sign("rent", front(x, x + w, y, 3.5, 0.28))
            b.box("fahrzeug_schwarz", (x, y - 0.08, 0.24), (x + w, y, 0.34))
        b.box("fahrzeug_schwarz", (x, 3.5, 0.1), (x + w, 3.9, 0.5))
        # Innen: Regal, Werkbank, Reifenstapel
        b.box("fahrzeug_beton", (x, 0.0, 0.3), (x + w, 0.07, D - 0.3), 0.005)
        b.box("fahrzeug_schwarz", (x + 0.4, 0.07, D - 1.1), (x + w - 0.4, 1.0, D - 0.5))
        for k in range(4):
            for t in range(3):
                b.tube("fahrzeug_tyre", (x + 0.6, 0.08 + k * 0.29, 2.4 + t * 0.8), (x + 0.6, 0.35 + k * 0.29, 2.4 + t * 0.8), 0.34, 20)
        b.sign(f"box{i}", front(x + w / 2 - 0.36, x + w / 2 + 0.36, 3.97, 4.68, -0.012))
        b.sign(f"band{(i * 2 + 1) % 6}", front(x + 0.1, x + w / 2 - 0.6, 4.05, 4.6, -0.012), 0.5)
    # Obergeschoss
    b.box("fahrzeug_putz", (-L / 2, 4.75, 3.2), (L / 2, 5.6, D), 0.01)
    b.box("fahrzeug_glasdunkel", (-L / 2 + 0.1, 5.6, 3.35), (L / 2 - 0.1, 7.5, D - 0.1), 0.01)
    for i in range(int(L / 1.6) + 1):
        x = -L / 2 + 0.1 + (L - 0.2) * i / int(L / 1.6)
        b.box("fahrzeug_schwarz", (x - 0.035, 5.6, 3.28), (x + 0.035, 7.5, 3.4), 0.006)
    b.box("fahrzeug_weiss", (-L / 2 - 1.2, 7.5, 0.6), (L / 2 + 1.2, 7.86, D + 0.6), 0.05)
    # Geländer der Terrasse
    for i in range(int(L / 1.6) + 1):
        x = -L / 2 + 0.05 + (L - 0.1) * i / int(L / 1.6)
        b.tube("fahrzeug_stahl", (x, 4.7, 0.12), (x, 5.8, 0.12), 0.022, 6)
    for y in (5.05, 5.42, 5.8):
        b.tube("fahrzeug_stahl", (-L / 2 + 0.05, y, 0.12), (L / 2 - 0.05, y, 0.12), 0.022 if y > 5.7 else 0.01, 6)
    b.save("boxen")


def tribuene(L=44.0, rows=11):
    b = Bau()
    for k in range(rows):
        y, z = 1.1 + k * 0.42, k * 0.82
        b.box("fahrzeug_beton", (-L / 2, y - (0.5 if k else 2.6), z), (L / 2, y, z + 0.92), 0.012)
        for i in range(int(L / 0.52)):
            x = -L / 2 + 0.4 + i * 0.52
            if any(abs(x - g) < 0.75 for g in (-L / 4, L / 4)) or x > L / 2 - 0.3:
                continue
            mat = "fahrzeug_sitz_b" if (abs((x + L / 2) % 11 - 5.5) + k * 0.5) % 6 < 1.6 else "fahrzeug_sitz_a"
            b.box(mat, (x - 0.21, y + 0.38, z + 0.36), (x + 0.21, y + 0.43, z + 0.76), 0.015)
            b.box(mat, (x - 0.21, y + 0.43, z + 0.72), (x + 0.21, y + 0.80, z + 0.77), 0.015)
            b.box("fahrzeug_schwarz", (x - 0.03, y, z + 0.5), (x + 0.03, y + 0.38, z + 0.56), 0.004)
        for g in (-L / 4, L / 4):
            b.box("fahrzeug_beton", (g - 0.6, y, z + 0.5), (g + 0.6, y + 0.21, z + 0.92), 0.008)
    top, back = 1.1 + (rows - 1) * 0.42, rows * 0.82
    b.box("fahrzeug_beton", (-L / 2, -1.6, back + 0.1), (L / 2, top + 1.0, back + 0.35), 0.02)
    # Vorn: Bande unter den Plätzen, Geländer
    for i in range(int(L / 7.3)):
        x = -L / 2 + 0.1 + i * L / int(L / 7.3)
        b.sign(f"band{i % 6}", front(x, x + L / int(L / 7.3) - 0.2, 0.15, 1.02, -0.02))
    for y in (1.55, 2.0):
        b.tube("fahrzeug_stahl", (-L / 2, y, 0.06), (L / 2, y, 0.06), 0.022, 8)
    for i in range(int(L / 2) + 1):
        b.tube("fahrzeug_stahl", (-L / 2 + i * L / int(L / 2), 1.0, 0.06), (-L / 2 + i * L / int(L / 2), 2.0, 0.06), 0.022, 6)
    # Dach: Stützen hinten, Träger kragen nach vorn aus
    H = top + 4.6
    for i in range(7):
        x = -L / 2 + 0.4 + i * (L - 0.8) / 6
        b.box("fahrzeug_weiss", (x - 0.14, -1.6, back - 0.1), (x + 0.14, H, back + 0.2), 0.02)
        a = np.degrees(np.arctan2(1.3, back + 0.6))
        b.box("fahrzeug_weiss", (x - 0.1, H + 0.35, -0.7), (x + 0.1, H + 0.75, back + 0.4), 0.02, turn("x", a))
        b.tube("fahrzeug_weiss", (x, H - 2.6, back), (x, H + 0.5, back - 4.2), 0.07, 8)
    a = np.degrees(np.arctan2(1.3, back + 0.6))
    b.box("fahrzeug_dach", (-L / 2 - 0.4, H + 0.78, -1.0), (L / 2 + 0.4, H + 0.88, back + 0.7), 0.02, turn("x", a))
    b.save("tribuene")


def klein():
    for n in (150, 100, 50):
        b = Bau()
        for x in (-0.42, 0.42):
            b.tube("fahrzeug_stahl", (x, -0.5, 0.05), (x, 1.9, 0.05), 0.025, 8)
        b.box("fahrzeug_weiss", (-0.6, 0.35, 0), (0.6, 2.15, 0.03), 0.006)
        b.sign(f"brake{n}", front(-0.58, 0.58, 0.37, 2.13, -0.003))
        b.save(f"tafel{n}")
    for i in range(6):
        b = Bau()
        for x in (-2.6, 0, 2.6):
            b.tube("fahrzeug_stahl", (x, -0.5, 0.10), (x, 1.0, 0.10), 0.03, 8)
            b.tube("fahrzeug_stahl", (x, 0.85, 0.10), (x, -0.2, 0.75), 0.022, 6)
        b.box("fahrzeug_weiss", (-2.98, 0.12, 0), (2.98, 1.14, 0.04), 0.008)
        b.sign(f"band{i}", front(-2.96, 2.96, 0.14, 1.12, -0.003))
        b.save(f"bande{i}")
    b = Bau()
    b.box("fahrzeug_beton", (-1.5, -0.8, -1.2), (1.5, 0.12, 1.2), 0.03)
    for x in (-1.3, 1.3):
        for z in (-1.0, 1.0):
            b.tube("fahrzeug_stahl", (x, 0, z), (x, 2.5, z), 0.035, 8)
    b.box("fahrzeug_dach", (-1.6, 2.5, -1.4), (1.6, 2.58, 1.3), 0.02, turn("x", -4))
    b.box("fahrzeug_sitz_b", (-1.32, 0.3, -1.05), (1.32, 1.15, -1.0), 0.01)
    b.box("fahrzeug_sitz_b", (-1.35, 0.3, -1.0), (-1.3, 1.15, 1.0), 0.01)
    b.box("fahrzeug_sitz_b", (1.3, 0.3, -1.0), (1.35, 1.15, 1.0), 0.01)
    b.box("fahrzeug_stahl", (-0.5, 0.12, 0.2), (0.5, 0.55, 0.6), 0.02)
    b.save("posten")
    b = Bau()
    b.box("fahrzeug_schwarz", (-0.18, 0, -0.18), (0.18, 0.035, 0.18), 0.01)
    for k, mat in enumerate(("fahrzeug_pylon", "fahrzeug_weiss", "fahrzeug_pylon", "fahrzeug_weiss", "fahrzeug_pylon")):
        y0, y1 = 0.035 + k * 0.093, 0.035 + (k + 1) * 0.093
        r = lambda y: 0.135 - 0.115 * (y - 0.035) / 0.465
        t = np.linspace(0, 2 * np.pi, 21)
        for i in range(20):
            c = [np.array([np.cos(x), 0.24, np.sin(x)]) for x in t[i : i + 2]]
            p = [np.array([c[0][0] * r(y0), y0, c[0][2] * r(y0)]), np.array([c[0][0] * r(y1), y1, c[0][2] * r(y1)])]
            q = [np.array([c[1][0] * r(y0), y0, c[1][2] * r(y0)]), np.array([c[1][0] * r(y1), y1, c[1][2] * r(y1)])]
            b.v.setdefault(mat, []).append((np.array([p[0], p[1], q[1], q[0]]), np.array([c[0], c[0], c[1], c[1]]), [(0, 0)] * 4))
    b.save("pylon")


if __name__ == "__main__":
    todo = sys.argv[1:] or ["tor", "boxen", "tribuene", "klein"]
    for f in todo:
        globals()[f]()
