"""Laubbäume aus wenigen Karten: Linde, Pappel, Obstbaum, Busch, dazu die Textur eines Zweiges.
python art/labor/simulation/baeume.py"""

import os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from form import P, ZIEL, Form

N = 1024


def zweig():
    """Zweig mit Blättern auf durchsichtigem Grund, gegen den Rand dünner"""
    rng = np.random.default_rng(5)
    G = 2
    farbe = Image.new("RGB", (N * G, N * G), (52, 74, 24))
    alpha = Image.new("L", (N * G, N * G), 0)
    hoch = Image.new("L", (N * G, N * G), 90)
    df, da, dh = ImageDraw.Draw(farbe), ImageDraw.Draw(alpha), ImageDraw.Draw(hoch)
    blaetter = []
    for _ in range(620):
        w, r = rng.uniform(0, 2 * np.pi), 0.46 * np.sqrt(rng.random())
        r *= 0.82 + 0.18 * np.sin(w * 5 + 1)
        blaetter.append((rng.random(), np.array([0.5 + np.cos(w) * r, 0.5 + np.sin(w) * r]), w + rng.normal(0, 0.7)))
    for z, m, w in sorted(blaetter, key=lambda b: b[0]):
        l, b = rng.uniform(0.032, 0.05), rng.uniform(0.34, 0.46)
        d, q = np.array([np.cos(w), np.sin(w)]), np.array([-np.sin(w), np.cos(w)])
        t = np.linspace(0, 1, 9)
        form = np.sin(np.pi * t**0.8) * b * (1 - 0.25 * t)
        rand = np.concatenate(
            [
                m + np.outer((t - 0.5) * 2 * l, d) + np.outer(form * l * s, q)
                for s, t, form in ((1, t, form), (-1, t[::-1], form[::-1]))
            ]
        )
        p = [tuple(e) for e in rand * N * G]
        hell = 0.5 + 0.75 * z + rng.normal(0, 0.08)
        ton = rng.normal(0, 0.08)
        c = tuple(int(np.clip(v * hell, 0, 255)) for v in (84 * (1 + ton * 2), 116, 40 * (1 - ton)))
        df.polygon(p, fill=c), da.polygon(p, fill=255), dh.polygon(p, fill=int(90 + 150 * z))
        a, e = (m - d * l) * N * G, (m + d * l * 0.9) * N * G
        df.line([tuple(a), tuple(e)], fill=tuple(int(min(v * 1.35, 255)) for v in c), width=3)
    farbe, alpha, hoch = (b.resize((N, N), Image.LANCZOS) for b in (farbe, alpha, hoch))
    h = np.asarray(hoch.filter(ImageFilter.GaussianBlur(1.5)), np.float32) / 255
    gx, gy = np.gradient(h, axis=1) * 9, np.gradient(h, axis=0) * 9
    n = np.stack([-gx, -gy, np.ones_like(h)], -1)
    n = n / np.linalg.norm(n, axis=2, keepdims=True) * 0.5 + 0.5
    o = lambda k: os.path.join(ZIEL, "textures", P + "laub_" + k + ".png")
    farbe.save(o("base")), alpha.save(o("alpha")), hoch.save(o("height"))
    Image.fromarray((n * 255).astype(np.uint8)).save(o("norm"))
    ao = (0.75 + 0.25 * h) * 255
    Image.fromarray(np.stack([ao, np.full_like(ao, 165), np.zeros_like(ao)], -1).astype(np.uint8)).save(o("orm"))


def karte(f, mat, m, n, gross, rng, mitte, radius):
    """Zwei gebogene Vierecke, die um m liegen. Die Normalen zeigen aus der Krone, so liegt weiches Licht darauf"""
    n = n / np.linalg.norm(n)
    a = np.cross(n, [0, 1, 0.01])
    a /= np.linalg.norm(a)
    w = rng.uniform(0, 2 * np.pi)
    b = np.cross(n, a)
    a, b = a * np.cos(w) + b * np.sin(w), b * np.cos(w) - a * np.sin(w)
    pos = [m - a * gross + b * v * gross - n * gross * 0.28 for v in (-1, 1)] + [m + b * v * gross for v in (-1, 1)]
    pos += [m + a * gross + b * v * gross - n * gross * 0.28 for v in (-1, 1)]
    pos = np.array(pos)
    uv = [(0, 0), (0, 1), (0.5, 0), (0.5, 1), (1, 0), (1, 1)]
    nr = (pos - mitte) / radius + n * 0.5 + [0, 0.25, 0]
    nr /= np.linalg.norm(nr, axis=1, keepdims=True)
    tief = np.clip(np.linalg.norm((m - mitte) / radius), 0, 1)
    f.netz(
        mat,
        pos,
        nr,
        [[0, 2, 1], [1, 2, 3], [2, 4, 3], [3, 4, 5]],
        uv,
        var=rng.uniform(0.25, 0.8),
        ao=0.72 + 0.28 * tief,
        maske=0.6,
    )


