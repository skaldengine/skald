"""Boot, Kisten und Fässer. python art/labor/wasser/boot.py -> games/labor/models/wasser_{boot,kiste,fass,balken}.skraw

Der Rumpf folgt derselben Formel wie `BoatDesc` in phys/hull.rs und `in_hull` in shaders/water_live.slang, sonst stünde
Wasser im Boot oder ein Spalt daneben."""

from netz import *

LANG, BREIT, HOCH, BUG = 5.2, 1.75, 0.80, 2.2
rng = np.random.default_rng(8)


def rumpf(t, s, innen=0.0):
    """Ort auf der Bordwand. t: −1 Bug bis 1 Heck, s: 0 Kiel bis 1 Dollbord. Mitte des Rumpfs = Ursprung"""
    t, s = np.broadcast_arrays(np.asarray(t, float), np.asarray(s, float))
    b = BREIT / 2 * np.clip(1 - np.abs(t) ** BUG, 0, 1)
    w = 0.6 + 0.4 * np.sqrt(np.clip(s, 0, 1))
    auf = HOCH * 0.35 * np.abs(t) ** 4
    y = -HOCH / 2 + auf + s * (HOCH - auf)
    return np.stack([np.maximum(b * w - innen, 0), y, t * LANG / 2 * (1 - innen * 0.25)], -1)


def boot():
    t = []
    tt = np.linspace(-0.995, 0.995, 61)
    gaenge = 6
    for seite in (-1, 1):
        for k in range(gaenge):
            # Klinker: Jeder Gang steht unten über den darunter hinaus
            s = np.linspace(k / gaenge, (k + 1.12) / gaenge, 4).clip(0, 1)
            T, S = np.meshgrid(tt, s, indexing="ij")
            p = rumpf(T, S)
            vor = 0.020 * (1 - np.linspace(0, 1, 4))[None, :] * np.clip((1 - np.abs(T)) * 9, 0, 1)
            p[..., 0] += vor
            p[..., 0] *= seite
            p = p.reshape(-1, 3)
            p[:, 0] += 0.003 * fbm(p * 5, 3, k)
            f = flaeche("wasser_bootsholz", p, len(tt), 4, var=rng.random(), beide=False)
            raus = np.sign((f.nrm[:, 0] * seite).mean())
            f.nrm = f.nrm * raus
            f.tris = richtig(f.pos, f.nrm, f.tris)
            t.append(f)
            innen = rumpf(T, S, 0.028)
            innen[..., 0] *= seite
            g = flaeche("wasser_bootsholz", innen.reshape(-1, 3), len(tt), 4, var=rng.random(), ao=0.75)
            g.nrm = g.nrm * -np.sign((g.nrm[:, 0] * seite).mean())
            g.tris = richtig(g.pos, g.nrm, g.tris)
            t.append(g)
        # Dollbord
        rand = rumpf(np.linspace(-0.985, 0.985, 41), 1.0, 0.012)
        rand[:, 0] *= seite
        rand[:, 1] += 0.012
        for a, b in zip(rand[:-1], rand[1:]):
            t.append(balken("wasser_bootskante", a, b, 0.075, 0.045, 0.012, var=0.3))
        # Spanten
        for z in np.linspace(-0.78, 0.78, 12):
            p = rumpf(np.full(9, z), np.linspace(0.0, 0.97, 9), 0.05)
            p[:, 0] *= seite
            for a, b in zip(p[:-1], p[1:]):
                t.append(balken("wasser_bootskante", a, b, 0.045, 0.045, 0.01, auf=(0, 0, 1), var=0.5, ao=0.8))
    # Boden, Kiel, Steven
    for x in np.arange(-0.42, 0.43, 0.14):
        z = np.linspace(-0.80, 0.80, 15)
        ok = np.abs(x) < BREIT / 2 * (1 - np.abs(z) ** BUG) * 0.6 - 0.03
        z = z[ok]
        if len(z) < 2:
            continue
        a, b = [x, -HOCH / 2 + 0.085, z[0] * LANG / 2], [x, -HOCH / 2 + 0.085, z[-1] * LANG / 2]
        t.append(balken("wasser_bohle", a, b, 0.128, 0.028, 0.007, var=rng.random(), rauh=0.004, ao=0.8))
    boden_ = rumpf(tt, 0.0)
    P = np.concatenate([boden_ * [-1, 1, 1], boden_], 1).reshape(-1, 3)
    f = flaeche("wasser_bootsholz", P, len(tt), 2, var=0.3)
    f.nrm = f.nrm * -np.sign(f.nrm[:, 1:2])
    f.tris = richtig(f.pos, f.nrm, f.tris)
    t.append(f)
    for s in (-1, 1):
        w = np.linspace(0, 1.12, 8)
        p = np.stack([w * 0, -HOCH / 2 + 0.02 + w * (HOCH + 0.02), s * (LANG / 2 * (0.93 + 0.085 * w**0.6))], 1)
        for a, b in zip(p[:-1], p[1:]):
            t.append(balken("wasser_bootskante", a, b, 0.09, 0.13, 0.015, var=0.2))
    # Ruderbänke
    for z in (-1.35, -0.1, 1.2):
        b = BREIT / 2 * (1 - abs(z / LANG * 2) ** BUG) * 0.93
        for k in (-1, 0.02, 1.04):
            t.append(
                quader(
                    "wasser_bohle",
                    [[0, 0.12, z + k * 0.105]],
                    [[b - 0.02, 0.018, 0.05]],
                    0.008,
                    var=rng.random(),
                    rauh=0.003,
                )
            )
    # Seilrolle und Dollen
    w = np.linspace(0, 9 * np.pi, 110)
    r = 0.09 + 0.006 * w
    t.append(
        rohr(
            "wasser_seil",
            np.stack([0.15 + r * np.cos(w), -0.285 + 0.012 * np.sin(w * 0.37), 1.75 + r * np.sin(w)], 1),
            0.014,
            8,
        )
    )
    for s in (-1, 1):
        for z in (0.15, 1.45):
            x = s * (rumpf(z / LANG * 2, 1.0)[0] - 0.01)
            for d in (-0.05, 0.05):
                t.append(rohr("wasser_eisen", [[x, 0.40, z + d], [x, 0.53, z + d]], 0.011, 8))
    schreibe("boot", t)


