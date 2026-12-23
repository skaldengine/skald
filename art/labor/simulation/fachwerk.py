"""Ein Fachwerkhaus aus Maßen: Sockel, Stockwerke mit Vorsprung, Balken, Fenster mit Läden, Tür, Dach, Gauben."""

import numpy as np

HOCH = 2.65  # Stockwerk
SOCKEL = 0.45


def wand(f, a, b, y0, y1, n, putz, holz="balken", fenster=(), tuer=None, laden=None, streben=True, dicht=1.35, seed=0):
    """Wand von a nach b (x, z), außen liegt in Richtung n. fenster: Orte 0..1. tuer: Ort 0..1"""
    rng = np.random.default_rng(seed)
    a, b, n = np.array([a[0], 0, a[1]], float), np.array([b[0], 0, b[1]], float), np.array([n[0], 0, n[1]], float)
    l = np.linalg.norm(b - a)
    d = (b - a) / l
    P = lambda s, y, o=0.0: a + d * s + [0, y, 0] + n * o
    ecken = [P(0, y0), P(l, y0), P(l, y1), P(0, y1)]
    if np.cross(ecken[1] - ecken[0], ecken[2] - ecken[0]) @ n < 0:
        ecken = ecken[::-1]
    f.flaeche(putz, ecken)
    h = y1 - y0
    B, T = 0.17, 0.05
    if holz:
        f.balken(holz, P(0, y0 + B / 2, T / 2), P(l, y0 + B / 2, T / 2), B, T, n)
        f.balken(holz, P(0, y1 - B / 2, T / 2), P(l, y1 - B / 2, T / 2), B, T, n)
    # Ständer an den Enden und neben jeder Öffnung, dazwischen nach Maß
    FB, FH, FY = 0.42, 0.55, y0 + h * 0.56
    TB = 0.55
    off = sorted([(x * l, FB) for x in fenster] + ([(tuer * l, TB)] if tuer is not None else []))
    st = [B / 2] + [q for m, w in off for q in (m - w - B / 2, m + w + B / 2)] + [l - B / 2]
    pos = [st[0]]
    for i in range(1, len(st)):
        frei = i % 2 == 1
        if frei:
            k = int((st[i] - st[i - 1]) / dicht)
            pos += [st[i - 1] + (st[i] - st[i - 1]) * j / (k + 1) for j in range(1, k + 1)]
        pos.append(st[i])
    if holz:
        for x in pos:
            f.balken(holz, P(x, y0 + B, T / 2), P(x, y1 - B, T / 2), B * 0.9, T, n)
        # Riegel und Streben in den Feldern ohne Öffnung
        for p, q in zip(pos[:-1], pos[1:]):
            m, w = (p + q) / 2, q - p
            if w < 0.35 or any(abs(m - o) < v for o, v in off):
                continue
            yr = y0 + h * 0.48
            z = rng.random()
            if streben and w > 0.75 and z < 0.42:
                um = 1 if rng.random() < 0.5 else -1
                e, g = (p, q) if um > 0 else (q, p)
                f.balken(holz, P(e, y0 + B, T / 2), P(g, y1 - B, T / 2), B * 0.8, T * 0.9, n)
            elif streben and w > 0.75 and z < 0.55:
                f.balken(holz, P(p, y0 + B, T / 2), P(q, y1 - B, T / 2), B * 0.7, T * 0.9, n)
                f.balken(holz, P(q, y0 + B, T / 2), P(p, y1 - B, T / 2), B * 0.7, T * 0.8, n)
            else:
                f.balken(holz, P(p, yr, T / 2), P(q, yr, T / 2), B * 0.8, T * 0.9, n)
    for m, w in off:
        if w == FB:
            oeffnung(f, P, m, FY, FB, FH, n, laden, holz or "balken")
        else:
            f.balken("tuer", P(m, y0, 0.03), P(m, y0 + 2.0, 0.03), TB * 1.7, 0.06, n)
            f.balken("balken", P(m - TB - 0.05, y0 + 2.08, 0.05), P(m + TB + 0.05, y0 + 2.08, 0.05), 0.17, 0.1, n)
            f.kasten("mauer", P(m, y0 - 0.1, 0.4), (TB * 1.3, 0.12, 0.4), ohne="y")
    return P


def oeffnung(f, P, m, y, b, h, n, laden, holz):
    """Fenster: Rahmen, Kreuz, Scheibe, Läden"""
    e = [P(m - b, y - h, 0.02), P(m + b, y - h, 0.02), P(m + b, y + h, 0.02), P(m - b, y + h, 0.02)]
    if np.cross(e[1] - e[0], e[2] - e[0]) @ n < 0:
        e = e[::-1]
    # Blau trägt die Stärke des Leuchtens
    f.flaeche("fenster", e, var=0.55 + 0.45 * f.rng.random())
    R, T = 0.08, 0.075
    f.balken(holz, P(m - b - R, y - h, T / 2), P(m + b + R, y - h, T / 2), R * 1.3, T * 1.5, n)
    f.balken(holz, P(m - b - R, y + h, T / 2), P(m + b + R, y + h, T / 2), R, T, n)
    f.balken(holz, P(m, y - h, 0.03), P(m, y + h, 0.03), 0.05, 0.04, n)
    f.balken(holz, P(m - b, y + h * 0.2, 0.03), P(m + b, y + h * 0.2, 0.03), 0.05, 0.04, n)
    if laden:
        for s in (-1, 1):
            x = m + s * (b * 1.52 + 0.02)
            f.balken(laden, P(x, y - h, 0.075), P(x, y + h, 0.075), b * 0.98, 0.04, n)


