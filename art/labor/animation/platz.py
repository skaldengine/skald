"""Übungsplatz der Animationsszene: ein Hof aus versetzten Steinplatten, eine Rampe mit Podest und drei Übungspfähle.
python art/labor/animation/platz.py
Schreibt games/labor/models/animation_{platz,rampe,pfahl}.skraw. Nur numpy, unter zehn Sekunden."""
import os, sys

HIER = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HIER, "..", ".."))
import numpy as np
import skraw

ZIEL = os.path.join(HIER, "..", "..", "..", "games", "labor", "models")
RNG = np.random.default_rng(7)


def rauschen(x, z, m, seed):
    """Weiches Rauschen −1..1 mit Zellen von `m` Metern"""
    r = np.random.default_rng(seed).uniform(-1, 1, (97, 97))
    u, v = x / m % 96, z / m % 96
    i, j = u.astype(int), v.astype(int)
    f, g = u - i, v - j
    f, g = f * f * (3 - 2 * f), g * g * (3 - 2 * g)
    a = r[i, j] * (1 - f) + r[i + 1, j] * f
    b = r[i, j + 1] * (1 - f) + r[i + 1, j + 1] * f
    return a * (1 - g) + b * g


def platten(x, z, tief=0.016, reihe=0.92):
    """Höhe und Fugenmaske eines Verbands aus Platten: Reihen, darin verschieden breite Steine"""
    x = x + 0.018 * rauschen(x, z, 0.7, 1)
    z = z + 0.018 * rauschen(x, z, 0.8, 2)
    k = np.floor(z / reihe).astype(int)
    r = np.random.default_rng(11)
    versatz = r.uniform(0, 1.5, 512)
    breite = r.uniform(0.85, 1.55, 512)
    u = (x + versatz[k % 512]) / breite[k % 512]
    i = np.floor(u).astype(int)
    ex = np.minimum(u - i, 1 - u + i) * breite[k % 512]
    ez = np.minimum(z / reihe - k, 1 - z / reihe + k) * reihe
    # Runde Ecken und Kanten
    e = np.hypot(np.minimum(ex, 0.07) - 0.07, np.minimum(ez, 0.07) - 0.07)
    e = np.clip((0.07 - e) / 0.034, 0, 1)
    rund = np.sqrt(np.clip(1 - (1 - e) ** 2, 0, 1))
    h = (i * 7919 + k * 104729) % 4096
    t = np.random.default_rng(5).uniform(-1, 1, (4096, 4))
    lage = t[h, 0] * 0.0035 + (u - i - 0.5) * t[h, 1] * 0.006 + (z / reihe - k - 0.5) * t[h, 2] * 0.006
    platt = 0.0022 * rauschen(x, z, 0.13, 3) + 0.0035 * rauschen(x, z, 0.5, 4)
    return rund * (tief + lage + platt) - tief, rund, 0.5 + 0.5 * t[h, 3]


def flaeche(nx, nz, sx, sz, hoehe, mat, uvm=1.0):
    """Raster auf der xz-Ebene, `hoehe(x, z)` → y, Tiefe der Fuge, Farbton"""
    gx, gz = np.meshgrid(np.linspace(-sx, sx, nx), np.linspace(-sz, sz, nz), indexing="ij")
    y, fuge, ton = hoehe(gx.ravel(), gz.ravel())
    p = np.stack([gx.ravel(), y, gz.ravel()], 1)
    q = p.reshape(nx, nz, 3)
    n = np.cross(np.gradient(q, axis=1), np.gradient(q, axis=0)).reshape(-1, 3)
    i = np.arange(nx * nz).reshape(nx, nz)
    a, b, c, d = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel()
    t = np.concatenate([np.stack([a, c, b], 1), np.stack([a, d, c], 1)])
    moos = np.clip(1.15 - fuge * 1.5 + 0.55 * rauschen(p[:, 0], p[:, 2], 1.6, 8) - 0.45, 0, 1)
    col = np.stack([0.45 + 0.55 * fuge, 0 * y, ton, moos], 1)
    return skraw.Part(mat, p, n, t, uv=p[:, [0, 2]] / uvm, col=col)


