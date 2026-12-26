import os
import numpy as np
from PIL import Image, ImageFilter

TARGET = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "tests", "lab", "lights")
N = 1024


def rose():
    s = 2
    y, x = np.mgrid[0 : N * s, 0 : N * s] / (N * s / 2) - 1
    r, w = np.hypot(x, y), np.arctan2(y, x)
    glass = np.zeros((N * s, N * s, 3))
    lead = np.zeros_like(r)
    colours = np.array(
        [
            [0.95, 0.10, 0.05],
            [0.06, 0.16, 0.95],
            [1.0, 0.55, 0.06],
            [0.05, 0.62, 0.35],
            [0.55, 0.08, 0.75],
            [1, 0.86, 0.55],
        ]
    )
    chance = np.random.default_rng(2)

    def wreath(r0, r1, n, offset, pick):
        nonlocal glass, lead
        k = (w / (2 * np.pi) * n + offset) % n
        i, f = np.floor(k).astype(int), k % 1 - 0.5
        m = (r > r0) & (r < r1)
        t = (r - r0) / (r1 - r0)
        width = np.sqrt(np.clip(1 - (2 * t - 1) ** 2, 0, 1)) * 0.46
        inside = np.abs(f) < width
        bright = chance.uniform(0.75, 1.0, n)[i][..., None]
        a, b = colours[pick[0]], colours[pick[1]]
        c = np.where(inside[..., None], np.where((i % 2 == 0)[..., None], a, b), colours[pick[2]]) * bright
        glass = np.where(m[..., None], c, glass)
        rand = np.abs(np.abs(f) - width) * 2 * np.pi * r / n
        lead = np.maximum(lead, m * (rand < 0.007))
        lead = np.maximum(lead, m * (np.abs(np.abs(f) - 0.5) * 2 * np.pi * r / n < 0.006))
        for q in (r0, r1):
            lead = np.maximum(lead, np.abs(r - q) < 0.009)

    wreath(0.0, 0.16, 6, 0, (2, 5, 0))
    wreath(0.16, 0.44, 12, 0.5, (1, 0, 2))
    wreath(0.44, 0.60, 24, 0, (3, 2, 1))
    wreath(0.60, 0.93, 12, 0, (0, 1, 4))
    glass[r > 0.93] = 0
    grain = np.array(
        Image.fromarray((chance.uniform(0, 1, (N // 8, N // 8)) * 255).astype(np.uint8)).resize((N * s, N * s), 3)
    )
    glass *= 0.78 + 0.22 * (grain / 255)[..., None]
    glass[lead > 0] = 0
    b = (np.clip(glass, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8)
    Image.fromarray(b).resize((N, N), 3).filter(ImageFilter.GaussianBlur(0.8)).save(
        os.path.join(TARGET, "light_rose.png")
    )


def foliage():
    r = np.random.default_rng(7)
    b = Image.new("L", (N, N), 255)
    from PIL import ImageDraw

    d = ImageDraw.Draw(b)
    for _ in range(26):
        x, y, w = r.uniform(0, N), r.uniform(0, N), r.uniform(0, 2 * np.pi)
        for _ in range(40):
            x, y, w = x + np.cos(w) * 13, y + np.sin(w) * 13, w + r.normal(0, 0.16)
            a, l = w + r.choice([-1, 1]) * r.uniform(0.5, 1.2), r.uniform(26, 58)
            p = [
                (x + np.cos(a) * l * t + np.cos(a + 1.57) * l * q, y + np.sin(a) * l * t + np.sin(a + 1.57) * l * q)
                for t, q in ((0, 0), (0.3, 0.2), (0.7, 0.16), (1, 0), (0.7, -0.16), (0.3, -0.2))
            ]
            d.polygon(p, fill=0)
            d.line([(x, y), (x + np.cos(w) * 14, y + np.sin(w) * 14)], fill=0, width=5)
    b.filter(ImageFilter.GaussianBlur(3)).convert("RGB").save(os.path.join(TARGET, "light_foliage.png"))


def fluter():
    v, h = np.arange(0, 181, 5), np.arange(0, 91, 15)
    z = []
    for a in h:
        q = np.cos(np.radians(a)) ** 2
        core = np.exp(-((v / 9.0) ** 2)) * 2600
        flight = np.exp(-(((v - 42) / 15.0) ** 2)) * (400 + 1400 * q) + 260 * np.exp(-((v / 34.0) ** 2))
        ring = 420 * np.exp(-(((v - 21) / 3.2) ** 2))
        z.append(np.where(v < 90, core + flight + ring, 0))
    t = "IESNA:LM-63-2002\n[TEST] calculated, no real luminaire\n[MANUFAC] Skald\nTILT=NONE\n"
    t += f"1 -1 1 {len(v)} {len(h)} 1 2 0.1 0.1 0\n1 1 60\n"
    line = lambda r: "\n".join(" ".join(f"{x:g}" for x in r[i : i + 10]) for i in range(0, len(r), 10)) + "\n"
    t += line(v) + line(h) + "".join(line(np.round(r, 1)) for r in z)
    open(os.path.join(TARGET, "light_fluter.ies"), "w").write(t)


if __name__ == "__main__":
    os.makedirs(TARGET, exist_ok=True)
    rose()
    foliage()
    fluter()