def kiste():
    t, h = [], 0.42
    for a in range(3):
        for s in (-1, 1):
            b, c = (a + 1) % 3, (a + 2) % 3
            n = 5
            for k in range(n):
                m, q = np.zeros(3), np.zeros(3)
                m[a], m[b] = s * (h - 0.032), (k + 0.5) / n * 2 * h * 0.97 - h * 0.97
                q[a], q[b], q[c] = 0.013, h / n - 0.004, h - 0.03
                t.append(quader("wasser_bohle", [m], [q], 0.006, wackel(1, 0.35, k + a * 7), rng.random(), rauh=0.004))
            for e in (-1, 1):
                m, q = np.zeros(3), np.zeros(3)
                m[a], m[b], q[a], q[b], q[c] = s * (h - 0.008), e * (h - 0.05), 0.014, 0.05, h
                t.append(quader("wasser_bohle", [m], [q], 0.007, var=0.75, rauh=0.004))
                for d in (-0.8, -0.27, 0.27, 0.8):
                    m2 = m.copy()
                    m2[a], m2[c] = s * (h + 0.007), d * h
                    q2 = np.full(3, 0.011)
                    q2[a] = 0.004
                    t.append(quader("wasser_eisen", [m2], [q2], 0.004))
    schreibe("kiste", t)


def fass():
    r, h, n, t = 0.33, 0.46, 18, []
    y = np.linspace(-h, h, 11)
    bauch = r * (0.82 + 0.18 * np.cos(y / h * 1.35))
    for k in range(n):
        w = (np.linspace(0, 1, 4) + k) * 2 * np.pi / n
        w[0] += 0.012
        w[-1] -= 0.012
        W, Y = np.meshgrid(w, y, indexing="ij")
        R = np.broadcast_to(bauch, W.shape) * (1 + 0.004 * rng.normal())
        p = np.stack([R * np.cos(W), Y, R * np.sin(W)], -1)
        f = flaeche("wasser_bohle", p.reshape(-1, 3), 4, len(y), var=rng.random())
        a = f.pos * [1, 0, 1]
        f.nrm = f.nrm * np.sign((f.nrm * a).sum(1, keepdims=True))
        f.tris = richtig(f.pos, f.nrm, f.tris)
        t.append(f)
    for a in (-0.40, -0.24, 0.24, 0.40):
        w = np.linspace(0, 2 * np.pi, 33)
        q = np.interp(a, y, bauch) + 0.004
        for d in (-0.018, 0, 0.018):
            t.append(
                rohr("wasser_eisen", np.stack([q * np.cos(w), w * 0 + a + d, q * np.sin(w)], 1), 0.011, 6, zu=False)
            )
    for s in (-1, 1):
        for k in range(5):
            x = (k - 2) * 0.108
            b = np.sqrt(max((r * 0.84) ** 2 - x * x, 0.01))
            t.append(quader("wasser_bohle", [[x, s * (h - 0.03), 0]], [[0.052, 0.012, b]], 0.005, var=rng.random()))
    t.append(rohr("wasser_moertel", [[0, -h + 0.03, 0], [0, h - 0.03, 0]], 0.26, 16, ao=0.4))
    schreibe("fass", t)


def treibholz():
    y = np.linspace(-1.3, 1.3, 12)
    p = np.stack([0.03 * np.sin(y * 2), 0.02 * np.cos(y * 3), y], 1)
    schreibe("balken", [rohr("wasser_pfahl", p, 0.13 + 0.012 * np.sin(y * 4), 14, rauh=0.014)])


if __name__ == "__main__":
    boot(), kiste(), fass(), treibholz()