def dach(
    f, x0, x1, z0, z1, y, steil, mat="ziegel", ueber=(0.45, 0.35), first="x", giebel="putz_a", holz="balken", walm=0.0
):
    """Satteldach über dem Rechteck. first = Achse des Firstes, ueber = Traufe, Giebel. Gibt die Firsthöhe zurück"""
    alt = f.lage
    if first == "z":
        # In gedrehter Lage bauen: x' = z, z' = −x
        f.stelle(yaw=-90)
        x0, x1, z0, z1 = z0, z1, -x1, -x0
    m, half = (z0 + z1) / 2, (z1 - z0) / 2
    k = np.tan(np.radians(steil))
    top = y + half * k
    t, g = ueber
    D = 0.14
    w = walm * half
    for s in (-1, 1):
        # Traufe unten, First oben. Sattelschwung: unten flacher
        zu, yu = m + s * (half + t), y - t * k * 0.55
        zk, yk = m + s * half * 0.82, y + half * 0.18 * k
        n = np.array([0, 1 / k, s])
        n = n / np.linalg.norm(n)
        lauf = [(zu, yu, x0 - g, x1 + g), (zk, yk, x0 - g, x1 + g), (m, top, x0 - g + w, x1 + g - w)]
        s0 = 0.0
        for (za, ya, a0, a1), (zb, yb, b0, b1) in zip(lauf[:-1], lauf[1:]):
            laenge = np.hypot(zb - za, yb - ya)
            e = [(a0, ya + D, za), (a1, ya + D, za), (b1, yb + D, zb), (b0, yb + D, zb)]
            uv = [(a0, s0), (a1, s0), (b1, s0 + laenge), (b0, s0 + laenge)]
            if s < 0:
                e, uv = e[::-1], uv[::-1]
            f.flaeche(mat, e, uv, var=0.35 + 0.3 * f.rng.random())
            s0 += laenge
        # Kante der Traufe und Untersicht
        e = [(x0 - g, yu, zu), (x1 + g, yu, zu), (x1 + g, yu + D, zu), (x0 - g, yu + D, zu)]
        f.flaeche(mat, e if s > 0 else e[::-1], var=0.2, ao=0.8)
        e = [(x0 - g, yu, zu), (x0 - g, y, m + s * half), (x1 + g, y, m + s * half), (x1 + g, yu, zu)]
        f.flaeche(holz, e if s > 0 else e[::-1], var=0.2, ao=0.6)
        if not walm:
            for x, r in ((x0 - g, -1), (x1 + g, 1)):
                for (za, ya, *_), (zb, yb, *_) in zip(lauf[:-1], lauf[1:]):
                    f.balken(holz, (x, ya + D * 0.2, za), (x, yb + D * 0.2, zb), 0.24, 0.06, (r, 0, 0), var=0.4)
    f.kasten(mat, ((x0 + x1) / 2, top + D + 0.02, m), ((x1 - x0) / 2 + g - w, 0.07, 0.13), var=0.15, ohne="y")
    # Giebel mit Pfosten, oder abgewalmt
    for x, r in ((x0, -1), (x1, 1)):
        if walm:
            e = [
                (x + r * g, y - t * k * 0.35, m - r * -(half + t * 0.8)),
                (x + r * g, y - t * k * 0.35, m + r * -(half + t * 0.8)),
                (x + r * (g - w), top + D, m),
            ]
            uv = [(-half, 0), (half, 0), (0, half * 1.4)]
            f.flaeche(mat, e, uv, var=0.4)
            continue
        e = [(x, y, m + r * half), (x, y, m - r * half), (x, top, m)]
        f.flaeche(giebel, e)
        if holz:
            for q in (-0.62, -0.31, 0, 0.31, 0.62):
                h = (1 - abs(q)) * half * k
                if h > 0.4:
                    f.balken(
                        holz,
                        (x + r * 0.025, y, m + q * half),
                        (x + r * 0.025, y + h, m + q * half),
                        0.14,
                        0.05,
                        (r, 0, 0),
                    )
            q = 0.5
            f.balken(
                holz,
                (x + r * 0.03, y + half * k * q, m - half * (1 - q)),
                (x + r * 0.03, y + half * k * q, m + half * (1 - q)),
                0.15,
                0.06,
                (r, 0, 0),
            )
    f.lage = alt
    return top


