"""Grundkörper als (pos, nrm, tris): Drehkörper, Quader mit Fase, Reif. Nur numpy."""

import numpy as np


def glatt(pos, tris):
    """Normalen aus den Flächen, gleiche Orte gemittelt"""
    n = np.zeros_like(pos)
    f = np.cross(pos[tris[:, 1]] - pos[tris[:, 0]], pos[tris[:, 2]] - pos[tris[:, 0]])
    for k in range(3):
        np.add.at(n, tris[:, k], f)
    _, g = np.unique(np.round(pos, 5), axis=0, return_inverse=True)
    g = g.ravel()
    s = np.zeros((g.max() + 1, 3))
    np.add.at(s, g, n)
    n = s[g]
    return n / np.linalg.norm(n, axis=1, keepdims=True).clip(1e-12)


def zusammen(teile):
    p, n, t, k = [], [], [], 0
    for a, b, c in teile:
        p.append(a), n.append(b), t.append(c + k)
        k += len(a)
    return np.concatenate(p), np.concatenate(n), np.concatenate(t)


def gitter(p, zu_u=False, zu_v=False):
    """p (U, V, 3) -> Dreiecke. Mit zu_u/zu_v hängt das Ende am Anfang"""
    u, v = p.shape[:2]
    i, j = np.meshgrid(np.arange(u - (not zu_u)), np.arange(v - (not zu_v)), indexing="ij")
    i2, j2 = (i + 1) % u, (j + 1) % v
    a, b, c, d = (x.ravel() for x in (i * v + j, i2 * v + j, i2 * v + j2, i * v + j2))
    return np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)]).astype(np.uint32)


def drehen(profil, n=64, kantig=None):
    """Profil [(r, y), …] von unten nach oben um y. kantig = Zahl der Seiten, sonst rund.
    Jeder Abschnitt bekommt eigene Ecken, damit Kanten scharf bleiben; Fasen stehen im Profil"""
    r, y = np.array(profil, float).T
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    k = np.ones(n)
    if kantig:
        s = np.pi / kantig
        k = np.cos(s) / np.cos((w + s) % (2 * s) - s)
    x = np.stack([np.cos(w) * k, np.zeros(n), np.sin(w) * k], -1)
    pos = x[None] * r[:, None, None]
    pos[..., 1] = y[:, None]
    t = gitter(pos, zu_v=True)
    pos = pos.reshape(-1, 3)
    # weich über alles, die Fasen halten die Kanten
    return pos, glatt(pos, t), t


def quader(mitte, halb, fase, rng=None, wackeln=0.0):
    """Quader mit Fase. wackeln = zufällig verschobene Ecken (m), damit nichts gestanzt aussieht"""
    h, f = np.array(halb, float), fase
    ecken, flaechen = [], []
    v = np.array([[sx, sy, sz] for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)], float)
    if rng is not None:
        v_ab = rng.uniform(-wackeln, wackeln, (8, 3))
    else:
        v_ab = np.zeros((8, 3))
    # drei Punkte je Ecke, einer je anliegender Fläche
    for i, s in enumerate(v):
        for a in range(3):
            p = s * (h - f)
            p[a] = s[a] * h[a]
            ecken.append(p + v_ab[i])
    e = np.array(ecken)
    nr = lambda i, a: i * 3 + a
    ix = lambda sx, sy, sz: (sx > 0) * 4 + (sy > 0) * 2 + (sz > 0)
    for a in range(3):
        b, c = (a + 1) % 3, (a + 2) % 3
        for s in (-1, 1):
            q = []
            for sb, sc in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                z = [0, 0, 0]
                z[a], z[b], z[c] = s, sb, sc
                q.append(nr(ix(*z), a))
            flaechen.append(q if s > 0 else q[::-1])
        # Fasen entlang der Kanten in Richtung a
        for sb in (-1, 1):
            for sc in (-1, 1):
                z0, z1 = [0, 0, 0], [0, 0, 0]
                z0[a], z1[a] = -1, 1
                z0[b] = z1[b] = sb
                z0[c] = z1[c] = sc
                q = [nr(ix(*z0), b), nr(ix(*z1), b), nr(ix(*z1), c), nr(ix(*z0), c)]
                flaechen.append(q if sb * sc < 0 else q[::-1])
    t = []
    for q in flaechen:
        t += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
    for i, s in enumerate(v):
        q = [nr(i, 0), nr(i, 1), nr(i, 2)]
        t.append(q if s.prod() > 0 else q[::-1])
    t = np.array(t, np.uint32)
    # nach außen drehen
    m = e[t].mean(1)
    nf = np.cross(e[t[:, 1]] - e[t[:, 0]], e[t[:, 2]] - e[t[:, 0]])
    dreh = (nf * m).sum(1) < 0
    t[dreh] = t[dreh][:, ::-1]
    # flache Flächen: jede Seite mit eigenen Ecken
    pos = e[t].reshape(-1, 3)
    n = np.repeat(np.cross(pos[1::3] - pos[::3], pos[2::3] - pos[::3]), 3, axis=0)
    n /= np.linalg.norm(n, axis=1, keepdims=True).clip(1e-12)
    return pos + np.array(mitte, float), n, np.arange(len(pos), dtype=np.uint32).reshape(-1, 3)


