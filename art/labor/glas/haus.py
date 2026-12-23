"""Gewächshaus im Regen, dazu ein Scheinwerfer und Töpfe. Jede Scheibe ist ein Blatt für sich und sitzt ein wenig
schief im Rahmen, sonst spiegelt das Haus wie ein Rechteck aus dem Rechner."""

import os

import numpy as np
from formen import ZIEL, bewegt, bogen, drehen, drehung, quader, schreiben, sparsam
from skraw import Part

B, L, SOCKEL, WAND, FIRST = 2.6, 4.2, 0.62, 2.25, 3.75
FELD = 0.70
rng = np.random.default_rng(41)


def stab(mat, a, b, breit, tief, oben=(0, 1, 0), fase=0.004):
    """Leiste von a nach b, `tief` in Richtung oben"""
    a, b, o = (np.asarray(v, float) for v in (a, b, oben))
    z = b - a
    l = np.linalg.norm(z)
    z /= l
    x = np.cross(o, z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    return bewegt(quader(mat, (0, 0, 0), (breit / 2, tief / 2, l / 2), fase), (a + b) / 2, np.stack([x, y, z], 1))


def scheibe(ecken, aussen, schief=0.4):
    """Vier Ecken im Kreis. aussen: Richtung nach draußen. schief in Grad"""
    p = np.asarray(ecken, float)
    n = np.cross(p[1] - p[0], p[2] - p[0])
    n /= np.linalg.norm(n)
    if n @ np.asarray(aussen, float) < 0:
        p, n = p[::-1], -n
    m, u = p.mean(0), p[1] - p[0]
    u = u / np.linalg.norm(u)
    v = np.cross(n, u)
    k = np.radians(rng.normal(0, schief, 2))
    p = p + n * ((p - m) @ u * k[0] + (p - m) @ v * k[1])[:, None]
    n = np.cross(p[1] - p[0], p[2] - p[0])
    n /= np.linalg.norm(n)
    uv = np.stack([(p - m) @ u, (p - m) @ v], 1) + rng.uniform(0, 9, 2)
    return Part("glas_haus", p, np.repeat(n[None], 4, 0), np.array([[0, 1, 2], [0, 2, 3]]), uv=uv)


def haus():
    t, e = [], "glas_rahmen"
    zs = np.linspace(-L, L, 13)
    dach = np.array([B, FIRST - WAND, 0]) / np.hypot(B, FIRST - WAND)
    for s in (-1, 1):
        aussen, oben = np.array([s, 0, 0]), np.array([s * dach[1], dach[0], 0])
        auf = np.array([-s * dach[0], dach[1], 0])
        # Sockel aus Ziegeln mit Deckplatte
        t.append(quader("glas_ziegel", (s * B, SOCKEL / 2 - 0.1, 0), (0.12, SOCKEL / 2 + 0.1, L + 0.12), 0.006))
        t.append(quader("glas_stein", (s * B, SOCKEL + 0.025, 0), (0.155, 0.028, L + 0.155), 0.008))
        for y, h in ((SOCKEL + 0.08, 0.05), (1.45, 0.03), (WAND, 0.07)):
            t.append(stab(e, (s * B, y, -L), (s * B, y, L), 0.045, h))
        t.append(stab(e, (s * (B + 0.05), WAND + 0.03, -L - 0.1), (s * (B + 0.05), WAND + 0.03, L + 0.1), 0.11, 0.07))
        for i, z in enumerate(zs):
            d = 0.055 if i % 3 == 0 else 0.028
            t.append(stab(e, (s * B, SOCKEL, z), (s * B, WAND, z), d, d + 0.02, aussen))
            a, b = np.array([s * B, WAND, z]), np.array([0, FIRST, z])
            t.append(stab(e, a, b, d, d + 0.02, oben))
        for i in range(12):
            z0, z1 = zs[i] + 0.012, zs[i + 1] - 0.012
            x = s * (B + 0.012)
            for y0, y1 in ((SOCKEL + 0.1, 1.44), (1.46, WAND - 0.03)):
                if (s, i, y0 > 1) != (1, 8, True):  # eine fehlt
                    t.append(scheibe([(x, y0, z0), (x, y0, z1), (x, y1, z1), (x, y1, z0)], aussen))
            # Dach: drei Scheiben übereinander wie Schindeln
            l = np.hypot(B, FIRST - WAND)
            a = np.array([s * B, WAND, 0]) + oben * 0.02
            for k in range(3):
                u, v = l * k / 3 - 0.02, l * (k + 1) / 3 + 0.02
                p, q = a + auf * u + oben * 0.007, a + auf * v
                t.append(scheibe([p + [0, 0, z0], p + [0, 0, z1], q + [0, 0, z1], q + [0, 0, z0]], oben, 0.15))
    t.append(stab(e, (0, FIRST + 0.03, -L - 0.1), (0, FIRST + 0.03, L + 0.1), 0.10, 0.09))
    # Giebel. Vorn eine offene Tür
    for s in (-1, 1):
        z, n = s * L, np.array([0, 0, s])
        xs = np.linspace(-B, B, 9)
        dach_y = lambda x: WAND + (FIRST - WAND) * (1 - abs(x) / B)
        tuer = 0.66 if s > 0 else 0
        for a, b in ((-B, -tuer), (tuer, B)) if tuer else ((-B, B),):
            m, h = (a + b) / 2, (b - a) / 2
            t.append(quader("glas_ziegel", (m, SOCKEL / 2 - 0.1, z), (h, SOCKEL / 2 + 0.1, 0.12), 0.006))
            t.append(quader("glas_stein", (m, SOCKEL + 0.025, z), (h, 0.028, 0.155), 0.008))
            t.append(stab(e, (a, SOCKEL + 0.08, z), (b, SOCKEL + 0.08, z), 0.045, 0.05))
        t.append(stab(e, (-B, WAND, z), (B, WAND, z), 0.05, 0.07))
        for x in xs:
            unten = WAND if tuer and abs(x) < tuer - 0.01 else SOCKEL
            t.append(stab(e, (x, unten, z), (x, dach_y(x) - 0.01, z), 0.035, 0.05, n))
        for x in (-tuer, tuer) if tuer else ():
            t.append(stab(e, (x, -0.02, z), (x, WAND, z), 0.07, 0.08, n))
        zz = z + s * 0.012
        for x0, x1 in zip(xs[:-1] + 0.014, xs[1:] - 0.014):
            if not (tuer and abs(x0 + x1) / 2 < tuer):
                t.append(scheibe([(x0, SOCKEL + 0.1, zz), (x1, SOCKEL + 0.1, zz), (x1, 1.45, zz), (x0, 1.45, zz)], n))
                t.append(scheibe([(x0, 1.46, zz), (x1, 1.46, zz), (x1, WAND - 0.03, zz), (x0, WAND - 0.03, zz)], n))
            y0, y1 = dach_y(x0) - 0.03, dach_y(x1) - 0.03
            t.append(scheibe([(x0, WAND + 0.03, zz), (x1, WAND + 0.03, zz), (x1, y1, zz), (x0, y0, zz)], n))
    schreiben("haus", t)
    # Türflügel, Angel bei x = 0
    w, h, f = 1.26, 2.14, []
    for a, b in (((0, 0, 0), (0, h, 0)), ((w, 0, 0), (w, h, 0))):
        f.append(stab(e, a, b, 0.06, 0.045, (0, 0, 1)))
    for y in (0.03, 0.72, 1.45, h - 0.03):
        f.append(stab(e, (0, y, 0), (w, y, 0), 0.045, 0.06))
    f.append(quader(e, (w / 2, 0.38, 0), (w / 2 - 0.02, 0.33, 0.009), 0.002))
    f.append(stab(e, (w / 2, 0.72, 0), (w / 2, h, 0), 0.026, 0.035, (0, 0, 1)))
    for x0, x1 in ((0.03, w / 2 - 0.014), (w / 2 + 0.014, w - 0.03)):
        for y0, y1 in ((0.75, 1.43), (1.47, h - 0.05)):
            f.append(scheibe([(x0, y0, 0), (x1, y0, 0), (x1, y1, 0), (x0, y1, 0)], (0, 0, 1)))
    schreiben("haustuer", f)


def drinnen():
    """Boden, Tische an den Wänden, Töpfe"""
    p = [quader("glas_erde", (0, -0.10, 0), (26, 0.095, 26))]
    for i, z in enumerate(np.arange(-L + 0.2, L, 0.52)):
        for j, x in enumerate((-0.52, 0.0, 0.52)):
            q = quader("glas_stein", (0, 0, 0), (0.25, 0.03, 0.25), 0.012)
            d = drehung(rng.normal(0, 0.5), rng.normal(0, 1.2), rng.normal(0, 0.5))
            p.append(bewegt(q, (x, 0.012 + rng.normal(0, 0.003), z), d))
    schreiben("hausboden", p)
    t = []
    for i in range(7):
        t.append(quader("glas_holz", (-0.36 + i * 0.12, 0.80, 0), (0.054, 0.016, 1.9), 0.004))
    for z in (-1.75, 0, 1.75):
        t.append(quader("glas_holz", (0, 0.752, z), (0.42, 0.034, 0.03), 0.004))
        for x in (-0.36, 0.36):
            t.append(quader("glas_holz", (x, 0.36, z), (0.032, 0.36, 0.032), 0.005))
    schreiben("pflanztisch", t)
    for k, (r, h) in enumerate(((0.09, 0.16), (0.14, 0.23))):
        a = [(0, 0.001, 1), (r * 0.68, 0, 1), (r * 0.92, h * 0.78, 1), (r * 1.02, h * 0.79, 1), (r * 1.06, h, 1)]
        a += [(r * 0.95, h, 1), (r * 0.88, h * 0.80, 1), (0, h * 0.84)]
        prof = bogen(a, 3)
        topf = drehen("glas_ton", sparsam(prof[: 3 * 6 + 1]), 40)
        schreiben(f"topf{k}", [topf, drehen("glas_erde", prof[3 * 6 :], 40)])


def scheinwerfer():
    """Lampe eines alten Autos: Schale, Spiegel, Birne, geriffeltes Glas mit Chromring. Blickt nach −z"""
    R = 0.105
    schale = bogen([(0, -0.115), (0.045, -0.105), (0.085, -0.062), (0.104, -0.012), (0.106, 0.012, 1)], 8)
    x = np.linspace(0.013, R - 0.004, 24)
    spiegel = np.stack([x, -0.082 + x * x / (4 * 0.034)], 1)
    q = np.linspace(-np.pi / 2, np.pi * 1.5, 25)
    ring = np.stack([R + 0.004 + 0.009 * np.cos(q), 0.016 + 0.012 * np.sin(q)], 1)
    birne = bogen([(0.0085, -0.080), (0.010, -0.072), (0.0135, -0.052), (0.010, -0.038), (0, -0.034)], 6)
    fassung = bogen([(0, -0.088, 1), (0.012, -0.088, 1), (0.012, -0.074, 1), (0, -0.074, 1)], 2)
    glut = bogen([(0, -0.056), (0.0016, -0.055), (0.0016, -0.051), (0, -0.050)], 3)
    knauf = [(0, -0.17, 1), (0.045, -0.17, 1), (0.04, -0.16), (0.012, -0.145), (0.011, -0.095), (0, -0.09)]
    dreh = drehung(x=-90)
    teile = [
        drehen("glas_lack", sparsam(np.r_[schale, [[0.100, 0.012]], schale[::-1] * [0.955, 0.955]]), 72),
        drehen("glas_chrom", np.r_[spiegel[::-1] - [0, 0.0], spiegel + [0.001, -0.0012]][::-1], 72),
        drehen("glas_chrom", ring, 72),
        drehen("glas_birne", birne, 32),
        drehen("glas_messing", fassung, 24),
        drehen("glas_faden", glut, 12),
        streuglas(R),
        bewegt(drehen("glas_lack", bogen(knauf, 5), 32), dreh=drehung(x=90)),
    ]
    schreiben("scheinwerfer", [bewegt(t, dreh=dreh) for t in teile])


def streuglas(R):
    """Gewölbtes Glas, innen senkrechte Rillen, die den Strahl nach den Seiten auseinanderziehen"""
    nr, nw = 40, 180
    r, w = np.linspace(0, R, nr + 1), np.linspace(0, 2 * np.pi, nw, endpoint=False)
    rr, ww = np.meshgrid(r, w, indexing="ij")
    x, z = rr * np.cos(ww), rr * np.sin(ww)
    kuppel = 0.016 + 0.020 * (1 - (rr / R) ** 2)
    rand = np.clip((R - rr) / 0.008, 0, 1)
    innen = kuppel - 0.004 - 0.0016 * (0.5 + 0.5 * np.cos(x / 0.011 * 2 * np.pi)) * rand
    from formen import kanten

    oben, unten = np.stack([x, kuppel, z], -1).reshape(-1, 3), np.stack([x, innen, z], -1).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(nr), np.arange(nw), indexing="ij")
    a, b = (i * nw + j).ravel(), (i * nw + (j + 1) % nw).ravel()
    c, d = a + nw, b + nw
    f = np.r_[np.stack([a, d, c], 1), np.stack([a, b, d], 1)]
    n = len(oben)
    e = nr * nw + np.arange(nw)
    g = nr * nw + (np.arange(nw) + 1) % nw
    f = np.r_[f, f[:, ::-1] + n, np.stack([e, g, g + n], 1), np.stack([e, g + n, e + n], 1)]
    p = np.r_[oben, unten]
    v = p[f]
    f = f[np.linalg.norm(np.cross(v[:, 1] - v[:, 0], v[:, 2] - v[:, 0]), axis=1) > 1e-12]
    v = p[f]
    if (np.cross(v[:, 0], v[:, 1]) * v[:, 2]).sum() < 0:
        f = f[:, ::-1]
    return kanten("glas_streuglas", p, f, 40)


def pflanzen():
    """Pflanzen des Themas geometrie (Poly Haven, CC0) mit Materialien dieser Szene"""
    import json
    import struct

    arten = {"farn0": "fern_02_b", "farn1": "fern_02_c", "kraut": "celandine_01_c"}
    arten |= {f"gras{k}": f"grass_medium_01_mid_{m}" for k, m in enumerate("abc")}
    for neu, alt in arten.items():
        b = open(os.path.join(ZIEL, "models", f"geometrie_{alt}.skraw"), "rb").read()
        n = struct.unpack("<I", b[4:8])[0]
        h = json.loads(b[8 : 8 + n])
        h["materials"] = ["glas_" + neu.rstrip("012") if len(h["materials"]) == 1 else m for m in h["materials"]]
        k = json.dumps(h).encode()
        k += b" " * (-len(k) % 4)
        with open(os.path.join(ZIEL, "models", f"glas_{neu}.skraw"), "wb") as f:
            f.write(b[:4] + struct.pack("<I", len(k)) + k + b[8 + n :])


def alle():
    haus()
    pflanzen()
    drinnen()
    scheinwerfer()
