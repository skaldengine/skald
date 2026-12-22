"""Einzelne Dinge der Höhle: Scans, Stoffe, Tropfsteine, Drachengerippe, Tempelbauten. Aufruf über art/hoehle.py"""

import json, os, struct, numpy as np
from skraw import Part, write
from sdf import *
from sdf import mesh as netz
from hoehle_form import *

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPIEL = ROOT + "/games/hoehle/"
M = SPIEL + "models/"
GROB = float(os.environ.get("GROB", 1))


def lade(name):
    f = open(M + name + ".skraw", "rb")
    f.read(4)
    (k,) = struct.unpack("<I", f.read(4))
    h = json.loads(f.read(k))
    v, t = h["verts"], h["tris"]
    g = lambda d, n, c: np.frombuffer(f.read(n * c * np.dtype(d).itemsize), d).reshape(n, c)
    P, N, U, C, T = g("<f4", v, 3), g("<f4", v, 3), g("<f4", v, 2), g("u1", v, 4) / 255.0, g("<u4", t, 3)
    return P, N, U, C, T, np.frombuffer(f.read(t * 4), "<u4"), h["materials"]


def fest(name, f, lo, hi, h, mat="hoehle_stein", maske=None, R=(0.04, 0.12, 0.4, 1.0), grow=1.9, teile=()):
    """Abstandsfunktion → Modell mit Verdeckung in den Ecken. maske(p, n) = Anteil der zweiten Schicht"""
    P, N, T = netz(f, lo, hi, h * GROB, grow=grow)
    ao = np.ones(len(P), F)
    for r in R:
        ao *= 0.55 + 0.45 * np.clip(ev(f, P + N * r) / r, 0, 1) ** 0.8
    m = np.zeros(len(P)) if maske is None else np.clip(maske(P, N), 0, 1)
    write(
        M + name + ".skraw",
        [Part(mat, P, N, T, None, np.stack([ao.clip(0.2, 1), 0 * ao, 0.5 + 0.5 * noise(P, 1.1, 2), m], -1)), *teile],
    )


def alt(p, k=1.0, s=0):
    """Verwitterung: ausgewaschen, bestoßen, rissig"""
    n = noise(p, 1.3, 4, 0.55, s)
    r = np.abs(noise(p, 0.9, 3, 0.5, s + 3))
    return k * (
        0.045 * n
        + 0.012 * noise(p, 6, 3, 0.5, s)
        + 0.05 * st(0.035, 0, r) * st(-0.1, 0.3, noise(p, 0.4, 2, 0.5, s + 5))
    )


def fleck(f=0.7, a=0.0, b=0.5):
    return lambda P, N: st(a, b, noise(P, f, 3))


# ---------------------------------------------------------------- Scans und Stoffe
def scans():
    """Aus eingefärbten Teilstoffen der Einfuhr wird je einer, große Texturen kleiner Dinge halbieren"""
    from PIL import Image

    Image.MAX_IMAGE_PIXELS = None
    for n, mat, neu in (
        ("wirbel", "hoehle_wirbel", "hoehle_wirbel"),
        ("raeucher", "hoehle_raeucher", "hoehle_raeucher"),
        ("fluegelwesen", "hoehle_fluegelwesen", "hoehle_fluegelwesen"),
        ("buddha", "hoehle_buddha", "hoehle_buddha"),
        ("versammlung", "hoehle_versammlung", "hoehle_versammlung"),
        ("paradies", "hoehle_paradies", "hoehle_paradies"),
    ):
        P, N, U, C, T, m, mats = lade("hoehle_" + n)
        lo, hi = P.min(0), P.max(0)
        q = (lo + hi) / 2
        q[1] = q[1] if n == "wirbel" else lo[1]
        write(M + neu + ".skraw", [Part(mat, P - q, N, T, U, C)])
        print("   ", neu, (hi - lo).round(2))
    kleiner()


