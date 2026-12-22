"""Goldeinlage der Klinge: Linien, Zopf, Zeichen und Schnörkel als Textur"""

import bpy
import numpy as np
from lib import sstep
from orte import ROOT


def seg_d(X, Y, a, b):
    ax, ay = a
    dx, dy = b[0] - ax, b[1] - ay
    t = np.clip(((X - ax) * dx + (Y - ay) * dy) / (dx * dx + dy * dy), 0, 1)
    return np.hypot(X - ax - t * dx, Y - ay - t * dy)


TX0, TX1, TY = 0.0, 72.0, 1.6  # cm covered by the texture
W, H = 12288, 544
gold = np.zeros((H, W), np.float32)
height = np.zeros((H, W), np.float32)
dark = np.zeros((H, W), np.float32)
xs = (np.arange(W) + 0.5) / W * (TX1 - TX0) + TX0
ys = ((np.arange(H) + 0.5) / H * 2 - 1) * TY
X, Y = np.meshgrid(xs.astype(np.float32), ys.astype(np.float32))
px = (TX1 - TX0) / W


def cov(d):
    return np.clip(0.5 - d / px / 1.5, 0, 1)


def stroke(d, w, sl=np.s_[:, :], groove=0.028):
    """gold inlay stroke of half width w with a blackened groove around it"""
    g = cov(d - w)
    k = np.clip(cov(d - w - groove) - g, 0, 1)
    gold[sl] = np.maximum(gold[sl], g)
    dark[sl] = np.maximum(dark[sl] * (1 - g), k)
    height[sl] = np.where(
        d < w, np.sqrt(np.clip(1 - (d / w) ** 2, 0, 1)) * 0.9, np.where(d < w + groove, -1, height[sl])
    )


FULL_END = 62.0


def fuller_hw(x):  # half width of the fuller
    return 0.82 * np.sqrt(np.clip((FULL_END - x) / 3.2, 0, 1) * (2 - np.clip((FULL_END - x) / 3.2, 0, 1)))


def dia(cx, cy, r):
    return [
        ((cx, cy + r), (cx + r * 0.7, cy)),
        ((cx + r * 0.7, cy), (cx, cy - r)),
        ((cx, cy - r), (cx - r * 0.7, cy)),
        ((cx - r * 0.7, cy), (cx, cy + r)),
    ]


GL = [
    [((-0.2, -1), (-0.2, 1)), ((-0.2, 1), (0.4, 0.5)), ((-0.2, 0.3), (0.4, -0.2))],
    [((-0.4, -1), (-0.4, 1)), ((0.4, -1), (0.4, 1)), ((-0.4, 1), (0.4, 0.1)), ((0.4, 1), (-0.4, 0.1))],
    [((0, -1), (0, -0.38)), ((0, 0.38), (0, 1))] + dia(0, 0, 0.38),
    [((-0.3, -1), (-0.3, 1)), ((-0.3, 0.55), (0.35, 0)), ((0.35, 0), (-0.3, -0.55))],
    [((0, -1), (0, 1)), ((-0.4, 0.1), (0.4, 0.6)), ((-0.4, -0.6), (0.4, -0.1))],
    [((-0.3, -1), (-0.3, 1)), ((-0.3, 1), (0.3, 0.55)), ((0.3, 0.55), (-0.3, 0.1)), ((-0.3, 0.1), (0.35, -1))],
    [((-0.35, 1), (0.35, 0)), ((0.35, 0), (-0.35, -1)), ((-0.35, 0.35), (-0.35, -0.35))],
    [((-0.4, -1), (0, 1)), ((0, 1), (0.4, -1)), ((-0.22, -0.2), (0.22, -0.2))],
    [((-0.35, -1), (-0.35, 1)), ((0.35, -1), (0.35, 1)), ((-0.35, 0.35), (0.35, -0.35))],
    [((0, -1), (0, 0.3)), ((-0.4, 1), (0, 0.3)), ((0.4, 1), (0, 0.3)), ((-0.3, -0.4), (0.3, -0.4))],
]


def sep(cx, r=0.2):
    i0, i1 = np.searchsorted(xs, [cx - 0.6, cx + 0.6])
    s2 = np.s_[:, i0:i1]
    stroke(np.maximum(np.abs(X[s2] - cx) * 1.25 + np.abs(Y[s2]) - r, 0), 0.02, s2)
    for q in (0.42, -0.42):
        stroke(np.hypot(X[s2] - cx, Y[s2] - q), 0.045, s2)


def rand():
    """Randlinien: folgen der Hohlkehle und treffen sich dahinter in einer Spitze"""
    fh = 0.82 * np.sqrt(np.clip((FULL_END + 2.4 - xs) / 6, 0, 1) * (2 - np.clip((FULL_END + 2.4 - xs) / 6, 0, 1)))
    for off, w in ((0.17, 0.034), (0.30, 0.014)):
        d = np.abs(np.abs(Y) - (fh + off)[None])
        d = np.where(X > FULL_END + 2.35, 9, d)
        stroke(d.astype(np.float32), w)


