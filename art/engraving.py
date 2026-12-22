"""Klingen-Gravur aus der EXR-Maske: Textursatz „engraving“ (r Goldeinlage, g Glut-Maske, b dunkle Rille) mit echtem
Relief.
blender -b --python art/engraving.py"""

import bpy, os, numpy as np, struct, zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = ROOT + "/cache/art/textures/engraving_"
im = bpy.data.images.load(ROOT + "/cache/art/blade_engraving.exr")
W, H = im.size
a = np.empty(W * H * 4, np.float32)
im.pixels.foreach_get(a)
a = a.reshape(H, W, 4)
t = (np.arange(512) + 0.5) / 512 * H - 0.5
i = t.astype(int).clip(0, H - 2)
a = a[i] * (1 - (t - i))[:, None, None] + a[i + 1] * (t - i)[:, None, None]
H = 512
a = a.astype(np.float32)  # Zweierpotenz


def png(name, a):
    a = (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)[::1]
    h, w, c = a.shape
    raw = np.concatenate([np.zeros((h, 1), np.uint8), a.reshape(h, -1)], 1).tobytes()
    ch = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    open(OUT + name + ".png", "wb").write(
        b"\x89PNG\r\n\x1a\n"
        + ch(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, {1: 0, 3: 2, 4: 6}[c], 0, 0, 0))
        + ch(b"IDAT", zlib.compress(raw, 4))
        + ch(b"IEND", b"")
    )


P = 16384 - W
a = np.pad(a, ((0, 0), (0, P), (0, 0)))
a[:, W:, 1] = 0.5
gold, h, dark = a[..., 0], a[..., 1], a[..., 2]
xc = (np.arange(16384) + 0.5) / 16384 * 96
y = ((np.arange(H) + 0.5) / H * 2 - 1) * 1.6
ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
glow = dark * ss(0.86, 0.78, np.abs(y))[:, None] * ss(27.4, 29, xc)[None]
enc = lambda x: np.where(x <= 0.0031308, x * 12.92, 1.055 * np.clip(x, 1e-9, 1) ** (1 / 2.4) - 0.055)
png("base", enc(np.stack([gold, glow, dark], -1)))
z = (h - 0.5) * 2 * 0.00042
px = 0.96 / 16384
gx = np.gradient(z, px, axis=1)
gy = np.gradient(z, 0.032 / H, axis=0)
n = np.stack([-gx, -gy, np.ones_like(gx)], -1)
n /= np.linalg.norm(n, axis=-1)[..., None]
png("norm", n * 0.5 + 0.5)
png("orm", np.stack([1 - dark * 0.7, 0.16 + 0.4 * dark, 1 - dark * 0.9], -1))
png("height", h[..., None])
print("Gravur", a.shape)
