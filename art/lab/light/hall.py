from form import *

W, L, N = 4.8, 6.0, 5
FIGHT, HIGH = 5.6, 5.2
FINE = 0.05
STONE, ORNAMENT, GROUND = "light_rampart", "light_ornament", "light_ground"


def arc(x, a, high):
    r = (high * high + a * a) / (2 * a)
    return np.sqrt(np.clip(r * r - (np.abs(x) + r - a) ** 2, 0, None))


def silhouette(a, bottom, fight, high, n=40):
    x = np.sin(np.linspace(-np.pi / 2, 0, n)) * a
    links = np.stack([x, fight + arc(x, a, high)], 1)
    side = np.stack([np.full(16, -a), np.linspace(bottom, fight, 16, endpoint=False)], 1)
    l = np.concatenate([side, links])
    r = l[::-1][1:] * [-1, 1]
    return np.concatenate([l, r])


def in_arc(x, y, a, bottom, fight, high):
    upper = np.where(np.abs(x) < a, fight + arc(x, a, high), -1)
    return (np.abs(x) < a) & (y > bottom) & (y < upper)


def wall(wide, high, seed, hole, upper=None):
    x, y = np.meshgrid(np.arange(-wide / 2, wide / 2 + FINE, FINE), np.arange(0, high + FINE, FINE))
    x = x.clip(-wide / 2, wide / 2)
    t, ao, chance = rampart(x + wide / 2, y, seed)
    ao = ao * (0.55 + 0.45 * np.clip(y / 0.5, 0, 1))
    way = hole(x, y)
    if upper is not None:
        way |= y > upper(x) + 0.12
    c = np.stack([ao, 0 * ao, chance, np.clip(0.55 - y, 0, 0.4)], -1).astype(np.float32)
    return grid(STONE, np.stack([x, y, t], -1), way=way, col=c)


def reveal(outline, deep, roll=0.09):
    m = outline.mean(0)
    t = np.gradient(outline, axis=0)
    n = np.stack([t[:, 1], -t[:, 0]], 1)
    n /= np.linalg.norm(n, axis=1)[:, None]
    n *= np.sign((n * (outline - m)).sum(1))[:, None]
    w = np.linspace(0, np.pi, 9)
    pr = [(0.16 + 0.02, -0.05), (0.16, 0.02)]
    pr += [(0.10 - np.cos(k) * 0.05 * -1 - 0.0, 0.02 + np.sin(k) * roll) for k in w[::-1]]
    pr += [(0.03, 0.02), (0.02, -0.03), (-0.01, -0.05), (-0.03, -0.09), (-0.035, -0.14)]
    pr += [(-0.05 - 0.10 * k, -0.14 - (deep - 0.14) * k) for k in np.linspace(0.05, 1, 14)]
    p = np.stack([np.stack([*(outline + n * a).T, np.full(len(outline), z)], -1) for a, z in pr])
    ao = np.ones(p.shape[:2])
    c = np.stack([ao, 0 * ao, 0 * ao + 0.5, 0 * ao], -1).astype(np.float32)
    x, y = outline.T
    right = (x * np.roll(y, -1) - y * np.roll(x, -1)).sum() < 0
    return grid(ORNAMENT, p, col=c, turn=bool(right))


def sims(a, y, deep):
    return casing(ORNAMENT, (-a - 0.24, y - 0.16, -deep), (a + 0.24, y + 0.02, 0.10), 0.02)


def tracery(a, bottom, fight, high, z):
    pr = [(-0.05, 0.02), (-0.02, 0.07), (0.02, 0.07), (0.05, 0.02), (0.05, -0.05), (-0.05, -0.05)]
    before = (0, 0, 1)
    out = [train(ORNAMENT, [(0, y, z) for y in np.linspace(bottom, fight, 12)], pr, before)]
    for s in (-1, 1):
        x = np.linspace(0, a, 24)
        y = fight + arc(x - a / 2, a / 2, high * 0.62)
        out.append(train(ORNAMENT, np.stack([s * x, y, 0 * x + z], 1), pr, before))
    w = np.linspace(0, 2 * np.pi, 36, endpoint=False)
    r, m = a * 0.30, fight + high * 0.64
    out.append(train(ORNAMENT, np.stack([np.cos(w) * r, m + np.sin(w) * r, 0 * w + z], 1), pr, before, shut=True))
    return out