def kasten(mat, lo, hi, rau=0.012, teile=0.06, seed=3):
    """Quader mit runden Kanten und unruhiger Oberfläche"""
    lo, hi = np.array(lo, float), np.array(hi, float)
    ps, ts, ns, k = [], [], [], 0
    for a in range(3):
        for s in (0, 1):
            u, v = (a + 1) % 3, (a + 2) % 3
            m = [max(3, int((hi[x] - lo[x]) / teile)) for x in (u, v)]
            gu, gv = np.meshgrid(np.linspace(lo[u], hi[u], m[0]), np.linspace(lo[v], hi[v], m[1]), indexing="ij")
            p = np.zeros((gu.size, 3))
            p[:, u], p[:, v], p[:, a] = gu.ravel(), gv.ravel(), (hi if s else lo)[a]
            i = np.arange(gu.size).reshape(m)
            q = [i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel()]
            t = np.concatenate([np.stack([q[0], q[1], q[2]], 1), np.stack([q[0], q[2], q[3]], 1)])
            n = np.zeros((gu.size, 3))
            n[:, a] = 1 if s else -1
            ps.append(p), ns.append(n), ts.append((t if s else t[:, ::-1]) + k)
            k += gu.size
    p, n, t = np.concatenate(ps), np.concatenate(ns), np.concatenate(ts)
    r = min(0.03, (hi - lo).min() * 0.3)
    innen = np.clip(p, lo + r, hi - r)
    d = p - innen
    l = np.linalg.norm(d, axis=1, keepdims=True).clip(1e-9)
    n = np.where((np.abs(d) > 1e-9).sum(1, keepdims=True) > 1, d / l, n)
    w = rauschen(p[:, 0] + p[:, 1] * 1.7, p[:, 2] - p[:, 1] * 1.3, 0.21, seed) * rau
    p = innen + d / l * r + n * w[:, None] * 0.6
    col = np.tile([1, 0, 0.5, 0.0], (len(p), 1))
    col[:, 3] = np.clip(0.6 - (p[:, 1] - lo[1]) * 1.2 + rauschen(p[:, 0], p[:, 2] + p[:, 1], 0.4, 9) * 0.5, 0, 1)
    return skraw.Part(mat, p, n, t, uv=p[:, [0, 1]], col=col)


def rohr(mat, a, b, r0, r1, n=28, m=24, rau=0.006, seed=1):
    a, b = np.array(a, float), np.array(b, float)
    d = b - a
    lang = np.linalg.norm(d)
    d /= lang
    s = np.cross(d, [0, 0, 1.0] if abs(d[2]) < 0.9 else [1.0, 0, 0])
    s /= np.linalg.norm(s)
    o = np.cross(d, s)
    w, t = np.meshgrid(np.linspace(0, 2 * np.pi, n + 1), np.linspace(0, 1, m + 1), indexing="ij")
    w, t = w.ravel(), t.ravel()
    rund = np.sqrt(np.clip(np.minimum(np.minimum(t, 1 - t) * lang / 0.02, 1), 0.0, 1))
    r = (r0 + (r1 - r0) * t) * (0.35 + 0.65 * rund)
    r = r + rau * (rauschen(np.cos(w) * 0.3 + 1, t * lang * 0.3 + np.sin(w) * 0.3 + 1, 0.05, seed) * rund)
    aus = np.cos(w)[:, None] * s + np.sin(w)[:, None] * o
    p = a + d * (t * lang)[:, None] + aus * r[:, None]
    i = np.arange((n + 1) * (m + 1)).reshape(n + 1, m + 1)
    q = [i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel()]
    f = np.concatenate([np.stack([q[0], q[1], q[2]], 1), np.stack([q[0], q[2], q[3]], 1)])
    e = p[f]
    if (np.cross(e[:, 1] - e[:, 0], e[:, 2] - e[:, 0]) * aus[f[:, 0]]).sum() < 0:
        f = f[:, ::-1]
    return skraw.Part(mat, p, aus, f, uv=np.stack([w * r0, t * lang], 1))