def baum(seed, hoehe, stamm, krone, karten, gross, mat="laub"):
    """krone: Liste aus (Mitte, Halbachsen)"""
    f, rng = Form(seed), np.random.default_rng(seed)
    y0 = krone[0][0][1]
    neig = rng.normal(0, 0.15, 2)
    f.dreher(
        "rinde",
        [(stamm * 1.7, -0.4), (stamm * 1.05, 0.5), (stamm * 0.8, y0 * 0.7), (stamm * 0.45, y0 * 1.15)],
        7,
        deckel=False,
    )
    for m, r in krone:
        m = np.array(m, float) + [neig[0], 0, neig[1]]
        r = np.array(r, float)
        a, e = np.array([0, y0 * 0.55, 0]), m - [0, r[1] * 0.2, 0]
        q = np.cross(e - a, [0.3, 0.1, 1.0])
        q /= np.linalg.norm(q)
        for s in (q, -q):
            f.balken("rinde", a, e, stamm * 0.55, stamm * 0.5, s)
        n = int(karten * r.prod() ** (2 / 3) / sum(np.prod(k[1]) ** (2 / 3) for k in krone))
        for i in range(n):
            # Gleichmäßig auf der Kugel, meist außen
            h = 1 - 2 * (i + 0.5) / n
            w = i * 2.39996 + rng.normal(0, 0.2)
            d = np.array([np.sqrt(1 - h * h) * np.cos(w), h, np.sqrt(1 - h * h) * np.sin(w)])
            if d[1] < -0.75:
                continue
            t = 1 - 0.45 * rng.random() ** 2.5
            karte(
                f,
                mat,
                m + d * r * t,
                d / r + rng.normal(0, 0.25, 3) / r.mean(),
                gross * rng.uniform(0.75, 1.2),
                rng,
                m,
                r,
            )
    return f


if __name__ == "__main__":
    zweig()
    baum(
        1,
        11,
        0.32,
        [
            ((0, 6.6, 0), (3.6, 3.2, 3.6)),
            ((1.6, 5.0, 1.2), (2.4, 1.9, 2.4)),
            ((-1.7, 5.3, -0.8), (2.3, 2.0, 2.3)),
            ((0.2, 8.6, -0.3), (2.3, 1.9, 2.3)),
        ],
        230,
        1.15,
    ).schreibe("linde_0")
    baum(
        2,
        9,
        0.28,
        [((0.3, 5.6, 0), (3.2, 2.7, 3.0)), ((-1.5, 4.5, 1.1), (2.1, 1.7, 2.1)), ((1.7, 6.6, -0.8), (2.0, 1.7, 2.0))],
        190,
        1.1,
    ).schreibe("linde_1")
    baum(
        3,
        15,
        0.26,
        [((0, 5.0, 0), (1.5, 3.2, 1.5)), ((0.1, 9.0, 0), (1.35, 3.6, 1.35)), ((0, 12.8, 0.1), (0.8, 2.2, 0.8))],
        170,
        0.95,
    ).schreibe("pappel")
    baum(
        4, 4.4, 0.13, [((0, 2.9, 0), (1.5, 1.2, 1.5)), ((0.7, 3.5, 0.4), (1.0, 0.8, 1.0))], 80, 0.72, "laub_hell"
    ).schreibe("obst_0")
    baum(5, 3.8, 0.12, [((0.1, 2.5, 0), (1.35, 1.05, 1.3))], 60, 0.7, "laub_hell").schreibe("obst_1")
    baum(6, 1.6, 0.06, [((0, 0.7, 0), (1.0, 0.75, 1.0)), ((0.7, 0.55, 0.3), (0.7, 0.55, 0.7))], 34, 0.5).schreibe(
        "busch"
    )
