"""Gotische Halle für die Lichtszene: fünf Joche mit Gewölbe, links Fenster, rechts Nischen, vorn und hinten Mauern.
python art/labor/licht/halle.py"""

from form import *

W, L, N = 4.8, 6.0, 5  # halbe Breite, Länge eines Jochs, Zahl der Joche
KAMPF, HOCH = 5.6, 5.2  # Höhe der Kapitelle, Stich des Gewölbes
FEIN = 0.05
STEIN, ZIER, BODEN = "licht_mauer", "licht_zier", "licht_boden"


def bogen(x, a, hoch):
    """Höhe eines Spitzbogens der halben Weite a"""
    r = (hoch * hoch + a * a) / (2 * a)
    return np.sqrt(np.clip(r * r - (np.abs(x) + r - a) ** 2, 0, None))


def umriss(a, unten, kampf, hoch, n=40):
    """Kontur einer spitzbogigen Öffnung, links unten beginnend, im Kreis"""
    x = np.sin(np.linspace(-np.pi / 2, 0, n)) * a
    links = np.stack([x, kampf + bogen(x, a, hoch)], 1)
    seite = np.stack([np.full(16, -a), np.linspace(unten, kampf, 16, endpoint=False)], 1)
    l = np.concatenate([seite, links])
    r = l[::-1][1:] * [-1, 1]
    return np.concatenate([l, r])


def in_bogen(x, y, a, unten, kampf, hoch):
    oben = np.where(np.abs(x) < a, kampf + bogen(x, a, hoch), -1)
    return (np.abs(x) < a) & (y > unten) & (y < oben)


def wand(breit, hoch, seed, loch, oben=None):
    """Mauer in der Ebene z = 0, Blick nach +z. loch(x, y) → wo keine ist"""
    x, y = np.meshgrid(np.arange(-breit / 2, breit / 2 + FEIN, FEIN), np.arange(0, hoch + FEIN, FEIN))
    x = x.clip(-breit / 2, breit / 2)
    t, ao, zufall = mauer(x + breit / 2, y, seed)
    ao = ao * (0.55 + 0.45 * np.clip(y / 0.5, 0, 1))
    weg = loch(x, y)
    if oben is not None:
        weg |= y > oben(x) + 0.12
    c = np.stack([ao, 0 * ao, zufall, np.clip(0.55 - y, 0, 0.4)], -1).astype(np.float32)
    return gitter(STEIN, np.stack([x, y, t], -1), weg=weg, col=c)


def laibung(kontur, tief, wulst=0.09):
    """Rahmen einer Öffnung: vorstehender Wulst, Kehle, dann die schräge Laibung in die Tiefe"""
    m = kontur.mean(0)
    t = np.gradient(kontur, axis=0)
    n = np.stack([t[:, 1], -t[:, 0]], 1)
    n /= np.linalg.norm(n, axis=1)[:, None]
    n *= np.sign((n * (kontur - m)).sum(1))[:, None]
    w = np.linspace(0, np.pi, 9)
    pr = [(0.16 + 0.02, -0.05), (0.16, 0.02)]
    pr += [(0.10 - np.cos(k) * 0.05 * -1 - 0.0, 0.02 + np.sin(k) * wulst) for k in w[::-1]]
    pr += [(0.03, 0.02), (0.02, -0.03), (-0.01, -0.05), (-0.03, -0.09), (-0.035, -0.14)]
    pr += [(-0.05 - 0.10 * k, -0.14 - (tief - 0.14) * k) for k in np.linspace(0.05, 1, 14)]
    p = np.stack([np.stack([*(kontur + n * a).T, np.full(len(kontur), z)], -1) for a, z in pr])
    ao = np.ones(p.shape[:2])
    c = np.stack([ao, 0 * ao, 0 * ao + 0.5, 0 * ao], -1).astype(np.float32)
    # Zu sehen ist die Seite zur Öffnung hin, gleich in welcher Richtung die Kontur läuft
    x, y = kontur.T
    rechts = (x * np.roll(y, -1) - y * np.roll(x, -1)).sum() < 0
    return gitter(ZIER, p, col=c, dreh=bool(rechts))


def sims(a, y, tief):
    """Fensterbank"""
    return kasten(ZIER, (-a - 0.24, y - 0.16, -tief), (a + 0.24, y + 0.02, 0.10), 0.02)


