"""Was `skald new --kind metroidvania` außer der Höhle braucht: python scripts/flat_art/depths.py <Spielordner>.
Schreibt neben den Bildern aus cave.py die Figuren aus foes.py und das Folgende nach sprites/, dazu die Stacheln."""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

import cave
import foes
import hero
from core import fbm, grid, image, noise, normals, pick, ramp, save, sheet

VIOLET = ramp("1d1033 4a1f6e 8a3fb0 cf7be0 ffd6ff")
BLOOD = ramp("2a0b1e 6b1436 b3264a ee5a5c ffc2a8")
STONE = ramp("120e1f 1f1b36 302d52 494a74 6d7299 9aa3bd")
RUNE = ramp("0e3a4a 1f8fa6 6fe6e0 e8fffb")

SPIKES = """
[tile.spikes]
key = "^"
at = [0, 4]
or = [[1, 4]]
tags = ["spikes"]
"""


def slash(n=4, w=44, h=52):
    """Hieb: eine Sichel, die nach unten durchzieht und sich auflöst. Ihre Mitte ist die Hand"""
    cs, gs = [], []
    x, y = grid(w, h)
    for i in range(n):
        px, py = x - 13, y - h / 2
        r, a = np.hypot(px, py * 1.15), np.degrees(np.arctan2(-py, px))
        head = (55, -10, -62, -75)[i]
        tail = (95, 80, 30, -30)[i]
        k = np.clip((a - head) / (tail - head), 0, 1.01)
        thick = (4.5, 7.5, 6.0, 2.2)[i] * np.sin(np.clip(1.02 - k, 0, 1) ** 0.6 * np.pi * 0.62)
        on = (k < 1) & (a > head) & (r < 24) & (r > 24 - thick)
        v = 1 - k * 0.75 - (24 - r) / 16
        col = pick(ramp("4a7fb0 9cd2ea e2fbff ffffff"), v)
        cs.append(image(col, on))
        gs.append(image(col * (0.9 - 0.18 * i), on))
    return sheet(cs), None, sheet(gs)


def spikes(seed, s=16):
    """Splitter, an denen man sich schneidet"""
    x, y = grid(s, s)
    v, hei = np.full((s, s), -1.0), np.zeros((s, s))
    rng = np.random.default_rng(seed)
    for i in range(5):
        fx, tall, lean = 1.6 + i * 3.2, rng.uniform(8, 13.5), rng.uniform(-0.18, 0.18)
        up = s - y
        t = x - fx - lean * up
        half = 1.9 * (1 - up / tall)
        on = (np.abs(t) < half) & (up < tall)
        v = np.where(on, np.where(t < 0, 0.72, 0.38) + up / tall * 0.25, v)
        hei = np.where(on, 2 - np.abs(t), hei)
    return image(pick(BLOOD, v), v >= 0), image(normals(hei, 1.0), 1.0)


def veil(n=6, w=16, h=48):
    """Schleier, durch den nur kommt, wer schnell genug ist"""
    cs, gs = [], []
    x, y = grid(w, h)
    for i in range(n):
        p = i / n
        shift = np.sin(y / 48 * np.pi * 4 + p * 2 * np.pi) * 1.6
        k = np.abs(x - w / 2 - shift) / 6
        flow = noise(x / 3 + np.sin(y / 9), y / 6 + p * 8, 8, 5)
        v = 0.85 - k * 0.5 + (flow - 0.5) * 0.9
        on = (k < 1) & (v > 0.28)
        col = pick(VIOLET, v)
        cs.append(image(col, np.where(on, 0.45 + 0.5 * v, 0)))
        gs.append(image(col * 0.8, on))
    return sheet(cs), None, sheet(gs)


def relics(s=20):
    """Drei Zeichen in einem Licht: Klaue, Flügel, Pfeil"""
    x, y = grid(s, s)
    cx, cy = x - s / 2, y - s / 2
    claw = np.zeros((s, s), bool)
    for k in (-3.2, 0, 3.2):
        t = cy / 6
        claw |= (np.abs(cx - k - 1.8 * t * t + 0.8) < 1.05 * (1.15 - np.abs(t))) & (np.abs(t) < 1)
    wing = np.zeros((s, s), bool)
    for i, long in enumerate((7.5, 6, 4)):
        yy = -3 + i * 2.6
        px = np.abs(cx)
        wing |= (px > 0.8) & (px < long) & (np.abs(cy - yy + px * 0.42) < 1.15)
    dash = np.zeros((s, s), bool)
    for k in (-4.5, -0.5, 3.5):
        dash |= (np.abs(cx - k + np.abs(cy) * 0.9) < 1.25) & (np.abs(cy) < 4.6)
    cs, gs, r = [], [], np.hypot(cx, cy)
    for shape, tone in ((claw, BLOOD), (wing, RUNE), (dash, VIOLET)):
        ring = (r > 8.0) & (r < 9.3)
        v = np.where(shape, 0.95 - cy * 0.012, np.where(ring, 0.62, 0.12))
        on = r < 9.4
        cs.append(image(pick(tone, v), on))
        gs.append(image(pick(tone, v) * np.where(shape | ring, 1.0, 0.12)[..., None], on))
    return sheet(cs), None, sheet(gs)