def zopf():
    """Zopf aus drei Strängen, in seinen Augen Punkte"""
    P = 3.6
    a, b = np.searchsorted(xs, [7.2, 27.0])
    sl = np.s_[:, a:b]
    x = X[sl]
    y = Y[sl]
    A = 0.43
    env = sstep(7.2, 7.9, x) * sstep(27.0, 26.3, x)
    wd = 0.105
    D = []
    Z = []
    for k in range(3):
        th = 2 * np.pi * (x / P + k / 3)
        yk = A * env * np.sin(th)
        dy = A * env * 2 * np.pi / P * np.cos(th)
        D.append(np.abs(y - yk) / np.sqrt(1 + dy**2))
        Z.append(np.sin(2 * th + 0.0))
    D = np.stack(D)
    Z = np.stack(Z)
    order = np.argsort(Z, 0)
    g = np.zeros_like(x)
    k_ = np.zeros_like(x)
    h_ = np.zeros_like(x)
    for r in range(3):
        d = np.take_along_axis(D, order[r : r + 1], 0)[0]
        ins = cov(d - wd)
        outl = cov(d - wd - 0.035)
        g = g * (1 - outl) + ins
        k_ = np.maximum(k_ * (1 - ins), outl - ins)
        prof = np.sqrt(np.clip(1 - (d / wd) ** 2, 0, 1))
        prof -= 0.45 * np.exp(-((d / 0.022) ** 2))  # centre groove in every strand
        h_ = np.where(d < wd, prof, np.where(d < wd + 0.035, -1, h_))
    m = env > 0.02
    gold[sl] = np.maximum(gold[sl], np.clip(g, 0, 1) * m)
    dark[sl] = np.maximum(dark[sl], k_ * m)
    height[sl] = np.where((h_ != 0) & m, h_, height[sl])
    # dots in the eyes of the braid
    for i in range(40):
        cx = 7.2 + P / 12 + i * P / 6
        if cx > 26.6:
            break
        for sg in (1, -1):
            cy = sg * 0.60
            i0, i1 = np.searchsorted(xs, [cx - 0.3, cx + 0.3])
            s2 = np.s_[:, i0:i1]
            if i % 2 == (sg > 0):
                stroke(np.hypot(X[s2] - cx, Y[s2] - cy), 0.045, s2)


def zeichen():
    """Zeichen eines erfundenen Alphabets, dazwischen Rauten"""
    seq = [0, 5, 2, 7, 1, 3, 6, 8, 4, 9, 2, 0]
    cx = 30.6
    sep(28.3, 0.3)
    sep(7.15, 0.24)
    sep(26.95, 0.24)
    for i, gi in enumerate(seq):
        i0, i1 = np.searchsorted(xs, [cx - 0.8, cx + 0.8])
        s2 = np.s_[:, i0:i1]
        d = np.min(
            [seg_d(X[s2], Y[s2], (cx + p[0] * 0.72, p[1] * 0.52), (cx + q[0] * 0.72, q[1] * 0.52)) for p, q in GL[gi]],
            0,
        )
        stroke(d, 0.062, s2)
        cx += 1.12
        sep(cx, 0.1)
        cx += 1.12


def schnoerkel():
    """Schnörkel am Ende und Flammenzungen neben der Parierstange"""
    # flourish at the end
    i0, i1 = np.searchsorted(xs, [57.0, 71.5])
    s2 = np.s_[:, i0:i1]
    xx = X[s2]
    yy = np.abs(Y[s2])
    stroke(
        np.abs(yy - 0.24 * np.sin(np.clip((xx - 57.4) / 1.7, 0, 2) * np.pi) * (1 - (xx - 57.4) / 6))
        + np.where((xx < 57.4) | (xx > 60.8), 9, 0),
        0.04,
        s2,
    )
    stroke(
        np.maximum(yy - 0.07 * np.clip((70.5 - xx) / 6, 0, 1), 0) + np.where((xx < 64.9) | (xx > 70.5), 9, 0), 0.012, s2
    )
    sep(63.6, 0.2)
    # flame tongues outside of the border near the guard
    for i in range(16):
        c = 6.6 + i * 0.82
        r = 0.30 * (1 - i / 18)
        i0, i1 = np.searchsorted(xs, [c - 0.5, c + 1.0])
        s2 = np.s_[:, i0:i1]
        t = np.clip((np.abs(Y[s2]) - 1.14) / r, 0, 1)
        d = np.abs(X[s2] - c - 0.45 * t**1.6 * r / 0.3) - (1 - t) * 0.13
        stroke(np.maximum(np.maximum(d, 0), np.maximum(1.14 - np.abs(Y[s2]), np.abs(Y[s2]) - 1.14 - r)), 0.012, s2)


def bild():
    """Zeichnet alles und legt es als EXR ab: Rot Gold, Grün Höhe, Blau Schwärzung"""
    rand()
    zopf()
    zeichen()
    schnoerkel()
    img = bpy.data.images.new("blade_engraving", W, H, alpha=False, float_buffer=True)
    img.colorspace_settings.name = "Non-Color"
    buf = np.ones((H, W, 4), np.float32)
    buf[..., 0] = gold
    buf[..., 1] = height * 0.5 + 0.5
    buf[..., 2] = dark
    img.pixels.foreach_set(buf.ravel())
    img.filepath_raw = ROOT + "/cache/art/blade_engraving.exr"
    img.file_format = "OPEN_EXR"
    img.save()
    return img