def masswerk(a, unten, kampf, hoch, z):
    """Mittelpfosten, der sich oben teilt, mit einem Kreis in der Spitze"""
    pr = [(-0.05, 0.02), (-0.02, 0.07), (0.02, 0.07), (0.05, 0.02), (0.05, -0.05), (-0.05, -0.05)]
    vor = (0, 0, 1)
    out = [zug(ZIER, [(0, y, z) for y in np.linspace(unten, kampf, 12)], pr, vor)]
    for s in (-1, 1):
        x = np.linspace(0, a, 24)
        y = kampf + bogen(x - a / 2, a / 2, hoch * 0.62)
        out.append(zug(ZIER, np.stack([s * x, y, 0 * x + z], 1), pr, vor))
    w = np.linspace(0, 2 * np.pi, 36, endpoint=False)
    r, m = a * 0.30, kampf + hoch * 0.64
    out.append(zug(ZIER, np.stack([np.cos(w) * r, m + np.sin(w) * r, 0 * w + z], 1), pr, vor, zu=True))
    return out


def pfeiler():
    """Bündel aus einem dicken und vier dünnen Diensten, mit Fuß und Kapitell"""
    ds = [(0, 0, 0.30)] + [(np.cos(w) * 0.29, np.sin(w) * 0.29, 0.115) for w in np.arange(8) * np.pi / 4]

    def lappen(w):
        d = np.stack([np.cos(w), np.sin(w)], 1)
        r = np.zeros(len(w))
        for x, y, k in ds:
            b = d @ [x, y]
            h = k * k - (x * x + y * y - b * b)
            r = np.maximum(r, np.where(h > 0, b + np.sqrt(h.clip(0)), 0))
        return r

    rund = lambda y0, y1, r, k: [
        (r + k * np.sin(t), y0 + (y1 - y0) * (1 - np.cos(t)) / 2) for t in np.linspace(0, np.pi, 8)
    ]
    p = (
        [(1.55, 0), (1.55, 0.22), (1.5, 0.25)]
        + rund(0.26, 0.38, 1.28, 0.16)
        + [(1.16, 0.42)]
        + rund(0.45, 0.54, 1.06, 0.12)
    )
    p += [(1.0, 0.60)] + [(1.0, y) for y in np.linspace(0.8, KAMPF - 0.75, 26)]
    p += rund(KAMPF - 0.70, KAMPF - 0.62, 1.02, 0.12) + [(1.0, KAMPF - 0.58)]
    p += [(1.0 + 0.55 * t**2.2, KAMPF - 0.58 + 0.42 * t) for t in np.linspace(0.05, 1, 10)]
    p += rund(KAMPF - 0.15, KAMPF - 0.05, 1.62, 0.08) + [(1.6, KAMPF), (0.3, KAMPF + 0.02)]
    return dreh(ZIER, p, 96, lappen)


def rippe(weg, k=1.0):
    pr = [(-0.13, 0.16), (-0.13, 0.02), (-0.08, -0.03), (-0.075, -0.10), (-0.04, -0.16), (0, -0.175)]
    pr = np.array(pr + [(-x, y) for x, y in pr[::-1][1:]]) * k
    return zug(ZIER, weg, pr)


def gewoelbe():
    out = []
    x, z = np.meshgrid(np.linspace(-W, W, 120), np.linspace(-L / 2, L / 2, 90))
    y = KAMPF + np.maximum(bogen(x, W, HOCH), bogen(z, L / 2, HOCH))
    y += rauschen(x * 2, z * 2, 5) * 0.02
    reihe = np.abs(((np.abs(x) + np.abs(z)) / 0.36) % 1 - 0.5)
    ao = 0.72 + 0.28 * np.clip(reihe * 9, 0, 1)
    c = np.stack([ao, 0 * ao, 0.5 + 0.3 * rauschen(x * 1.4, z * 1.4, 8), 0 * ao], -1).astype(np.float32)
    kappe = gitter("licht_putz", np.stack([x, y, z], -1), dreh=False, col=c)
    t = np.linspace(-1, 1, 70)
    grat = lambda s: np.stack(
        [t * W, KAMPF + np.maximum(bogen(t * W, W, HOCH), bogen(t * L / 2, L / 2, HOCH)) - 0.02, s * t * L / 2], 1
    )
    quer = np.stack([t * W, KAMPF + bogen(t * W, W, HOCH) - 0.02, 0 * t], 1)
    w = np.linspace(0, np.pi, 12)
    stein = [(0.02, 0.16), *[(0.24 * np.sin(k), -0.02 - 0.20 * (1 - np.cos(k)) / 2) for k in w[1:-1]], (0.02, -0.24)]
    for i in range(N):
        v = (0, 0, -L * (i + 0.5))
        out.append(bewegt(kappe, v=v))
        out += [bewegt(rippe(grat(s)), v=v) for s in (-1, 1)]
        out.append(dreh(ZIER, stein, 28, mitte=(0, KAMPF + HOCH, v[2]), dreh=True))
    for i in range(N + 1):
        out.append(bewegt(rippe(quer, 1.5), v=(0, 0, -L * i)))
    return out


