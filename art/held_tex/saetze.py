"""Sätze mit beliebigem Seitenverhältnis speichern"""

import os

import numpy as np

import textures as X
from sdf import F
from textures import srgb


def platt(name, c, h, rough, metal, size, depth, ao=0.7, N=None, mask=None):
    """Satz mit beliebigem Seitenverhältnis speichern. N = fertige Tangentennormalen (h, b, 2) statt Ableitung"""
    from PIL import Image
    from scipy.ndimage import gaussian_filter as gf

    H, B = h.shape
    os.makedirs(X.OUT, exist_ok=True)
    k = depth / size * B / 2
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k
    gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * k
    nx, ny = -gx, -gy
    if N is not None:
        nx, ny = nx + N[..., 0], ny + N[..., 1]
    l = 1 / np.sqrt(nx * nx + ny * ny + 1)
    o = 0
    for r, w in ((3, 0.8), (10, 0.9), (28, 0.6)):
        o = o + w * np.clip((gf(h, r, mode="wrap") - h) * depth / size * B / (r * 1.6), 0, 1)
    o = np.clip(1 - o * 0.75 * ao, 0.12, 1)
    f = lambda a: np.broadcast_to(np.asarray(a, F), (H, B))
    b8 = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    P = lambda s: os.path.join(X.OUT, name + "_" + s + ".png")
    d = np.random.RandomState(1).uniform(-0.5, 0.5, (H, B, 1)) / 255
    Image.fromarray(b8(srgb(c) + d)).save(P("base"), compress_level=1)
    Image.fromarray(b8(np.stack([nx * l * 0.5 + 0.5, ny * l * 0.5 + 0.5, np.ones_like(nx)], -1))).save(
        P("norm"), compress_level=1
    )
    Image.fromarray(b8(np.stack([o, f(rough), f(metal)], -1))).save(P("orm"), compress_level=1)
    Image.fromarray(b8(h)).save(P("height"), compress_level=1)
    if mask is not None:
        Image.fromarray(b8(f(mask))).save(P("mask"), compress_level=1)