def pillar():
    ds = [(0, 0, 0.30)] + [(np.cos(w) * 0.29, np.sin(w) * 0.29, 0.115) for w in np.arange(8) * np.pi / 4]

    def rag(w):
        d = np.stack([np.cos(w), np.sin(w)], 1)
        r = np.zeros(len(w))
        for x, y, k in ds:
            b = d @ [x, y]
            h = k * k - (x * x + y * y - b * b)
            r = np.maximum(r, np.where(h > 0, b + np.sqrt(h.clip(0)), 0))
        return r

    circular = lambda y0, y1, r, k: [
        (r + k * np.sin(t), y0 + (y1 - y0) * (1 - np.cos(t)) / 2) for t in np.linspace(0, np.pi, 8)
    ]
    p = (
        [(1.55, 0), (1.55, 0.22), (1.5, 0.25)]
        + circular(0.26, 0.38, 1.28, 0.16)
        + [(1.16, 0.42)]
        + circular(0.45, 0.54, 1.06, 0.12)
    )
    p += [(1.0, 0.60)] + [(1.0, y) for y in np.linspace(0.8, FIGHT - 0.75, 26)]
    p += circular(FIGHT - 0.70, FIGHT - 0.62, 1.02, 0.12) + [(1.0, FIGHT - 0.58)]
    p += [(1.0 + 0.55 * t**2.2, FIGHT - 0.58 + 0.42 * t) for t in np.linspace(0.05, 1, 10)]
    p += circular(FIGHT - 0.15, FIGHT - 0.05, 1.62, 0.08) + [(1.6, FIGHT), (0.3, FIGHT + 0.02)]
    return turn(ORNAMENT, p, 96, rag)


def rippe(way, k=1.0):
    pr = [(-0.13, 0.16), (-0.13, 0.02), (-0.08, -0.03), (-0.075, -0.10), (-0.04, -0.16), (0, -0.175)]
    pr = np.array(pr + [(-x, y) for x, y in pr[::-1][1:]]) * k
    return train(ORNAMENT, way, pr)


def vault():
    out = []
    x, z = np.meshgrid(np.linspace(-W, W, 120), np.linspace(-L / 2, L / 2, 90))
    y = FIGHT + np.maximum(arc(x, W, HIGH), arc(z, L / 2, HIGH))
    y += noises(x * 2, z * 2, 5) * 0.02
    row = np.abs(((np.abs(x) + np.abs(z)) / 0.36) % 1 - 0.5)
    ao = 0.72 + 0.28 * np.clip(row * 9, 0, 1)
    c = np.stack([ao, 0 * ao, 0.5 + 0.3 * noises(x * 1.4, z * 1.4, 8), 0 * ao], -1).astype(np.float32)
    cap = grid("light_plaster", np.stack([x, y, z], -1), turn=False, col=c)
    t = np.linspace(-1, 1, 70)
    ridge = lambda s: np.stack(
        [t * W, FIGHT + np.maximum(arc(t * W, W, HIGH), arc(t * L / 2, L / 2, HIGH)) - 0.02, s * t * L / 2], 1
    )
    across = np.stack([t * W, FIGHT + arc(t * W, W, HIGH) - 0.02, 0 * t], 1)
    w = np.linspace(0, np.pi, 12)
    stone = [(0.02, 0.16), *[(0.24 * np.sin(k), -0.02 - 0.20 * (1 - np.cos(k)) / 2) for k in w[1:-1]], (0.02, -0.24)]
    for i in range(N):
        v = (0, 0, -L * (i + 0.5))
        out.append(moved(cap, v=v))
        out += [moved(rippe(ridge(s)), v=v) for s in (-1, 1)]
        out.append(turn(ORNAMENT, stone, 28, middle=(0, FIGHT + HIGH, v[2]), turn=True))
    for i in range(N + 1):
        out.append(moved(rippe(across, 1.5), v=(0, 0, -L * i)))
    return out