def altar(w=30, h=14):
    """Sockel mit einer Rune"""
    x, y = grid(w, h)
    c = np.abs(x - w / 2)
    on = (y < 4) & (c < 11.5) | (y >= 4) & (y < 11) & (c < 8.5) | (y >= 11) & (c < 13)
    v = 0.66 - x / w * 0.32 + (fbm(x / 3, y / 2, 3, 0, 4) - 0.5) * 0.4 + (y < 1.2) * 0.2 - (np.abs(y - 4) < 1) * 0.25
    rune = (np.abs(c + np.abs(y - 7.5) - 2.6) < 0.8) & (y > 4)
    col = pick(STONE, v)
    col[rune] = RUNE[2]
    hei = np.where(y < 4, 3.0, np.where(y < 11, 1.5, 3.4))
    return image(col, on), image(normals(hei, 0.8), 1.0), image(np.where(rune[..., None], RUNE[2], 0), rune)


def heart(s=14):
    """Herz aus Kristall"""
    x, y = grid(s, s)
    a, b = (x - s / 2) / 5.6, (s / 2 + 0.2 - y) / 5.6
    f = (a * a + b * b - 0.72) ** 3 - a * a * b**3 * 1.6
    on = f < 0
    v = 0.52 - a * 0.3 + b * 0.28 + ((a + b * 0.6 > -0.35) & (a + b * 0.6 < -0.1)) * 0.3
    col = pick(BLOOD, v)
    return image(col, on), image(normals(np.where(on, 3 - (a * a + b * b) * 2, 0), 0.9), 1.0), image(col * 0.55, on)


def slab(w=16, h=48):
    """Steintor, das von oben kommt"""
    x, y = grid(w, h)
    edge = np.minimum(np.minimum(x, w - x), np.minimum(y, h - y))
    v = 0.58 - x / w * 0.25 + (fbm(x / 4, y / 4, 3, 0, 12) - 0.5) * 0.45
    v = np.where(edge < 2, v + 0.12, v) - (np.abs(edge - 2.5) < 0.6) * 0.25
    crack = np.abs(noise(x / 5, y / 7, 0, 7) - 0.5) < 0.02
    v = np.where(crack, 0.08, v)
    col, g = pick(STONE, v), np.zeros((h, w), bool)
    for yy in (12, 24, 36):
        g |= np.abs(np.abs(x - w / 2) + np.abs(y - yy) - 2.6) < 0.8
    col[g] = BLOOD[3]
    n = normals(np.where(edge < 2, 3.0, 1.8), 0.8)
    return image(col, 1.0), image(n, 1.0), image(np.where(g[..., None], BLOOD[3], 0), g)


def tiles(folder):
    """Stacheln auf zwei freie Plätze der Kacheln legen"""
    for i in (0, 1):
        for end, part in zip(("", "_n"), spikes(i + 3)):
            f = folder / f"cave{end}.png"
            img = np.asarray(Image.open(f).convert("RGBA"), float) / 255
            img[64:80, i * 16 : i * 16 + 16] = part
            save(f, img)
    with open(folder / "cave.toml", "a", encoding="utf8", newline="\n") as f:
        f.write(SPIKES)


def main(game):
    game = Path(game)
    cave.main(game)
    out = game / "sprites"
    f, clips = hero.all_poses()
    # Ein Hieb ist eine Haltung mehr, die Klinge kommt aus `slash`
    clips["strike"] = {"frames": f"{len(f)}-{len(f) + 1}", "speed": 9}
    f += [hero.pose(lean=3.4, legs=((-4, 0), (3.6, 0)), wind=0.9, phase=i / 2, squash=1.2, hem=2.4) for i in (0, 1)]
    three = [sheet([p[i] for p in f], 8) for i in range(3)]
    cave.put(out, "hero", three, "cell = [32, 32]\nfoot = [16, 31]\n" + cave.clip_text(clips))
    # Was dieses Spiel nicht zeigt
    for name in ("hero", "pane", "shaft", "ember", "crate"):
        for old in (out / "cave").glob(name + "*"):
            old.unlink()
    cut = '[clip.idle]\nframes = "0-3"\nspeed = 24\nonce = true'
    cave.put(out, "slash", slash(), "cell = [44, 52]\nfoot = [13, 26]\n" + cut)
    cave.put(out, "veil", veil(), 'cell = [16, 48]\n[clip.idle]\nframes = "0-5"\nspeed = 9')
    three = "".join(f"[clip.{n}]\nframes = [{i}]\n" for i, n in enumerate(("claws", "wings", "dash")))
    cave.put(out, "relic", relics(), "cell = [20, 20]\nfoot = [10, 10]\n" + three)
    cave.put(out, "altar", altar())
    cave.put(out, "heart", heart(), "foot = [7, 7]")
    cave.put(out, "slab", slab())
    foes.write(out)
    tiles(game / "tiles")


if __name__ == "__main__":
    main(sys.argv[1])