def reif(r, breit, dick, fase=0.006, n=160, kerben=0, tief=0.004):
    """Band wie bei einer Armillarsphäre: liegt in der xz-Ebene, `breit` entlang y. Kerben = Gradteilung oben"""
    b, d, f = breit / 2, dick / 2, fase
    q = [(d, -b + f), (d, b - f), (d - f, b), (-d + f, b), (-d, b - f), (-d, -b + f), (-d + f, -b), (d - f, -b)]
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    teile = []
    for i in range(len(q)):
        (r0, y0), (r1, y1) = q[i], q[(i + 1) % len(q)]
        p = np.zeros((2, n, 3))
        for k, (rr, yy) in enumerate(((r0, y0), (r1, y1))):
            p[k, :, 0], p[k, :, 1], p[k, :, 2] = np.cos(w) * (r + rr), yy, np.sin(w) * (r + rr)
        t = gitter(p, zu_v=True)
        p = p.reshape(-1, 3)
        nn = np.zeros_like(p)
        nr, ny = y1 - y0, r0 - r1
        nn[:, 0], nn[:, 1], nn[:, 2] = np.cos(np.tile(w, 2)) * nr, ny, np.sin(np.tile(w, 2)) * nr
        nn /= np.linalg.norm(nn, axis=1, keepdims=True)
        f0 = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
        dreh = (f0 * nn[t[:, 0]]).sum(1) < 0
        t[dreh] = t[dreh][:, ::-1]
        teile.append((p, nn, t))
    for k in range(kerben):
        a = 2 * np.pi * k / kerben
        lang = b * (0.8 if k % 5 == 0 else 0.42)
        p, nn, t = quader((0, 0, 0), (tief, lang * 0.5, 0.0035), 0.001)
        p = p + [r + d + tief * 0.6, b * 0.9 - lang * 0.5, 0]
        c, s = np.cos(a), np.sin(a)
        m = np.array([[c, 0, -s], [0, 1, 0], [s, 0, c]])
        teile.append((p @ m.T, nn @ m.T, t))
    return zusammen(teile)


def kugel(r, n=64):
    v = np.linspace(0, np.pi, n // 2 + 1)
    pos, nrm, t = drehen([(r * np.sin(a), -r * np.cos(a)) for a in v], n)
    return pos, pos / np.linalg.norm(pos, axis=1, keepdims=True).clip(1e-9), t


def kippen(teil, gier=0.0, nick=0.0, roll=0.0, um=(0, 0, 0)):
    p, n, t = teil
    a, b, c = np.radians([gier, nick, roll])
    y = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    x = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    z = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
    m = y @ x @ z
    return p @ m.T + np.array(um, float), n @ m.T, t