def ground():
    a, b = np.meshgrid(np.arange(-W - 1.3, W + 1.3, 0.04), np.arange(-L * N - 0.4, 0.4, 0.04))
    s = 0.95
    u, v = (a + b) / np.sqrt(2) / s, (a - b) / np.sqrt(2) / s
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    fu, fv = u - i, v - j
    d = np.minimum(np.minimum(fu, 1 - fu), np.minimum(fv, 1 - fv)) * s
    f = np.clip(d / 0.012, 0, 1)
    g = np.random.default_rng(3).uniform(-1, 1, (80, 80, 4))[i % 80, j % 80]
    y = g[..., 0] * 0.0015 + (g[..., 1] * (fu - 0.5) + g[..., 2] * (fv - 0.5)) * 0.004 - 0.008 * (1 - f)
    c = np.stack([0.5 + 0.5 * f, 0 * f, g[..., 3] * 0.5 + 0.5, ((i + j) % 2) * 1.0], -1).astype(np.float32)
    return grid(GROUND, np.stack([a, y, b], -1), turn=True, col=c)


def hall():
    out = [ground()] + vault()
    fen, nis = (1.05, 1.9, 5.2, 2.6), (1.75, -0.1, 3.0, 2.9)
    support = pillar()
    shield = lambda x: FIGHT + arc(x, L / 2, HIGH)
    ru, rv = 2.1, FIGHT + 1.35
    for i in range(N):
        z = -L * (i + 0.5)
        links, right = rotation(90), rotation(-90)
        parts = [wall(L, FIGHT + HIGH, 20 + i, lambda x, y: in_arc(x, y, fen[0] + 0.05, *fen[1:]), shield)]
        parts += [reveal(silhouette(*fen), 0.75), sims(fen[0], fen[1], 0.75)] + tracery(*fen, -0.42)
        out += [moved(t, links, (-W, 0, z)) for t in parts]
        parts = [wall(L, FIGHT + HIGH, 40 + i, lambda x, y: in_arc(x, y, nis[0] + 0.05, *nis[1:]), shield)]
        parts += [reveal(silhouette(*nis), 1.25), moved(wall(4.4, 6.3, 60 + i, lambda x, y: y < -1), v=(0, 0, -1.2))]
        out += [moved(t, right, (W, 0, z)) for t in parts]
    gable = lambda x: FIGHT + arc(x, W, HIGH)
    rose = lambda x, y: x * x + (y - rv) ** 2 < (ru + 0.05) ** 2
    w = np.linspace(-np.pi / 2, 1.5 * np.pi, 97)
    k = np.stack([np.cos(w) * ru, rv + np.sin(w) * ru], 1)
    behind = [wall(2 * W, FIGHT + HIGH, 81, rose, gable), reveal(k, 0.8)]
    pr = [(-0.045, 0.02), (0, 0.06), (0.045, 0.02), (0.045, -0.05), (-0.045, -0.05)]
    for r in (0.55, 1.35, 2.02):
        q = np.linspace(0, 2 * np.pi, 60, endpoint=False)
        ring = np.stack([np.cos(q) * r, rv + np.sin(q) * r, 0 * q - 0.45], 1)
        behind.append(train(ORNAMENT, ring, pr, (0, 0, 1), shut=True))
    for q in np.arange(12) * np.pi / 6:
        s = np.linspace(0.55, 2.05, 9)
        behind.append(train(ORNAMENT, np.stack([np.cos(q) * s, rv + np.sin(q) * s, 0 * s - 0.45], 1), pr, (0, 0, 1)))
    out += [moved(t, v=(0, 0, -L * N)) for t in behind]
    out.append(moved(wall(2 * W, FIGHT + HIGH, 82, lambda x, y: y < -1, gable), rotation(180), (0, 0, 0)))
    for i in range(N + 1):
        z = -L * i + (0.12 if i == N else -0.12 if i == 0 else 0)
        out += [moved(support, v=(s * (W - 0.05), 0, z)) for s in (-1, 1)]
    return out


if __name__ == "__main__":
    emit("light_hall", hall())
