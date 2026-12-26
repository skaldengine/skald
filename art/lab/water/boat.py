from mesh import *

LONG, WIDE, HIGH, NOSE = 5.2, 1.75, 0.80, 2.2
rng = np.random.default_rng(8)


def trunk(t, s, inside=0.0):
    t, s = np.broadcast_arrays(np.asarray(t, float), np.asarray(s, float))
    b = WIDE / 2 * np.clip(1 - np.abs(t) ** NOSE, 0, 1)
    w = 0.6 + 0.4 * np.sqrt(np.clip(s, 0, 1))
    onto = HIGH * 0.35 * np.abs(t) ** 4
    y = -HIGH / 2 + onto + s * (HIGH - onto)
    return np.stack([np.maximum(b * w - inside, 0), y, t * LONG / 2 * (1 - inside * 0.25)], -1)


def boat():
    t = []
    tt = np.linspace(-0.995, 0.995, 61)
    courses = 6
    for side in (-1, 1):
        for k in range(courses):
            s = np.linspace(k / courses, (k + 1.12) / courses, 4).clip(0, 1)
            T, S = np.meshgrid(tt, s, indexing="ij")
            p = trunk(T, S)
            before = 0.020 * (1 - np.linspace(0, 1, 4))[None, :] * np.clip((1 - np.abs(T)) * 9, 0, 1)
            p[..., 0] += before
            p[..., 0] *= side
            p = p.reshape(-1, 3)
            p[:, 0] += 0.003 * fbm(p * 5, 3, k)
            f = area("water_boatwood", p, len(tt), 4, var=rng.random(), both=False)
            out = np.sign((f.nrm[:, 0] * side).mean())
            f.nrm = f.nrm * out
            f.tris = correct(f.pos, f.nrm, f.tris)
            t.append(f)
            inside = trunk(T, S, 0.028)
            inside[..., 0] *= side
            g = area("water_boatwood", inside.reshape(-1, 3), len(tt), 4, var=rng.random(), ao=0.75)
            g.nrm = g.nrm * -np.sign((g.nrm[:, 0] * side).mean())
            g.tris = correct(g.pos, g.nrm, g.tris)
            t.append(g)
        rand = trunk(np.linspace(-0.985, 0.985, 41), 1.0, 0.012)
        rand[:, 0] *= side
        rand[:, 1] += 0.012
        for a, b in zip(rand[:-1], rand[1:]):
            t.append(beam("water_boatedge", a, b, 0.075, 0.045, 0.012, var=0.3))
        for z in np.linspace(-0.78, 0.78, 12):
            p = trunk(np.full(9, z), np.linspace(0.0, 0.97, 9), 0.05)
            p[:, 0] *= side
            for a, b in zip(p[:-1], p[1:]):
                t.append(beam("water_boatedge", a, b, 0.045, 0.045, 0.01, onto=(0, 0, 1), var=0.5, ao=0.8))
    for x in np.arange(-0.42, 0.43, 0.14):
        z = np.linspace(-0.80, 0.80, 15)
        ok = np.abs(x) < WIDE / 2 * (1 - np.abs(z) ** NOSE) * 0.6 - 0.03
        z = z[ok]
        if len(z) < 2:
            continue
        a, b = [x, -HIGH / 2 + 0.085, z[0] * LONG / 2], [x, -HIGH / 2 + 0.085, z[-1] * LONG / 2]
        t.append(beam("water_plank", a, b, 0.128, 0.028, 0.007, var=rng.random(), rough=0.004, ao=0.8))
    ground_ = trunk(tt, 0.0)
    P = np.concatenate([ground_ * [-1, 1, 1], ground_], 1).reshape(-1, 3)
    f = area("water_boatwood", P, len(tt), 2, var=0.3)
    f.nrm = f.nrm * -np.sign(f.nrm[:, 1:2])
    f.tris = correct(f.pos, f.nrm, f.tris)
    t.append(f)
    for s in (-1, 1):
        w = np.linspace(0, 1.12, 8)
        p = np.stack([w * 0, -HIGH / 2 + 0.02 + w * (HIGH + 0.02), s * (LONG / 2 * (0.93 + 0.085 * w**0.6))], 1)
        for a, b in zip(p[:-1], p[1:]):
            t.append(beam("water_boatedge", a, b, 0.09, 0.13, 0.015, var=0.2))
    for z in (-1.35, -0.1, 1.2):
        b = WIDE / 2 * (1 - abs(z / LONG * 2) ** NOSE) * 0.93
        for k in (-1, 0.02, 1.04):
            t.append(
                cuboid(
                    "water_plank",
                    [[0, 0.12, z + k * 0.105]],
                    [[b - 0.02, 0.018, 0.05]],
                    0.008,
                    var=rng.random(),
                    rough=0.003,
                )
            )
    w = np.linspace(0, 9 * np.pi, 110)
    r = 0.09 + 0.006 * w
    t.append(
        pipe(
            "water_rope",
            np.stack([0.15 + r * np.cos(w), -0.285 + 0.012 * np.sin(w * 0.37), 1.75 + r * np.sin(w)], 1),
            0.014,
            8,
        )
    )
    for s in (-1, 1):
        for z in (0.15, 1.45):
            x = s * (trunk(z / LONG * 2, 1.0)[0] - 0.01)
            for d in (-0.05, 0.05):
                t.append(pipe("water_iron", [[x, 0.40, z + d], [x, 0.53, z + d]], 0.011, 8))
    emit("boat", t)


