"""Berge um die Rennstrecke, siehe strecke.py. `python berge.py` zeigt sie von der Strecke aus: cache/fahrzeug/berge.png"""

import importlib.util, os, sys

import numpy as np
from scipy.ndimage import gaussian_filter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
GAME = os.path.join(ROOT, "games", "labor")
sys.path[:0] = [os.path.join(ROOT, "art"), HERE]
from skraw import Part, write
from terrain import fbm, ss

N, M = 560, 1700


def form():
    """Die Gipfel stammen aus dem Abtrag des Wetterlabors"""
    p = os.path.join(HERE, "..", "himmel")
    sys.path.insert(0, p)
    spec = importlib.util.spec_from_file_location("himmel_form", os.path.join(p, "form.py"))
    f = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(f)
    return f


def rills(x, z, gx, gz, first, steps, seed):
    """Rinnen, die dem Gefälle folgen: Wellen quer zum Hang um gewürfelte Punkte. Jede Stufe biegt sich nach dem Hang,
    den die gröberen schon gegraben haben, dadurch verzweigen sie sich. Liefert Höhe je Meter Wellenlänge, etwa −1 bis 1"""
    out, size, k = np.zeros_like(x), first, 1.0
    for o in range(steps):
        u, v = x / size, z / size
        i, j = np.floor(u), np.floor(v)
        long = np.hypot(gx, gz) + 1e-6
        # Quer zum Gefälle
        ax, az = -gz / long, gx / long
        h, dh, w = np.zeros_like(x), np.zeros_like(x), np.zeros_like(x) + 1e-9
        for a in range(-1, 3):
            for b in range(-1, 3):
                n = (i + a) * 127.1 + (j + b) * 311.7 + seed * 17.3 + o * 5.1
                r1, r2 = np.modf(np.abs(np.sin(n) * 43758.5453))[0], np.modf(np.abs(np.sin(n + 1.7) * 24634.6345))[0]
                px, pz = u - (i + a + r1 - 0.5), v - (j + b + r2 - 0.5)
                f = np.exp(-(px * px + pz * pz) * 2.0)
                turn = (px * ax + pz * az) * 2 * np.pi * 1.25
                h, dh, w = h + np.cos(turn) * f, dh - np.sin(turn) * f, w + f
        h, dh = h / w, dh / w
        out = out + h * k * (size / first)
        # Der gegrabene Hang lenkt die nächste, feinere Stufe
        gx, gz = gx + dh * ax * 1.1 * k, gz + dh * az * 1.1 * k
        size, k = size * 0.5, k * 0.92
    return out


def relief(land, HALF, inner):
    f = form()
    # Die meisten Ringe dort, wo die Hänge stehen
    dense = np.interp(np.linspace(0, 1, N), [0, 0.07, 0.80, 1], np.log([inner, 1000, 3600, 9000]))
    R = np.exp(gaussian_filter(dense, 6, mode="nearest"))
    R = inner + (R - R[0]) * (9000 - inner) / (R[-1] - R[0])
    T = np.linspace(0, 2 * np.pi, M, endpoint=False)
    RR, TT = np.meshgrid(R, T, indexing="ij")
    q = 1 / np.maximum(np.abs(np.cos(TT)), np.abs(np.sin(TT)))
    RR = RR * (1 + (q - 1) * ss(1900, 880, RR))
    X, Z = RR * np.cos(TT), RR * np.sin(TT)
    k = 0.55

    def high(x, z):
        r = np.hypot(x, z)
        rim = land(x, z)
        peak = f.grob(x * k, z * k) * 1.35 + 40 * fbm(x * 0.004, z * 0.004, 5)
        return rim + (np.maximum(peak, 0) - 0.4 * rim) * ss(HALF, 3000, r)

    base = high(X, Z)
    e = np.maximum(RR * 0.006, 8.0)
    gx, gz = (high(X + e, Z) - high(X - e, Z)) / (2 * e), (high(X, Z + e) - high(X, Z - e)) / (2 * e)
    steep = np.hypot(gx, gz)
    # Nah an der Wiese bleibt der Boden, wie er ist: Dort schließen ihre Kacheln an
    free = ss(HALF + 40, HALF + 420, np.maximum(np.abs(X), np.abs(Z)))
    rough = free * ss(0.22, 0.85, steep)
    wide = rills(X, Z, gx, gz, 230.0, 5, 3)
    # Grate spitz, Rinnen rund
    wide = wide - 0.35 * np.abs(wide)
    y = base + 30 * rough * wide
    # Bänke im Fels: Wände und Absätze wechseln mit der Höhe, die Schichten sind verbogen und fallen ein
    warp = 1.5 * fbm(X * 0.0016 + 5, Z * 0.0016, 4) + (X * 0.10 + Z * 0.06) / 60
    ledge = np.zeros_like(y)
    for deep, part, at in ((64.0, 0.62, 0.0), (23.0, 0.45, 3.1)):
        t = np.modf(1000 + y / deep + warp + at)[0]
        s = ss(0.42, 0.80, t) - t
        y = y + s * deep * part * free * ss(0.55, 1.1, steep) * ss(-0.25, 0.25, fbm(X * 0.003 + at, Z * 0.003, 3))
        ledge = np.maximum(ledge, ss(0.80, 0.95, t) + ss(0.42, 0.30, t) - 0.2)
    y = y + 5.0 * free * (0.3 + rough) * fbm(X * 0.028, Z * 0.028, 5, 0.55, True)
    return X, Z, RR, y, wide, steep, ledge, free