def boden():
    a, b = np.meshgrid(np.arange(-W - 1.3, W + 1.3, 0.04), np.arange(-L * N - 0.4, 0.4, 0.04))
    s = 0.95  # Platten über Eck
    u, v = (a + b) / np.sqrt(2) / s, (a - b) / np.sqrt(2) / s
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    fu, fv = u - i, v - j
    d = np.minimum(np.minimum(fu, 1 - fu), np.minimum(fv, 1 - fv)) * s
    f = np.clip(d / 0.012, 0, 1)
    g = np.random.default_rng(3).uniform(-1, 1, (80, 80, 4))[i % 80, j % 80]
    y = g[..., 0] * 0.0015 + (g[..., 1] * (fu - 0.5) + g[..., 2] * (fv - 0.5)) * 0.004 - 0.008 * (1 - f)
    c = np.stack([0.5 + 0.5 * f, 0 * f, g[..., 3] * 0.5 + 0.5, ((i + j) % 2) * 1.0], -1).astype(np.float32)
    return gitter(BODEN, np.stack([a, y, b], -1), dreh=True, col=c)


def halle():
    out = [boden()] + gewoelbe()
    fen, nis = (1.05, 1.9, 5.2, 2.6), (1.75, -0.1, 3.0, 2.9)
    stuetze = pfeiler()
    schild = lambda x: KAMPF + bogen(x, L / 2, HOCH)
    ru, rv = 2.1, KAMPF + 1.35  # Rosenfenster hinten
    for i in range(N):
        z = -L * (i + 0.5)
        links, rechts = drehung(90), drehung(-90)
        teile = [wand(L, KAMPF + HOCH, 20 + i, lambda x, y: in_bogen(x, y, fen[0] + 0.05, *fen[1:]), schild)]
        teile += [laibung(umriss(*fen), 0.75), sims(fen[0], fen[1], 0.75)] + masswerk(*fen, -0.42)
        out += [bewegt(t, links, (-W, 0, z)) for t in teile]
        teile = [wand(L, KAMPF + HOCH, 40 + i, lambda x, y: in_bogen(x, y, nis[0] + 0.05, *nis[1:]), schild)]
        teile += [laibung(umriss(*nis), 1.25), bewegt(wand(4.4, 6.3, 60 + i, lambda x, y: y < -1), v=(0, 0, -1.2))]
        out += [bewegt(t, rechts, (W, 0, z)) for t in teile]
    giebel = lambda x: KAMPF + bogen(x, W, HOCH)
    rose = lambda x, y: x * x + (y - rv) ** 2 < (ru + 0.05) ** 2
    w = np.linspace(-np.pi / 2, 1.5 * np.pi, 97)
    k = np.stack([np.cos(w) * ru, rv + np.sin(w) * ru], 1)
    hinten = [wand(2 * W, KAMPF + HOCH, 81, rose, giebel), laibung(k, 0.8)]
    pr = [(-0.045, 0.02), (0, 0.06), (0.045, 0.02), (0.045, -0.05), (-0.045, -0.05)]
    for r in (0.55, 1.35, 2.02):
        q = np.linspace(0, 2 * np.pi, 60, endpoint=False)
        ring = np.stack([np.cos(q) * r, rv + np.sin(q) * r, 0 * q - 0.45], 1)
        hinten.append(zug(ZIER, ring, pr, (0, 0, 1), zu=True))
    for q in np.arange(12) * np.pi / 6:
        s = np.linspace(0.55, 2.05, 9)
        hinten.append(zug(ZIER, np.stack([np.cos(q) * s, rv + np.sin(q) * s, 0 * s - 0.45], 1), pr, (0, 0, 1)))
    out += [bewegt(t, v=(0, 0, -L * N)) for t in hinten]
    out.append(bewegt(wand(2 * W, KAMPF + HOCH, 82, lambda x, y: y < -1, giebel), drehung(180), (0, 0, 0)))
    for i in range(N + 1):
        z = -L * i + (0.12 if i == N else -0.12 if i == 0 else 0)
        out += [bewegt(stuetze, v=(s * (W - 0.05), 0, z)) for s in (-1, 1)]
    return out


if __name__ == "__main__":
    schreibe("licht_halle", halle())