def kleiner():
    """4k auf 2k, wo man den Unterschied nie sieht. Erst daneben schreiben, dann tauschen: die Dateien können mit dem
    Hauptprojekt verknüpft sein"""
    from PIL import Image

    Image.MAX_IMAGE_PIXELS = None
    for n in ("wirbel", "raeucher", "buddha", "versammlung", "paradies", "marble_cliff_05"):
        for k in ("base", "norm", "orm", "height"):
            f = SPIEL + f"textures/hoehle_{n}_{k}.png"
            b = Image.open(f)
            if b.size[0] > 2048:
                b = b.resize((2048, 2048 * b.size[1] // b.size[0]), Image.LANCZOS)
                b.save(f + ".neu", "PNG", compress_level=1)
                os.replace(f + ".neu", f)
                print("   ", n, k, b.size, flush=True)


def stoffe():
    """materials.toml = Stoffe der Klamm + Höhle. In der eigenen Werkstatt nur, was die Szene braucht, sonst lädt die
    Engine alle Texturen"""
    import re

    K = open(os.path.join(ROOT, "..", "..", "games/klamm/materials.toml"), encoding="utf8").read()
    H = open(ROOT + "/art/hoehle_stoffe.toml", encoding="utf8").read()
    teile = {}
    for t in re.split(r"(?m)^(?=\[)", K + "\n" + H):
        if t.startswith("["):
            teile[t[1 : t.index("]")]] = t.rstrip() + "\n"
    S = open(SPIEL + "scenes/hoehle.toml", encoding="utf8").read()
    G = open(SPIEL + "game.toml", encoding="utf8").read()
    namen = set(re.findall(r'model = "(\w+)"', S)) | set(re.findall(r'"(\w+)"', G[G.index("preload") :])) | {"wanderer"}
    auf = set()
    for n in namen:
        for p in (M, ROOT + "/cache/art/models/"):
            if os.path.exists(p + n + ".skraw"):
                with open(p + n + ".skraw", "rb") as f:
                    f.read(4)
                    (k,) = struct.unpack("<I", f.read(4))
                    auf |= set(json.loads(f.read(k))["materials"])
                break
    fehlt = auf - set(teile)
    print("Stoffe", len(auf), "fehlt", fehlt)
    open(SPIEL + "materials.toml", "w", encoding="utf8", newline="\n").write(
        "\n".join(t for n, t in teile.items() if n in auf)
    )


# ---------------------------------------------------------------- Tropfsteine
def stein():
    sint = lambda P, N: 0.55 + 0.6 * noise(P, (0.6, 0.1, 0.6), 3, 0.5, 7)

    def zapfen(name, L, r, s, h, viele):
        q = np.random.default_rng(s)
        K = [(0, 0, L, r)] + [
            (q.normal(0, r * 1.1), q.normal(0, r * 1.1), L * q.uniform(0.25, 0.75), r * q.uniform(0.3, 0.65))
            for _ in range(viele - 1)
        ]

        def f(p):
            d = None
            y = -p[:, 1]
            for i, (x, z, l, R) in enumerate(K):
                t = np.clip(y / l, 0, 1)
                rr = (
                    R
                    * ((1 - t) ** 0.8 * (0.62 + 0.5 * np.exp(-t * 7)) + 0.02)
                    * (1 + 0.07 * np.sin(y * 5.1 / (0.35 + R) + 2.5 * noise(p, 0.5, 2, 0.5, i)))
                )
                e = np.sqrt((p[:, 0] - x - 0.12 * R * np.sin(y * 0.9 / R)) ** 2 + (p[:, 2] - z) ** 2) - rr
                a = np.arctan2(p[:, 2] - z, p[:, 0] - x)
                e = np.maximum((e + 0.07 * R * np.sin(a * 7 + 6 * noise(p, 0.8, 2)) * (1 - t)) * 0.8, y - l)
                d = e if d is None else smin(d, e, 0.5 * r)
            return np.maximum(d + 0.10 * r * noise(p, (0.9 / r, 0.35 / r, 0.9 / r), 4, 0.5, s), p[:, 1] - 0.6 * r)

        fest(
            name,
            f,
            (-r * 3.4, -L - 0.3, -r * 3.4),
            (r * 3.4, r * 0.7, r * 3.4),
            h,
            "hoehle_sinter",
            sint,
            R=(0.1, 0.3, 0.9),
            grow=2.4,
        )

    for a in (
        ("hoehle_zapfen0", 5.0, 0.75, 1, 0.055, 4),
        ("hoehle_zapfen1", 7.5, 0.8, 2, 0.06, 6),
        ("hoehle_zapfen2", 3.0, 0.55, 3, 0.045, 8),
        ("hoehle_zapfen3", 6.0, 1.3, 4, 0.07, 9),
        ("hoehle_zapfen4", 9.0, 1.15, 5, 0.075, 3),
    ):
        zapfen(*a)

    def vorhang(p):
        """Sinterfahne: dünne gewellte Platte"""
        x, y, z = p.T
        z = z - 0.55 * np.sin(x * 1.25) - 0.22 * np.sin(x * 3.3 + 1)
        u = -y
        l = 3.4 + 1.3 * noise(np.stack([x, 0 * u, 0 * u], 1), 0.8, 3) - 0.35 * np.abs(x)
        d = (
            np.abs(z)
            - 0.10
            - 0.18 * np.exp(-np.maximum(u, 0) * 1.2)
            - 0.06 * np.abs(np.sin(x * 6 + 2 * noise(p, 0.6, 2)))
        ) * 0.6
        return np.maximum(np.maximum(np.maximum(d, (u - l) * 0.7), y - 0.4), np.abs(x) - 3.4) + 0.03 * noise(
            p, (2.5, 0.7, 2.5), 3
        )

    fest(
        "hoehle_vorhang",
        vorhang,
        (-3.6, -5.4, -1.4),
        (3.6, 0.6, 1.4),
        0.05,
        "hoehle_sinter",
        sint,
        R=(0.1, 0.3, 0.9),
        grow=2.6,
    )

    def stumpf(name, H, r, s, h):
        q = np.random.default_rng(s)
        K = [(0, 0, H, r)] + [
            (q.normal(0, r * 1.3), q.normal(0, r * 1.3), H * q.uniform(0.2, 0.6), r * q.uniform(0.35, 0.7))
            for _ in range(4)
        ]

        def f(p):
            d = None
            y = p[:, 1]
            for i, (x, z, l, R) in enumerate(K):
                t = np.clip(y / l, 0, 1)
                rr = (
                    R
                    * (0.55 * (1 - t) ** 0.35 + 0.55 * np.exp(-t * 5) + 0.05)
                    * (1 + 0.10 * np.sin(y * 7 / (0.4 + R) + i))
                )
                e = np.maximum((np.hypot(p[:, 0] - x, p[:, 2] - z) - rr) * 0.75, y - l)
                d = e if d is None else smin(d, e, 0.4 * r)
            return np.maximum(d + 0.08 * r * noise(p, 1.3 / r, 4, 0.5, s), -y - 0.5 * r)

        fest(
            name,
            f,
            (-r * 4, -0.5 * r, -r * 4),
            (r * 4, H + 0.2, r * 4),
            h,
            "hoehle_sinter",
            sint,
            R=(0.1, 0.3, 0.9),
            grow=2.4,
        )

    stumpf("hoehle_stumpf0", 2.6, 0.8, 11, 0.05)
    stumpf("hoehle_stumpf1", 4.6, 1.0, 12, 0.06)


# ---------------------------------------------------------------- Drache
def gerippe():
    from hoehle_zier import rohr

    kn = lambda p, k=1.0: (
        k
        * (
            0.05 * noise(p, 0.9, 4, 0.5, 2)
            + 0.018 * noise(p, 4, 3, 0.5, 4)
            + 0.05 * st(0.04, 0, np.abs(noise(p, (1.1, 0.5, 1.1), 3, 0.5, 9))) * st(0, 0.3, noise(p, 0.5, 2, 0.5, 6))
        )
    )
    sm = lambda P, N: 0.75 * st(-0.1, 0.5, noise(P, 0.6, 4, 0.5, 12)) + 0.3 * st(-0.2, -0.9, N[:, 1])

    def sym(p):
        q = p.copy()
        q[:, 0] = np.abs(q[:, 0])
        return q

    # Schädel: blickt nach −z, 9 m lang, Ursprung am Halsansatz
    def oben(p):
        q = sym(p)
        d = ell(q, (0, 0.45, -1.2), (1.55, 1.25, 1.9))
        d = smin(
            d,
            limb(
                q,
                (0, 0.55, -2.0),
                (0, -0.15, -8.2),
                [(0, 1.25), (0.35, 0.86), (0.7, 0.66), (0.9, 0.72), (1, 0.48)],
                ((0, 1, 0), 0.80),
            ),
            0.6,
        )
        d = smin(
            d, limb(q, (0.55, 0.95, -1.0), (0.42, 0.55, -7.6), [(0, 0.42), (0.4, 0.28), (0.85, 0.30), (1, 0.14)]), 0.35
        )  # Nasenrücken
        d = smin(
            d,
            poly(
                q,
                [(1.25, 0.75, -0.6), (1.65, 1.25, -1.9), (1.45, 1.15, -3.2), (0.9, 0.62, -4.4)],
                [0.40, 0.46, 0.34, 0.16],
            ),
            0.25,
        )  # Brauenwulst
        d = smin(
            d,
            poly(
                q,
                [(1.0, -0.35, -4.6), (1.62, -0.45, -3.1), (1.95, -0.35, -1.5), (1.7, 0.1, -0.2)],
                [0.26, 0.26, 0.32, 0.30],
            ),
            0.18,
        )  # Jochbogen
        d = smin(
            d, limb(q, (0.62, -0.55, -3.2), (0.40, -0.58, -7.9), [(0, 0.30), (0.5, 0.27), (1, 0.24)]), 0.2
        )  # Zahnleiste
        for a, b, L in (
            ((1.5, 0.9, -0.1), (2.7, 1.2, 1.6), 0.30),
            ((1.75, 0.2, 0.1), (3.1, -0.1, 1.5), 0.26),
            ((1.5, -0.45, 0.1), (2.5, -1.1, 1.3), 0.22),
            ((0.0, 1.6, -0.4), (0, 2.5, 1.0), 0.24),
        ):
            d = smin(d, cone(q, a, b, L * 1.3, 0.03), 0.22)
        # Geweih: Hauptstange schwingt nach hinten oben, zwei Sprossen
        d = smin(
            d,
            poly(
                q,
                [(0.85, 1.35, -0.7), (1.35, 2.3, 0.3), (2.0, 3.1, 1.7), (2.5, 4.3, 2.9), (2.6, 5.8, 3.5)],
                [0.42, 0.34, 0.27, 0.19, 0.04],
            ),
            0.25,
        )
        d = smin(d, poly(q, [(1.7, 2.75, 1.0), (1.4, 3.7, 0.7), (1.5, 4.6, 0.9)], [0.23, 0.15, 0.03]), 0.15)
        d = smin(d, poly(q, [(2.3, 3.7, 2.35), (3.1, 4.3, 2.5), (3.7, 5.1, 2.9)], [0.19, 0.12, 0.03]), 0.12)
        # Augen, Schläfenfenster, Nase, Gaumen
        d = smax(d, -ell(q, (1.42, 0.42, -2.55), (0.62, 0.50, 0.78)), 0.16)
        d = smax(d, -ell(q, (1.55, 0.45, -0.75), (0.55, 0.55, 0.62)), 0.16)
        d = smax(d, -ell(q, (0.80, 0.15, -4.9), (0.40, 0.30, 0.95)), 0.14)
        d = smax(d, -ell(q, (0.46, 0.22, -7.55), (0.24, 0.24, 0.55)), 0.1)
        d = smax(d, -limb(q, (0, -0.95, -1.8), (0, -0.85, -7.6), [(0, 0.85), (0.6, 0.46), (1, 0.28)]), 0.15)
        d = smax(d, -ball(q, (0, -0.1, 0.9), 0.55), 0.12)
        return d + kn(p)

    def unten(p):
        q = sym(p)
        d = limb(
            q,
            (1.62, 0.05, -0.6),
            (0.36, -0.12, -7.7),
            [(0, 0.36), (0.25, 0.42), (0.6, 0.33), (0.9, 0.30), (1, 0.22)],
            ((1, 0, 0), 0.62),
        )
        d = smin(d, poly(q, [(1.62, 0.1, -0.5), (1.6, 0.75, -1.6), (1.35, 0.1, -2.7)], [0.26, 0.16, 0.2]), 0.2)
        d = smin(d, limb(q, (0.36, -0.15, -7.3), (0, -0.2, -7.75), [(0, 0.28), (1, 0.26)]), 0.2)
        d = smin(d, poly(q, [(0.25, -0.4, -7.6), (0.12, -1.0, -7.8)], [0.2, 0.04]), 0.15)
        return d + kn(p)

    R = rot("x", -27)
    kiefer = lambda p: unten((p - V(0, -0.65, -0.6)) @ R + V(0, 0, -0.6))

    def zaehne(hoch):
        raus = []
        q = np.random.default_rng(5)
        for i in range(15):
            t = i / 14
            z = -3.1 - 4.9 * t
            x = 0.66 - 0.24 * t
            L = (
                0.42 + 0.5 * np.exp(-(((t - 0.82) / 0.09) ** 2)) + 0.28 * np.exp(-(((t - 0.45) / 0.15) ** 2))
            ) * q.uniform(0.75, 1.12)
            if q.random() < 0.12:
                continue
            for sx in (-1, 1):
                raus.append(
                    (
                        (sx * x, -0.62 if hoch else 0.12, z),
                        (sx * (x + 0.10), (-0.62 - L) if hoch else 0.12 + L * 0.85, z + 0.12),
                        0.13 + 0.05 * L,
                    )
                )
        for sx in (-1, 1):
            raus.append(
                (
                    (sx * 0.18, -0.55 if hoch else 0.05, -8.15 if hoch else -7.7),
                    (sx * 0.2, -1.05 if hoch else 0.5, -8.25 if hoch else -7.8),
                    0.12,
                )
            )
        t = np.linspace(-0.25, 1, 7)[:, None]
        B = []
        for a, b, r in raus:
            a, b = np.array(a), np.array(b)
            B.append(
                rohr(
                    a + (b - a) * t + np.array([0, 0, 0.25]) * t**2 * np.linalg.norm(b - a) * 0.6,
                    r * np.array([1, 1, 0.98, 0.88, 0.70, 0.42, 0.02]),
                    9,
                    "hoehle_zahn",
                    (0.95, 0, 0.5, 0),
                )
            )
        o = np.cumsum([0] + [len(b.pos) for b in B])
        return Part(
            "hoehle_zahn",
            np.vstack([b.pos for b in B]),
            np.vstack([b.nrm for b in B]),
            np.vstack([b.tris + a for b, a in zip(B, o)]),
            None,
            np.vstack([b.col for b in B]),
        )

    zo, zu = zaehne(True), zaehne(False)
    zu.pos = ((zu.pos - V(0, 0, -0.6)) @ R.T + V(0, -0.65, -0.6)).astype("f4")
    zu.nrm = zu.nrm @ R.T
    fest(
        "hoehle_schaedel",
        lambda p: np.minimum(oben(p), kiefer(p)),
        (-4.2, -5.6, -8.8),
        (4.2, 6.2, 4.2),
        0.034,
        "hoehle_knochen",
        sm,
        R=(0.05, 0.15, 0.5, 1.2),
        teile=[zo, zu],
    )
    # Rippen: x nach außen, Bogen nach unten
    for i, (L, b) in enumerate(((5.6, 0.9), (4.2, 0.8))):
        w = np.linspace(0.15, 2.75, 12)
        pts = np.stack([np.sin(w) * L * 0.42, -(1 - np.cos(w)) * L * 0.42 * b, 0.25 * np.sin(w * 1.3) * L * 0.2], 1)
        r = np.interp(np.linspace(0, 1, 12), [0, 0.08, 0.3, 0.8, 1], [0.24, 0.19, 0.17, 0.13, 0.05]) * L / 5
        fest(
            f"hoehle_rippe{i}",
            lambda p: poly(p * V(1, 1, 0.72), pts * V(1, 1, 0.72), list(r)) + kn(p, 0.5),
            (-0.5, pts[:, 1].min() - 0.4, -0.6),
            (pts[:, 0].max() + 0.4, 0.5, 1.2),
            0.03,
            "hoehle_knochen",
            sm,
            R=(0.05, 0.15),
        )


# ---------------------------------------------------------------- Tempelbauten
def lotus(p, c, r, h, n=12):
    q = p - np.array(c, F)
    a = np.arctan2(q[:, 2], q[:, 0])
    R = (
        r
        * (1 + 0.13 * np.abs(np.cos(a * n / 2)))
        * np.interp(q[:, 1] / h, [0, 0.35, 0.75, 1], [1.0, 1.12, 0.92, 0.72]).astype(F)
    )
    return np.maximum(np.maximum(np.hypot(q[:, 0], q[:, 2]) - R, -q[:, 1]), q[:, 1] - h) * 0.8


def acht(p, r):
    return np.maximum(np.maximum(np.abs(p[:, 0]), np.abs(p[:, 2])), (np.abs(p[:, 0]) + np.abs(p[:, 2])) * 0.7071) - r


def saeule(p, H=7.0, r=0.42):
    y = p[:, 1]
    d = np.maximum(acht(p, r * (1 - 0.10 * y / H)), np.abs(y - H / 2) - H / 2)
    d = smin(d, lotus(p, (0, 0.32, 0), r * 1.55, 0.55), 0.04)
    d = np.minimum(d, box(p, (0, 0.16, 0), (r * 1.95, 0.17, r * 1.95), 0.03))
    for h in (1.35, H * 0.55, H - 1.35):
        d = smin(d, torus(p, (0, h, 0), r * 0.98, 0.09), 0.05)
    a = np.arctan2(p[:, 2], p[:, 0])
    d = d - 0.05 * st(0.75, 1, np.sin(a * 2 + y * 2.6)) * st(1.5, 1.8, y) * st(
        H - 1.5, H - 1.8, y
    )  # Wolkenband windet sich empor
    d = smin(d, lotus(p * V(1, -1, 1), (0, -(H - 0.62), 0), r * 1.75, 0.5), 0.04)
    for w, h in ((r * 2.4, H - 0.42), (r * 3.7, H - 0.12)):
        d = np.minimum(
            d, np.minimum(box(p, (0, h, 0), (w, 0.13, 0.24), 0.03), box(p, (0, h, 0), (0.24, 0.13, w), 0.03))
        )
    return d + alt(p)


def bau():
    fest("hoehle_saeule", saeule, (-1.8, -0.05, -1.8), (1.8, 7.15, 1.8), 0.034, maske=fleck())

    def gebaelk(p):
        """Gebälk mit Kragarmen und Ziegeldach, ein Joch von 6 m entlang x. Die Wand liegt bei +z"""
        x, y, z = p.T
        d = box(p, (0, 0.28, 0), (3.0, 0.28, 0.38), 0.03)
        d = np.minimum(d, box(p, (0, 0.72, -0.1), (3.0, 0.12, 0.55), 0.02))
        q = np.stack([np.abs((x + 3) % 1 - 0.5), y, z], 1)
        for c, h in (((0, 1.0, -0.45), (0.13, 0.16, 0.55)), ((0, 1.28, -0.75), (0.32, 0.11, 0.16))):
            d = np.minimum(d, box(q, c, h, 0.02))
        d = np.minimum(d, box(p, (0, 1.5, -0.75), (3.0, 0.10, 0.14), 0.02))
        s = y - 1.75 - (z + 1.75) * 0.52 - 0.038 * (z + 1.75) ** 2
        zi = np.abs(((x + 3) / 0.30) % 1 - 0.5) * 0.30
        dach = (
            np.maximum(
                np.maximum(
                    np.abs(s)
                    - 0.10
                    - 0.085 * np.sqrt(np.clip(1 - (zi / 0.095) ** 2, 0, 1))
                    - 0.025 * np.abs(np.sin(z * 7)),
                    np.abs(z) - 1.75,
                ),
                np.abs(x) - 3.0,
            )
            * 0.75
        )
        return np.minimum(np.minimum(d, dach), box(p, (0, 3.92, 1.62), (3.0, 0.26, 0.2), 0.06)) + alt(p, 0.8, 2)

    fest("hoehle_gebaelk", gebaelk, (-3.05, -0.05, -1.95), (3.05, 4.3, 1.95), 0.036, maske=fleck())

    def nische(p):
        """Flammenbogen mit Pfosten, darin Platz für eine Figur. 4 m breit, 6 m hoch, Öffnung nach −z"""
        x, y, z = p.T
        b = 1.45 * np.sqrt(np.clip(1 - np.clip((y - 3.0) / 2.0, 0, 1) ** 1.7, 0, 1))
        innen = np.maximum(np.abs(x) - b, y - 5.0)
        d = np.maximum(
            box(p, (0, 3.05, 0), (2.15, 3.05, 0.75), 0.06), -np.maximum(np.maximum(innen * 0.8, 0.62 - y), z - 0.45)
        )
        d = np.minimum(d, np.maximum(np.maximum(np.abs(innen) - 0.10, np.abs(z + 0.80) - 0.12), 0.62 - y) * 0.8)
        d = np.minimum(
            d,
            np.maximum(
                np.maximum(np.abs(innen - 0.34 - 0.10 * np.sin(y * 7 + np.abs(x) * 3)) - 0.05, np.abs(z + 0.78) - 0.07),
                0.9 - y,
            )
            * 0.7,
        )
        d = np.minimum(d, saeule(np.stack([np.abs(x) - 1.85, y, z + 0.72], 1), 5.2, 0.20))
        d = np.minimum(d, box(p, (0, 5.75, -0.35), (2.3, 0.22, 0.75), 0.04))
        return np.minimum(d, box(p, (0, 0.31, -0.25), (2.3, 0.31, 0.95), 0.05)) + alt(p, 0.7, 4)

    fest("hoehle_nische", nische, (-2.8, -0.05, -1.6), (2.8, 6.3, 0.85), 0.034, maske=fleck())

    def bruestung(p):
        x, y, z = p.T
        d = np.minimum(box(p, (0, 0.12, 0), (2.0, 0.13, 0.24), 0.03), box(p, (0, 1.02, 0), (2.0, 0.09, 0.13), 0.04))
        q = np.stack([np.abs(np.abs(x) - 1.0), y, z], 1)
        d = np.minimum(d, box(q, (1.0, 0.62, 0), (0.15, 0.62, 0.15), 0.03))
        d = smin(d, ell(q, (1.0, 1.42, 0), (0.15, 0.24, 0.15)), 0.05)
        loch = np.hypot(np.abs((x / 0.5) % 1 - 0.5) * 0.5, y - 0.58) - 0.15
        return np.minimum(d, np.maximum(box(p, (0, 0.56, 0), (2.0, 0.34, 0.06), 0.01), -loch)) + alt(p, 0.5, 6)

    fest("hoehle_bruestung", bruestung, (-2.2, -0.05, -0.35), (2.2, 1.75, 0.35), 0.022, maske=fleck(0.9))
    a, b = TREPPE

    def treppe(p):
        """15 Stufen zur Arena, in der Mitte ausgetreten, seitlich Wangen"""
        x, y, z = p.T
        t = np.floor((z - b) / (a - b) * STUFEN)
        hs = 3 / STUFEN
        ls = (a - b) / STUFEN
        tief = 0.035 * np.exp(-((x / 1.7) ** 2)) * (1 + 0.5 * noise(p, 0.8, 2))
        o = lambda k: np.maximum(y - np.clip(k + 1, 0, STUFEN) * hs + tief, (b + k * ls) - z)
        d = np.minimum(np.minimum(o(t), o(t - 1)), o(t + 1))
        d = np.maximum(np.maximum(d, z - 27.2), np.maximum(np.abs(x) - 3.9, -y - 1.0))
        w = np.maximum(
            np.maximum(np.abs(np.abs(x) - 4.25) - 0.42, (y - 3 * np.clip((z - b) / (a - b), 0, 1) - 0.42) * 0.85),
            np.maximum(np.maximum(b - 0.35 - z, z - 27.2), -y - 1.0),
        )
        return np.minimum(d, w - 0.03) + alt(p, 0.6, 8)

    fest(
        "hoehle_treppe",
        treppe,
        (-4.9, -0.9, 20.3),
        (4.9, 3.6, 27.3),
        0.042,
        maske=lambda P, N: st(0.1, 0.6, noise(P, 0.5, 3)) * (N[:, 1] > 0.6),
    )

    def tor(p):
        """Zwei Pfeiler mit Halbsäulen, geschwungener Sturz; lichte Weite 6,2 m, Höhe 7.9 m"""
        x, y, z = p.T
        q = np.stack([np.abs(x), y, z], 1)
        d = box(q, (4.35, 4.2, 0), (0.85, 4.3, 1.0), 0.06)
        for c, h in (((4.35, 0.55, 0), (1.10, 0.65, 1.25)), ((4.35, 7.4, 0), (1.10, 0.35, 1.25))):
            d = np.minimum(d, box(q, c, h, 0.07))
        d = np.minimum(d, saeule(q - V(3.75, 0, -1.25), 7.6, 0.34))
        s = 8.6 + 0.022 * x * x
        for dy, hy, bx, bz in ((0, 0.62, 6.6, 1.05), (0.95, 0.26, 7.3, 1.45), (1.45, 0.16, 6.9, 1.2)):
            d = np.minimum(
                d, np.maximum(np.maximum(np.abs(y - s - dy) - hy, np.abs(x) - bx), np.abs(z) - bz) * 0.9 - 0.04
            )
        return np.minimum(
            d,
            np.maximum(
                np.maximum(np.abs(np.abs(q[:, 0] - 4.35) - 0.55) - 0.05, np.abs(y - 4.2) - 2.4),
                np.abs(np.abs(z) - 1.0) - 0.07,
            ),
        ) + alt(p, 0.9, 9)

    fest("hoehle_tor", tor, (-7.6, -0.05, -1.9), (7.6, 11.6, 1.8), 0.048, maske=fleck(0.6))

    def sockel(p):
        y = p[:, 1]
        d = np.minimum(box(p, (0, 0.13, 0), (0.72, 0.16, 0.72), 0.04), box(p, (0, 0.92, 0), (0.66, 0.12, 0.66), 0.04))
        d = np.minimum(d, np.maximum(acht(p, 0.44 + 0.22 * np.abs(y / 0.95 - 0.5)), np.abs(y - 0.5) - 0.5))
        return smin(d, lotus(p, (0, 0.26, 0), 0.58, 0.22), 0.03) + alt(p, 0.5, 12)

    fest("hoehle_sockel", sockel, (-0.85, -0.05, -0.85), (0.85, 1.1, 0.85), 0.018, maske=fleck(1.2))

    def thron(p):
        """Sechs Stufen, Sitz, hohe Rückwand mit Flammenrand und Sonnenrad. Blick nach −z"""
        d = None
        for i in range(6):
            e = box(p, (0, 0.16 + 0.32 * i, 0.3 * i), (7.4 - 0.75 * i, 0.165, 5.4 - 0.62 * i), 0.03)
            d = e if d is None else np.minimum(d, e)
        q = p - V(0, 1.92, 1.2)
        x, y, z = q.T
        k = np.stack([np.abs(x), y, z], 1)
        for c, h in (
            ((0, 0.5, 0.5), (1.9, 0.5, 1.1)),
            ((0, 1.05, 0.45), (1.7, 0.10, 1.0)),
            ((1.95, 0.95, 0.4), (0.28, 0.95, 1.05)),
        ):
            d = np.minimum(d, box(k, c, h, 0.05))
        d = smin(d, ell(k, (1.95, 2.0, -0.45), (0.36, 0.36, 0.5)), 0.08)
        b = 2.35 * np.sqrt(np.clip(1 - np.clip((y - 2.6) / 4.6, 0, 1) ** 1.6, 0, 1))
        s = np.maximum(np.abs(x) - b - 0.16 * np.sin(y * 5 + np.abs(x) * 2), y - 7.2)
        d = np.minimum(d, np.maximum(np.maximum(s * 0.75, -y), np.abs(z - 1.75) - 0.38))
        d = np.maximum(d, -np.maximum(np.maximum(np.abs(x) - b + 0.42, y - 6.7) * 0.8, np.abs(z - 1.30) - 0.16))
        rr = np.hypot(x, y - 3.9)
        w = np.arctan2(y - 3.9, x)
        d = np.minimum(d, np.maximum(np.abs(rr - 1.15) - 0.10, np.abs(z - 1.42) - 0.13))
        return np.minimum(
            d,
            np.maximum(
                np.maximum(np.abs(np.sin(w * 8)) * rr * 0.12 - 0.035, np.abs(rr - 1.75) - 0.42), np.abs(z - 1.42) - 0.10
            ),
        ) + alt(p, 0.8, 14)

    fest("hoehle_thron", thron, (-7.6, -0.05, -5.6), (7.6, 9.4, 5.8), 0.05, maske=fleck(0.6))

    def bruecke(p):
        """Steinsteg über den Wasserring, 8,4 m entlang z, Oberkante auf 0, flacher Bogen darunter, Randsteine"""
        x, y, z = p.T
        tief = 0.03 * np.exp(-((x / 1.4) ** 2)) * (1 + noise(p, 0.7, 2))
        d = np.maximum(
            np.maximum(np.abs(x) - 3.3, np.abs(z) - 4.2), np.maximum(y + tief, -y - 0.55 - 1.5 * (z / 4.2) ** 2)
        )
        q = np.abs((z + 4.2) % 1.4 - 0.7)
        d = d + 0.03 * st(0.05, 0.0, 0.7 - q) * (np.abs(y) < 0.3)
        e = p.copy()
        e[:, 0] = np.abs(x) - 3.12
        return np.minimum(d, box(e, (0, 0.02, 0), (0.24, 0.22, 4.2), 0.05)) + alt(p, 0.7, 21)

    fest(
        "hoehle_bruecke",
        bruecke,
        (-3.6, -2.6, -4.4),
        (3.6, 0.5, 4.4),
        0.042,
        maske=lambda P, N: st(0.0, 0.5, noise(P, 0.5, 3)) * (N[:, 1] > 0.6),
    )

    def rahmen(p):
        """Rahmen für die Reliefs, lichte Öffnung 3,36 × 1,62 m, Mitte unten im Ursprung, Blick nach −z"""
        x, y, z = p.T
        q = np.stack([np.abs(x), y, z], 1)
        d = np.minimum(
            box(p, (0, 0.86, 0.20), (1.95, 1.1, 0.14), 0.03), box(q, (1.80, 0.84, 0.02), (0.14, 0.98, 0.20), 0.03)
        )
        d = np.minimum(d, box(p, (0, -0.10, -0.02), (2.1, 0.14, 0.26), 0.04))
        d = np.minimum(d, box(p, (0, 1.80, -0.04), (2.12, 0.12, 0.30), 0.03))
        d = np.minimum(d, box(p, (0, 1.99, -0.10), (2.3, 0.08, 0.38), 0.03))
        u = np.stack([(x % 0.42) - 0.21, y, z], 1)
        return np.minimum(d, np.maximum(box(u, (0, 1.68, -0.12), (0.07, 0.07, 0.16), 0.02), np.abs(x) - 1.9)) + alt(
            p, 0.45, 31
        )

    fest("hoehle_rahmen", rahmen, (-2.4, -0.3, -0.6), (2.4, 2.15, 0.45), 0.024, maske=fleck(1.1))
    # Trümmer: Säulenstück, Quader
    D90 = rot("z", 90)
    fest(
        "hoehle_truemmer0",
        lambda p: np.maximum(saeule(p @ D90.T + V(0, 3.2, 0)), np.abs(p[:, 0] + 0.5 * noise(p, 0.8, 3)) - 1.5),
        (-2.0, -0.8, -0.8),
        (2.0, 0.8, 0.8),
        0.03,
        maske=fleck(),
    )
    fest(
        "hoehle_truemmer1",
        lambda p: (
            np.maximum(
                box(p, (0, 0.4, 0), (0.95, 0.42, 0.62), 0.05), (p @ V(0.6, 0.5, 0.62)) - 0.75 + 0.25 * noise(p, 1.2, 4)
            )
            + alt(p, 1.3, 3)
        ),
        (-1.1, -0.1, -0.8),
        (1.1, 0.95, 0.8),
        0.026,
        maske=fleck(),
    )


def koepfe():
    """Köpfe der Erleuchteten; die Leiber sind Scans ohne Kopf. Einer liegt gestürzt im Wasser"""
    from hoehle_kopf import kopf

    riss = lambda p, k: (
        k
        * (
            0.010 * noise(p, 3.1, 4, 0.55, 4)
            + 0.034 * st(0.030, 0, np.abs(noise(p, 1.1, 3, 0.5, 6))) * st(0, 0.25, noise(p, 0.9, 2, 0.5, 7))
        )
    )
    flechte = lambda P, N: (
        0.8 * st(0.05, 0.5, noise(P, 1.6, 4, 0.55, 9)) + 0.4 * st(0.4, 0.9, N[:, 1]) * st(-0.1, 0.3, noise(P, 2.5, 3))
    )
    fest(
        "hoehle_kopf",
        lambda p: kopf(p) + riss(p, 1.0),
        (-1.0, -1.7, -1.15),
        (1.0, 1.6, 1.25),
        0.0125,
        "hoehle_kopfstein",
        flechte,
        R=(0.015, 0.05, 0.15, 0.4),
    )
    n = V(-0.62, 0.70, 0.35)
    n /= np.linalg.norm(n)
    fest(
        "hoehle_kopf_gefallen",
        lambda p: np.maximum(
            np.maximum(kopf(p) + riss(p, 1.5), p @ n - 0.92 + 0.16 * noise(p, 1.5, 4)),
            -1.12 - p[:, 1] + 0.12 * noise(p, 1.7, 4, 0.5, 3),
        ),
        (-1.0, -1.4, -1.15),
        (1.0, 1.6, 1.25),
        0.0115,
        "hoehle_kopfstein",
        flechte,
        R=(0.015, 0.05, 0.15, 0.4),
    )
    P, N, U, C, T, m, mats = lade("hoehle_buddha")
    Pk, Nk, _, Ck, Tk, _, _ = lade("hoehle_kopf")
    k = 0.180
    w = np.radians(-9)
    D = np.array([[1, 0, 0], [0, np.cos(w), -np.sin(w)], [0, np.sin(w), np.cos(w)]])
    write(
        M + "hoehle_buddha_ganz.skraw",
        [
            Part("hoehle_buddha", P, N, T, U, C),
            Part("hoehle_kopfstein", Pk @ D.T * k + V(0, 1.685, 0.045), Nk @ D.T, Tk, None, Ck),
        ],
    )  # Haupt größer als am Menschen und leicht geneigt: von unten gesehen stimmt es


def zier():
    import hoehle_zier

    hoehle_zier.zier()