def shade(X, Z, RR, Y, wide, steep, ledge, free):
    """Normalen aus dem fertigen Netz und Farben: Verschattung, Helligkeit, Bewuchs"""
    P = np.stack([X, Y, Z], -1)
    a = np.gradient(P, axis=0)
    b = np.roll(P, -1, 1) - np.roll(P, 1, 1)
    nrm = np.cross(b, a)
    nrm *= np.sign(nrm[..., 1:2] + 1e-9)
    nrm /= np.linalg.norm(nrm, axis=-1, keepdims=True)
    now = np.sqrt(np.maximum(1 - nrm[..., 1] ** 2, 0)) / np.maximum(nrm[..., 1], 0.05)
    wrap = lambda v, s: gaussian_filter(v, s, mode=("nearest", "wrap"))
    ao = np.clip(0.86 + (Y - wrap(Y, 3)) / RR * 26 + (Y - wrap(Y, 11)) / RR * 7, 0.34, 1)
    # Gras wächst, wo es liegen bleibt: sanfte Hänge, Absätze, nicht in den Rinnen
    grass = ss(1.0, 0.55, now + 0.4 * fbm(X * 0.012, Z * 0.012, 5) - 0.15 * ledge) * ss(
        1050, 480, Y + 170 * fbm(X * 0.0025, Z * 0.0025, 4)
    )
    # Geröll: heller, am Auslauf der Rinnen
    scree = ss(-0.05, -0.45, wide) * ss(1.3, 0.8, now) * ss(0.35, 0.6, now) * free
    grass = grass * (1 - 0.95 * scree * ss(-0.3, 0.3, fbm(X * 0.006, Z * 0.006, 4) + 0.15))
    bands = 0.5 * fbm(Y * 0.035 + 2 * fbm(X * 0.003, Z * 0.003, 3), X * 0.0012 + Z * 0.0009, 4)
    light = np.clip(0.5 + 0.35 * bands + 0.55 * scree - 0.35 * ss(-0.1, -0.6, wide) * (1 - scree), 0, 1)
    return nrm, np.stack([ao, 0 * ao, light, grass], -1)


def berge(land, HALF, tiles):
    """Ringe bis 9 km. Sie reichen unter die letzten Kacheln der Wiese: Ohne Überlappung sieht man flach darüber hinweg
    durch eine Fuge"""
    X, Z, RR, Y, *rest = relief(land, HALF, tiles - 36)
    nrm, col = shade(X, Z, RR, Y, *rest)
    Y = np.where(np.maximum(np.abs(X), np.abs(Z)) < tiles - 1, Y - 0.8, Y)
    i = np.arange(N * M).reshape(N, M)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    pos = np.stack([X, Y, Z], -1).reshape(-1, 3)
    if np.cross(pos[t[0, 1]] - pos[t[0, 0]], pos[t[0, 2]] - pos[t[0, 0]])[1] < 0:
        t = t[:, ::-1]
    write(
        os.path.join(GAME, "models", "fahrzeug_berge2.skraw"),
        [Part("fahrzeug_berg", pos, nrm.reshape(-1, 3), t, None, col.reshape(-1, 4))],
    )
    view(X, Z, RR, Y, nrm, col)


def view(X, Z, RR, Y, nrm, col, high=900, wide=5):
    """Zwei Ausschnitte von 70 Grad aus der Mitte: Jede Spalte des Netzes sind fünf des Bildes"""
    sun = np.array([0.62, 0.62, 0.48]) / np.linalg.norm([0.62, 0.62, 0.48])
    lit = np.clip(nrm @ sun, 0, 1)[..., None] * [1.0, 0.95, 0.85] * 1.2 + np.array([0.25, 0.32, 0.42]) * col[..., :1]
    rock, green = np.array([0.40, 0.39, 0.37]), np.array([0.20, 0.27, 0.10])
    c = (rock + (green - rock) * col[..., 3:4]) * (0.82 + 0.36 * col[..., 2:3]) * lit
    haze = np.exp(-RR / 14000)[..., None]
    c = c * haze + np.array([0.55, 0.66, 0.80]) * (1 - haze)
    tall = np.arctan2(Y - 2, RR) * M * wide / (2 * np.pi)
    part, out = int(M * 70 / 360), []
    for mid in (0.75, 0.40):
        k = np.arange(part * wide) / wide + M * mid - part / 2
        i, f = np.floor(k).astype(int), np.modf(k)[0]
        mix = lambda v: v[:, i % M] * (1 - f) + v[:, (i + 1) % M] * f
        y, tint = mix(tall), np.stack([mix(c[..., n]) for n in range(3)], -1)
        row = high - 40 - np.clip(y, -39, high - 41).astype(int)
        img = np.tile(np.array([0.45, 0.62, 0.85]), (high, len(k), 1))
        top = np.full(len(k), high)
        for n in range(N):
            for j in np.nonzero(row[n] < top)[0]:
                img[row[n, j] : top[j], j] = tint[n, j]
                top[j] = row[n, j]
        out.append(img)
    out = np.concatenate(out)
    from PIL import Image

    img = Image.fromarray((np.clip(out, 0, 1) ** (1 / 2.2) * 255).astype("u1"))
    os.makedirs(os.path.join(ROOT, "cache", "fahrzeug"), exist_ok=True)
    img.save(os.path.join(ROOT, "cache", "fahrzeug", "berge.png"))


if __name__ == "__main__":
    import strecke

    strecke.berge = lambda *a: view(*(lambda r: (*r[:4], *shade(*r)))(relief(a[0], a[1], a[2] - 36)))
    strecke.rand()
