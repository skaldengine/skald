"""Schnelles Bild ohne Grafikkarte"""

import numpy as np

from sdf import F, V, ln
from .strahlen import Strahl, verdeckung

FARBE = np.array(
    [
        (0.40, 0.27, 0.15),
        (0.62, 0.55, 0.42),
        (0.04, 0.035, 0.03),
        (0.30, 0.19, 0.10),
        (0.30, 0.30, 0.32),
        (0.35, 0.24, 0.15),
        (0.75, 0.55, 0.22),
        (0.5, 0.5, 0.5),
    ],
    F,
)


def zeig(P, N, T, datei, kam, ziel, fov=30, B=900, H=900, farbe=None, ao=10, licht=(-0.55, 0.75, -0.6)):
    """Schnelles Bild ohne Grafikkarte: Sonne mit Schatten, Himmel mit Verdeckung, Glanz. farbe je Ecke (N,3)"""
    from PIL import Image

    S = Strahl(P, T)
    k = V(*kam)
    z = V(*ziel) - k
    z /= np.linalg.norm(z)
    x = np.cross(z, V(0, 1, 0))
    x /= np.linalg.norm(x)
    y = np.cross(x, z)
    a, b = np.meshgrid((np.arange(B) + 0.5 - B / 2) / (H / 2), -(np.arange(H) + 0.5 - H / 2) / (H / 2))
    t = np.tan(np.radians(fov / 2))
    d = (z + x * (a.ravel() * t)[:, None] + y * (b.ravel() * t)[:, None]).astype(F)
    d /= ln(d)[:, None]
    f, i, w = S.treffer(np.broadcast_to(k, d.shape), d)
    m = i >= 0
    p = k + d[m] * f[m, None]
    n = (N[T[i[m]]] * w[m][..., None]).sum(1)
    n /= ln(n)[:, None]
    n = np.where(((n * d[m]).sum(1) > 0)[:, None], -n, n)
    c = np.full((len(p), 3), 0.5, F) if farbe is None else (np.asarray(farbe, F)[T[i[m]]] * w[m][..., None]).sum(1)
    l = V(*licht)
    l /= np.linalg.norm(l)
    s = S.treffer(p + n * 0.0006, np.broadcast_to(l, p.shape), 2.0)[0] >= 1.99
    o = verdeckung(S, p, n, ao, 0.12) if ao else 1
    h = l - d[m]
    h /= ln(h)[:, None]
    nl = (n @ l).clip(0, 1)
    fr = V(0.7, 0.2, -0.6)
    fr /= np.linalg.norm(fr)
    g = (
        c
        * (
            (nl * s * 1.5)[:, None] * V(1, 0.93, 0.82)
            + ((0.45 + 0.55 * n[:, 1]) * 0.55 * o)[:, None] * V(0.8, 0.9, 1.1)
            + ((n @ fr).clip(0, 1) * 0.35 * o)[:, None]
        )
        + ((n * h).sum(1).clip(0, 1) ** 38 * s * nl * 0.6)[:, None] * c
    )
    im = np.full((B * H, 3), 0.10, F)
    im[m] = g
    im = (im / (im + 0.55) * 1.35).clip(0, 1) ** (1 / 2.2)
    Image.fromarray((im.reshape(H, B, 3) * 255).astype(np.uint8)).save(datei)


def blatt(namen, datei):
    """Vorschaubilder nebeneinander"""
    from PIL import Image

    B = [Image.open(n) for n in namen]
    c = Image.new("RGB", (sum(b.width for b in B), max(b.height for b in B)))
    x = 0
    for b in B:
        c.paste(b, (x, 0))
        x += b.width
    c.save(datei)
