from mesh import *

SOLE = -2.6
rng = np.random.default_rng(4)


def gate(wide, y0, y1):
    h, parts = y1 - y0, []
    x = -wide / 2
    k = 0
    M, H, V = [], [], []
    while x < wide / 2 - 0.02:
        b = min(rng.uniform(0.24, 0.34), wide / 2 - x)
        M.append([x + b / 2, h / 2 + rng.normal(0, 0.01), rng.normal(0, 0.006)])
        H.append([b / 2 - 0.004, h / 2, 0.075])
        V.append(rng.random())
        x += b
    parts.append(cuboid("water_plank", M, H, 0.014, wobble(len(M), 0.12, 2), V, rough=0.005))
    for y in np.linspace(0.35, h - 0.35, 5):
        for s in (-1, 1):
            parts.append(
                cuboid("water_plank", [[0, y, s * 0.13]], [[wide / 2, 0.13, 0.06]], 0.016, rough=0.006, var=0.2)
            )
            n = int(wide / 0.42)
            xs = np.linspace(-wide / 2 + 0.2, wide / 2 - 0.2, n)
            k = np.stack([xs, np.full(n, y), np.full(n, s * 0.197)], 1)
            parts.append(cuboid("water_iron", k, [[0.022, 0.022, 0.012]], 0.01, wobble(n, 8, 5)))
    for x in (-wide * 0.33, wide * 0.33):
        for s in (-1, 1):
            parts.append(cuboid("water_iron", [[x, h / 2, s * 0.197]], [[0.045, h / 2, 0.008]], 0.004, rough=0.002))
        w = np.linspace(0, 2 * np.pi, 13)
        ring = np.stack([x + 0.09 * np.cos(w), h + 0.08 + 0.09 * np.sin(w), w * 0], 1)
        parts.append(pipe("water_iron", ring, 0.02, 8, shut=False))
    return parts


def chain(a, b, joint=0.075, r=0.011):
    a, b = np.asarray(a, float), np.asarray(b, float)
    l = np.linalg.norm(b - a)
    n = max(int(l / (joint * 1.32)), 1)
    w = np.linspace(0, 2 * np.pi, 11)
    out = []
    d = (b - a) / l
    q = np.array([1.0, 0, 0]) if abs(d[0]) < 0.9 else np.array([0, 0, 1.0])
    s = np.cross(d, q)
    for k in range(n):
        m = a + (b - a) * (k + 0.5) / n
        e = q if k % 2 else s
        p = m + np.outer(np.cos(w) * joint, d) + np.outer(np.sin(w) * joint * 0.55, e)
        out.append(pipe("water_iron", p, r, 6, shut=False))
    return out


def scaffold(wide, high):
    t, x = [], wide / 2 + 0.38
    for s in (-1, 1):
        for z in (-0.42, 0.42):
            t.append(
                beam(
                    "water_beam", [s * x, -0.3, z], [s * (x - 0.03), high, z * 0.8], 0.26, 0.26, 0.018, rough=0.008
                )
            )
        for y in (0.9, high * 0.55, high - 0.45):
            t.append(beam("water_beam", [s * x, y, -0.6], [s * x, y, 0.6], 0.16, 0.2, rough=0.006))
        t.append(beam("water_beam", [s * (x + 1.25), -0.2, 0], [s * x, high * 0.62, 0], 0.18, 0.2, rough=0.006))
        t.append(
            beam("water_beam", [s * x, high - 1.35, 0], [s * (x - 1.1), high - 0.1, 0], 0.15, 0.18, rough=0.006)
        )
        t.append(cuboid("water_cuboid", [[s * x, -0.05, 0]], [[0.42, 0.32, 0.72]], 0.03, rough=0.01))
    for z in (-0.34, 0.34):
        t.append(beam("water_beam", [-x - 0.55, high, z], [x + 0.55, high, z], 0.24, 0.3, 0.02, rough=0.008))
    wave = [[a, high + 0.36, 0] for a in np.linspace(-x - 0.3, x + 0.3, 9)]
    t.append(pipe("water_beam", wave, 0.13, 14, rough=0.004))
    for a in (-wide * 0.33, wide * 0.33):
        t.append(pipe("water_iron", [[a - 0.16, high + 0.36, 0], [a + 0.16, high + 0.36, 0]], 0.17, 16))
    m = np.array([x + 0.42, high + 0.36, 0])
    w = np.linspace(0, 2 * np.pi, 29)
    wheel = np.stack([m[0] + w * 0, m[1] + 0.72 * np.cos(w), m[2] + 0.72 * np.sin(w)], 1)
    t.append(pipe("water_iron", wheel, 0.045, 8, shut=False))
    for k in range(8):
        a = k * np.pi / 4
        t.append(beam("water_beam", m, m + 0.7 * np.array([0, np.cos(a), np.sin(a)]), 0.06, 0.08))
    n = 26
    w = np.arange(n) * 2 * np.pi / n
    z = np.stack([m[0] + w * 0, m[1] + 0.80 * np.cos(w), m[2] + 0.80 * np.sin(w)], 1)
    D = np.array([rotation(0, np.degrees(a), 0) for a in w])
    t.append(cuboid("water_iron", z, [[0.035, 0.05, 0.03]], 0.008, D))
    for s in (-1, 1):
        r, n = [], int((2 * x + 1.6) / 0.2)
        for k in range(n):
            a = -x - 0.8 + (k + 0.5) * 0.2
            r.append(([a, high + 1.42 + rng.normal(0, 0.008), s * 0.48], [0.098, 0.018, 0.62]))
        D = np.repeat(rotation(0, s * 33, 0)[None], n, 0) @ wobble(n, 0.7, 11)
        t.append(cuboid("water_plank", [q[0] for q in r], [q[1] for q in r], 0.008, D, rough=0.004))
    for a in (-x, x):
        for s in (-1, 1):
            t.append(beam("water_beam", [a, high, s * 0.8], [a, high + 1.62, 0], 0.12, 0.14, rough=0.005))
    return t