def gaube(f, x, y, z, mat, putz, breit=1.3, nach=-1):
    """Kleines Fenster im Dach, schaut nach vorn"""
    b, h, t = breit / 2, 1.0, 1.7
    n = np.array([0, 0, nach])
    e = [(x + b, y, z), (x - b, y, z), (x - b, y + h, z), (x + b, y + h, z)]
    f.flaeche(putz, e if nach < 0 else e[::-1])
    P = lambda s, yy, o=0.0: np.array([x + s, yy, z]) + n * o
    oeffnung(f, P, 0.0, y + h * 0.5, 0.3, 0.36, n, None, "balken")
    for s in (-1, 1):
        e = [(x + s * b, y, z), (x + s * b, y, z - nach * t), (x + s * b, y + h, z - nach * t), (x + s * b, y + h, z)]
        f.flaeche(putz, e if s * nach > 0 else e[::-1])
        e = [(x + s * (b + 0.2), y + h - 0.1, z + nach * 0.25), (x + s * (b + 0.2), y + h - 0.1, z - nach * t),
             (x, y + h + b * 0.95, z - nach * (t + 0.5)), (x, y + h + b * 0.95, z + nach * 0.25)]
        uv = [(0, 0), (t, 0), (t, b * 1.4), (0, b * 1.4)]
        f.flaeche(mat, e if s * nach > 0 else e[::-1], uv, var=0.45)
    e = [(x + b, y + h, z), (x - b, y + h, z), (x, y + h + b * 0.95, z)]
    f.flaeche(putz, e if nach < 0 else e[::-1])


def schornstein(f, x, z, unten, oben, d=0.34):
    f.kasten("mauer", (x, (unten + oben) / 2, z), (d, (oben - unten) / 2, d), ohne="y")
    f.kasten("mauer", (x, oben + 0.06, z), (d + 0.08, 0.07, d + 0.08))
    f.kasten("russ", (x, oben + 0.14, z), (d * 0.6, 0.02, d * 0.6), ohne="y")


def haus(f, b, t, stock=2, giebel=False, putz="putz_a", ziegel="ziegel", laden="laden_a", steil=50, vor=0.32,
         unten="putz", seed=1, gauben=0, walm=0.0, kamin=1):
    """Wohnhaus, b entlang der Straße, t tief, Mitte im Ursprung. giebel: zur Straße. Gibt (Traufe, First) zurück"""
    rng = np.random.default_rng(seed)
    X, Z = b / 2, t / 2
    hinten = 0.0
    f.kasten("mauer", (0, SOCKEL / 2 - 0.7, 0), (X + 0.06, SOCKEL / 2 + 0.7, Z + 0.06), ohne="y")
    y = SOCKEL
    for k in range(stock):
        v = vor * k
        # Vorsprung vorn, bei Giebelhäusern auch hinten
        z0, z1 = -Z - v + vor * (stock - 1) * 0.5, Z - vor * (stock - 1) * 0.5 + hinten
        mat = putz if unten == "putz" or k else unten
        holz = None if k == 0 and unten == "mauer" else "balken"
        n = max(int(b / 2.4), 1)
        orte = [(i + 0.5) / n for i in range(n)]
        tuer = None
        if k == 0:
            tuer = orte.pop(rng.integers(len(orte))) if n > 1 else None
            if tuer is None:
                orte, tuer = [], 0.5
        s = seed * 10 + k
        wand(f, (X, z0), (-X, z0), y, y + HOCH, (0, -1), mat, holz, orte, tuer, laden, seed=s)
        wand(f, (-X, z1), (X, z1), y, y + HOCH, (0, 1), mat, holz, orte if k else orte[:1], None, laden, seed=s + 1)
        for r in (-1, 1):
            m = max(int(t / 3.2), 1)
            q = [(i + 0.5) / m for i in range(m) if rng.random() < 0.6]
            wand(f, (r * X, z0), (r * X, z1), y, y + HOCH, (r, 0), mat, holz, q, None, None, seed=s + 5 + r)
        if k:
            # Balkenköpfe unter dem Vorsprung
            e = [(-X, y, z0), (X, y, z0), (X, y, z0 + vor), (-X, y, z0 + vor)]
            f.flaeche("balken", e, ao=0.5, var=0.2)
            for i in range(int(b / 0.9) + 1):
                x = -X + 0.15 + i * (b - 0.3) / int(b / 0.9)
                f.kasten("balken", (x, y - 0.09, z0 + 0.12), (0.075, 0.09, 0.2), ohne="Y")
        y += HOCH
    if giebel:
        top = dach(f, -X, X, z0, z1, y, steil, ziegel, first="z", giebel=putz, walm=walm)
        for r in range(gauben):
            pass
    else:
        top = dach(f, -X, X, z0, z1, y, steil, ziegel, giebel=putz, walm=walm)
        for i in range(gauben):
            x = (i + 0.5) / gauben * b * 0.8 - b * 0.4
            gaube(f, x, y + 0.5, z0 + 0.5 / np.tan(np.radians(steil)) + 0.05, ziegel, putz)
    if kamin:
        x = rng.uniform(0.35, 0.6) * X * rng.choice([-1, 1])
        if giebel:
            schornstein(f, x, 0.2 * Z, y, y + (X - abs(x)) * np.tan(np.radians(steil)) + 1.3)
        else:
            schornstein(f, x, 0.3 * Z, y, top + 0.7)
    return y, top
