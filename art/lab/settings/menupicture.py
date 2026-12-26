import glob, sys
import numpy as np
from PIL import Image

FORM = np.dtype([("r", "<f4", 4), ("uv", "<f4", 4), ("c", "<f4", 4), ("c2", "<f4", 4)] + [
    ("radius", "<f4"), ("soft", "<f4"), ("kind", "<u4"), ("param", "<f4")])
LETTERING = np.asarray(Image.open("assets/font.png").convert("L"), np.float32) / 255
smooth = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))


def read(u, v):
    h, w = LETTERING.shape
    x, y = np.clip(u * w - 0.5, 0, w - 1.001), np.clip(v * h - 0.5, 0, h - 1.001)
    i, j = x.astype(int), y.astype(int)
    a, b = x - i, y - j
    q = lambda s, t: LETTERING[np.minimum(j + t, h - 1), np.minimum(i + s, w - 1)]
    return (q(0, 0) * (1 - a) + q(1, 0) * a) * (1 - b) + (q(0, 1) * (1 - a) + q(1, 1) * a) * b


def male(picture, i):
    H, W = picture.shape[:2]
    x, y, w, h = i["r"]
    pad = 0 if i["kind"] == 1 else i["soft"] + 1
    x0, x1 = max(int(np.floor(x - pad)), 0), min(int(np.ceil(x + w + pad)), W)
    y0, y1 = max(int(np.floor(y - pad)), 0), min(int(np.ceil(y + h + pad)), H)
    if x1 <= x0 or y1 <= y0:
        return
    px, py = np.meshgrid(np.arange(x0, x1) + 0.5 - x, np.arange(y0, y1) + 0.5 - y)
    c, target = i["c"], picture[y0:y1, x0:x1]
    if i["kind"] == 1:
        u = i["uv"][0] + (i["uv"][2] - i["uv"][0]) * px / w
        v = i["uv"][1] + (i["uv"][3] - i["uv"][1]) * py / h
        d = read(u, v)
        if min(d.shape) < 2:
            return
        g = np.gradient(d)
        f = np.maximum(np.abs(g[0]) + np.abs(g[1]), 1e-4)
        inside = (px >= 0) & (px <= w) & (py >= 0) & (py <= h)
        k = smooth(0.5 - f * 0.7, 0.5 + f * 0.7, d + i["param"]) * c[3] * inside
        s = smooth(0, 0.62, d) ** 2 * i["soft"] * (1 - k) * c[3] * inside
        target[:] = c[:3] * k[..., None] + target * (1 - k - s)[..., None]
        return
    hx, hy = w / 2, h / 2
    qx, qy = np.abs(px - hx) - hx + i["radius"], np.abs(py - hy) - hy + i["radius"]
    d = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - i["radius"]
    a = 1 - smooth(-0.7, max(i["soft"], 0.7), d)
    t = np.clip(px / max(w, 1), 0, 1)
    if i["kind"] == 2:
        t = np.clip(py / max(h, 1), 0, 1)
    if i["kind"] == 5:
        a = a * smooth(-0.7, 0.7, d + i["param"])
    if i["kind"] == 4:
        ax, ay, bx, by = i["uv"]
        q = np.clip(((px - ax) * (bx - ax) + (py - ay) * (by - ay)) / max((bx - ax) ** 2 + (by - ay) ** 2, 1e-4), 0, 1)
        a = 1 - smooth(-0.7, 0.7, np.hypot(px - ax - (bx - ax) * q, py - ay - (by - ay) * q) - i["radius"])
    if i["kind"] == 3:
        r = np.hypot(px - hx, py - hy) / hx
        w01 = (np.arctan2(px - hx, hy - py) / (2 * np.pi) + 1) % 1
        a = (1 - smooth(0.96, 1, r)) * smooth(i["radius"] / hx - 0.04, i["radius"] / hx, r) * (w01 <= i["param"])
    f = c + (i["c2"] - c) * t[..., None]
    a = (a * f[..., 3])[..., None]
    target[:] = f[..., :3] * a + target * (1 - a)


base = Image.open(sys.argv[1]).convert("RGB") if len(sys.argv) > 1 else Image.new("RGB", (1920, 1080), (70, 78, 74))
base = np.asarray(base.resize((1920, 1080)), np.float32) / 255
for f in sorted(glob.glob("cache/menu/*.ui")):
    b = base.copy()
    for i in np.fromfile(f, FORM):
        male(b, i)
    Image.fromarray((b.clip(0, 1) * 255 + 0.5).astype(np.uint8)).save(f[:-3] + ".png")
    print(f[:-3] + ".png")