def crate():
    t, h = [], 0.42
    for a in range(3):
        for s in (-1, 1):
            b, c = (a + 1) % 3, (a + 2) % 3
            n = 5
            for k in range(n):
                m, q = np.zeros(3), np.zeros(3)
                m[a], m[b] = s * (h - 0.032), (k + 0.5) / n * 2 * h * 0.97 - h * 0.97
                q[a], q[b], q[c] = 0.013, h / n - 0.004, h - 0.03
                t.append(cuboid("water_plank", [m], [q], 0.006, wobble(1, 0.35, k + a * 7), rng.random(), rough=0.004))
            for e in (-1, 1):
                m, q = np.zeros(3), np.zeros(3)
                m[a], m[b], q[a], q[b], q[c] = s * (h - 0.008), e * (h - 0.05), 0.014, 0.05, h
                t.append(cuboid("water_plank", [m], [q], 0.007, var=0.75, rough=0.004))
                for d in (-0.8, -0.27, 0.27, 0.8):
                    m2 = m.copy()
                    m2[a], m2[c] = s * (h + 0.007), d * h
                    q2 = np.full(3, 0.011)
                    q2[a] = 0.004
                    t.append(cuboid("water_iron", [m2], [q2], 0.004))
    emit("crate", t)


def barrel():
    r, h, n, t = 0.33, 0.46, 18, []
    y = np.linspace(-h, h, 11)
    belly = r * (0.82 + 0.18 * np.cos(y / h * 1.35))
    for k in range(n):
        w = (np.linspace(0, 1, 4) + k) * 2 * np.pi / n
        w[0] += 0.012
        w[-1] -= 0.012
        W, Y = np.meshgrid(w, y, indexing="ij")
        R = np.broadcast_to(belly, W.shape) * (1 + 0.004 * rng.normal())
        p = np.stack([R * np.cos(W), Y, R * np.sin(W)], -1)
        f = area("water_plank", p.reshape(-1, 3), 4, len(y), var=rng.random())
        a = f.pos * [1, 0, 1]
        f.nrm = f.nrm * np.sign((f.nrm * a).sum(1, keepdims=True))
        f.tris = correct(f.pos, f.nrm, f.tris)
        t.append(f)
    for a in (-0.40, -0.24, 0.24, 0.40):
        w = np.linspace(0, 2 * np.pi, 33)
        q = np.interp(a, y, belly) + 0.004
        for d in (-0.018, 0, 0.018):
            t.append(
                pipe("water_iron", np.stack([q * np.cos(w), w * 0 + a + d, q * np.sin(w)], 1), 0.011, 6, shut=False)
            )
    for s in (-1, 1):
        for k in range(5):
            x = (k - 2) * 0.108
            b = np.sqrt(max((r * 0.84) ** 2 - x * x, 0.01))
            t.append(cuboid("water_plank", [[x, s * (h - 0.03), 0]], [[0.052, 0.012, b]], 0.005, var=rng.random()))
    t.append(pipe("water_mortar", [[0, -h + 0.03, 0], [0, h - 0.03, 0]], 0.26, 16, ao=0.4))
    emit("barrel", t)


def driftwood():
    y = np.linspace(-1.3, 1.3, 12)
    p = np.stack([0.03 * np.sin(y * 2), 0.02 * np.cos(y * 3), y], 1)
    emit("beam", [pipe("water_stake", p, 0.13 + 0.012 * np.sin(y * 4), 14, rough=0.014)])


if __name__ == "__main__":
    boat(), crate(), barrel(), driftwood()