def jetty(long=9.0, wide=2.0):
    t, x = [], 0.0
    while x < long:
        b = rng.uniform(0.16, 0.24)
        if rng.random() > 0.03:
            t.append(
                cuboid(
                    "water_plank",
                    [[x + b / 2, 0.71 + rng.normal(0, 0.006), rng.normal(0, 0.02)]],
                    [[b / 2 - 0.006, 0.035, wide / 2 + rng.uniform(-0.03, 0.05)]],
                    0.008,
                    wobble(1, 0.7, int(x * 100)),
                    rng.random(),
                    rough=0.005,
                )
            )
        x += b
    for z in (-wide * 0.36, wide * 0.36):
        t.append(beam("water_beam", [0, 0.58, z], [long, 0.58, z], 0.16, 0.2, rough=0.006))
    for x in np.arange(1.6, long, 2.4):
        for s in (-1, 1):
            z = s * (wide * 0.5 + 0.06)
            upper = rng.uniform(1.0, 1.45)
            p = np.linspace([x, SOLE - 0.4, z * 1.05], [x + rng.normal(0, 0.03), upper, z], 9)
            t.append(pipe("water_stake", p, 0.13 + 0.015 * np.sin(np.arange(9)), 14, rough=0.012, seed=int(x * 7) + s))
        t.append(beam("water_beam", [x, 0.42, -wide * 0.55], [x, 0.42, wide * 0.55], 0.16, 0.2, rough=0.006))
    return t


def poller():
    p = np.array([[0, y, 0] for y in (-0.1, 0.0, 0.12, 0.35, 0.44, 0.47, 0.55, 0.60)])
    r = [0.20, 0.20, 0.13, 0.12, 0.15, 0.20, 0.20, 0.12]
    w = np.linspace(0, 7.5 * np.pi, 90)
    rope = np.stack([0.155 * np.cos(w), 0.10 + w * 0.0085, 0.155 * np.sin(w)], 1)
    return [pipe("water_iron", p, r, 20, rough=0.004), pipe("water_rope", rope, 0.021, 8)]


def lever():
    s = [
        cuboid("water_cuboid", [[0, 0.32, 0]], [[0.34, 0.34, 0.30]], 0.03, rough=0.01),
        cuboid("water_iron", [[-0.13, 0.80, 0], [0.13, 0.80, 0]], [[0.025, 0.2, 0.16]], 0.012, rough=0.003),
        pipe("water_iron", [[-0.2, 0.82, 0], [0.2, 0.82, 0]], 0.03, 12),
    ]
    y = np.linspace(-0.1, 1.05, 8)
    grip = [
        pipe("water_iron", np.stack([y * 0, y, y * 0], 1), 0.026, 10, rough=0.002),
        pipe("water_plank", [[0, 0.82, 0], [0, 0.95, 0], [0, 1.12, 0], [0, 1.16, 0]], [0.034, 0.042, 0.04, 0.02], 12),
    ]
    return s, grip