def main():
    S = 9.6
    skraw.write(os.path.join(ZIEL, "animation_platz.skraw"), [
        flaeche(900, 900, S, S, lambda x, z: platten(x, z), "animation_platte"),
        # Randsteine: sie schließen den Hof ab und fassen das Raster ein
        *[kasten("animation_rand", lo, hi, seed=k) for k, (lo, hi) in enumerate(rand(S))],
    ])
    lang, hoch = 5.2, 1.3
    w = np.arctan2(hoch, lang)

    def schraeg(x, z):
        h, f, t = platten(x + 40, z + 13, reihe=0.55)
        steigt = np.clip((lang / 2 + 1.0 - z) / lang, 0, 1) * hoch
        return h + steigt, f, t

    skraw.write(os.path.join(ZIEL, "animation_rampe.skraw"), [
        flaeche(130, 330, 1.5, lang / 2 + 1.6, schraeg, "animation_platte"),
        *[mauer(s, lang, hoch) for s in (-1, 1)],
    ])
    teile = [rohr("animation_pfosten", [0, -0.3, 0], [0, 1.82, 0], 0.085, 0.07),
             rohr("animation_pfosten", [-0.42, 1.32, 0.02], [0.42, 1.36, 0.02], 0.036, 0.03, seed=2)]
    teile += [rohr("animation_seil", [0, y, 0], [0, y + 0.03, 0], 0.098, 0.098, n=32, m=6, rau=0.002, seed=k)
              for k, y in enumerate(np.arange(0.82, 1.24, 0.028))]
    teile += [rohr("animation_seil", [0, y, 0], [0, y + 0.03, 0], 0.096, 0.096, n=32, m=6, rau=0.002, seed=k)
              for k, y in enumerate(np.arange(1.46, 1.66, 0.028))]
    skraw.write(os.path.join(ZIEL, "animation_pfahl.skraw"), teile)


def rand(s):
    out, x = [], -s - 0.3
    for seite in range(4):
        x = -s - 0.3
        while x < s + 0.29:
            b = min(RNG.uniform(1.1, 1.8), s + 0.3 - x)
            b = s + 0.3 - x if s + 0.3 - x - b < 0.5 else b
            h = 0.10 + RNG.uniform(-0.01, 0.012)
            lo, hi = (x + 0.006, -0.35, s), (x + b - 0.006, h, s + 0.3)
            if seite % 2:
                lo, hi = (lo[2], lo[1], lo[0]), (hi[2], hi[1], hi[0])
            if seite > 1:
                lo, hi = tuple(-v if k != 1 else v for k, v in enumerate(hi)), tuple(-v if k != 1 else v for k, v in enumerate(lo))
                lo, hi = (lo[0], hi[1], lo[2]), (hi[0], lo[1], hi[2])
                lo, hi = (lo[0], min(lo[1], hi[1]), lo[2]), (hi[0], max(lo[1], hi[1]), hi[2])
            out.append((lo, hi))
            x += b
    return out


def mauer(seite, lang, hoch):
    """Wange der Rampe: folgt ihrer Schräge"""
    p = kasten("animation_rand", (-0.16, 0, -lang / 2 - 1.6), (0.16, 1, lang / 2 + 1.0), rau=0.02, teile=0.08, seed=4)
    steigt = np.clip((lang / 2 + 1.0 - p.pos[:, 2]) / lang, 0, 1) * hoch
    p.pos[:, 1] = -0.4 + p.pos[:, 1] * (steigt + 0.52)
    p.pos[:, 0] += seite * 1.62
    return p


main()
