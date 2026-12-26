from devices import *

QUAY, SQUARE = 0.9, 3.3


def rampart(a, b, y0, y1, thick=0.5, seed=1, crown=True, pose=0.42):
    r = np.random.default_rng(seed)
    a, b = np.array(a, float), np.array(b, float)
    long = np.linalg.norm(b - a)
    t = (b - a) / long
    n = np.array([t[1], -t[0]])
    yaw = np.degrees(np.arctan2(-t[1], t[0]))
    D = rotation(yaw)
    M, H, R, V, A = [], [], [], [], []
    y, k = y0, 0
    high = y1 - y0 - (0.24 if crown else 0)
    layers = max(int(round(high / pose)), 1)
    for k in range(layers):
        h = high / layers
        s = -r.random() * 0.8
        while s < long:
            l = r.uniform(0.55, 1.25)
            u, v = max(s, 0), min(s + l, long)
            s += l
            if v - u < 0.12:
                continue
            before = r.normal(0, 0.012)
            m = a + t * (u + v) / 2 - n * (thick / 2 - before)
            M.append([m[0], y + h / 2, m[1]])
            H.append([(v - u) / 2 - 0.007, h / 2 - 0.007, thick / 2])
            R.append(D @ rotation(*(r.normal(0, 0.45, 3))))
            V.append(r.random())
            A.append(r.uniform(0.82, 1))
        y += h
    if crown:
        s = 0
        while s < long - 0.05:
            l = min(r.uniform(1.0, 1.7), long - s)
            if long - s - l < 0.4:
                l = long - s
            m = a + t * (s + l / 2) - n * (thick / 2 - 0.05 + 0.12)
            M.append([m[0], y1 - 0.12 + r.normal(0, 0.004), m[1]])
            H.append([l / 2 - 0.006, 0.12, thick / 2 + 0.12])
            R.append(D @ rotation(*(r.normal(0, 0.2, 3))))
            V.append(r.random())
            A.append(1)
            s += l
    stones = cuboid("water_cuboid", M, H, 0.022, np.array(R), V, A, 0.007, seed)
    m = (a + b) / 2 - n * (thick / 2 + 0.05)
    behind = cuboid(
        "water_mortar",
        [[m[0], (y0 + y1) / 2 - 0.06, m[1]]],
        [[long / 2 - 0.07, (y1 - y0) / 2 - 0.08, thick / 2]],
        0.01,
        D[None],
        ao=0.55,
    )
    return [stones, behind]


def paving(x, z, y, seed=0, dx=0.4):
    f = lambda X, Z: y + 0.02 * fbm(np.stack([X * 0.4, Z * 0.4, X * 0 + seed], -1).reshape(-1, 3), 3).reshape(X.shape)
    g = lambda a: np.linspace(a[0], a[1], max(int((a[1] - a[0]) / dx), 2) + 1)
    return ground("water_paving", f, g(x), g(z))


def stairs():
    n, t = 14, []
    kick, stage = 7 / n, (SQUARE - QUAY) / n
    for k in range(n):
        x = -1.7
        while x < 1.7 - 0.05:
            b = min(rng.uniform(0.7, 1.3), 1.7 - x)
            if 1.7 - x - b < 0.3:
                b = 1.7 - x
            y = (k + 1) * stage
            t.append(
                cuboid(
                    "water_cuboid",
                    [[x + b / 2, y / 2, -(k + 0.5) * kick - 0.02]],
                    [[b / 2 - 0.005, y / 2, kick / 2 + 0.03]],
                    0.018,
                    var=rng.random(),
                    rough=0.006,
                )
            )
            x += b
    return t


def terrain(X, Z):
    P = np.stack([X * 0.09, Z * 0.09, X * 0], -1).reshape(-1, 3)
    r = fbm(P, 5).reshape(X.shape)
    fine = fbm(P * 7, 4, 9).reshape(X.shape)
    s = lambda a, b, v: np.clip((v - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((v - a) / (b - a), 0, 1))
    upper = s(-7.6, -8.4, Z)
    land = QUAY - 0.05 + (SQUARE - QUAY) * upper
    outside = np.maximum(np.abs(X) - 24, 0)
    north, sued = np.maximum(-30 - Z, 0), np.maximum(Z - 33, 0)
    way = np.hypot(np.hypot(outside, north), sued)
    hill = way * 0.16 + s(4, 40, way) * (9 + 11 * r) + s(0, 6, way) * fine * 0.7
    gentle = QUAY + (SQUARE - QUAY) * s(6, -16, Z)
    land = land + (gentle - land) * s(24.5, 28, np.abs(X)) + hill
    ramp = SOLE + (QUAY + 0.6 - SOLE) * np.clip((Z - 15.5) / 18.5, 0, 1) ** 1.25
    base = np.maximum(SOLE + 0.10 * r + 0.05 * fine, ramp + 0.12 * fine + 0.10 * r)
    inside = (np.abs(X) < 18.55) & (Z > -8.5) & (Z < 34)
    h = np.where(inside, np.minimum(base, land + 5), land)
    k = s(30, 35, Z) * (np.abs(X) < 18.55)
    h = h + (land - h) * np.where(Z > 30, k, 0)
    h = np.where((np.abs(X) < 3.45) & (Z > -22.6) & (Z < -8.2), SOLE, h)
    channel = np.clip((np.abs(X) - 4.2) / 2.4, 0, 1)
    k = (Z <= -22.6) & (Z > -47) & (np.abs(X) < 6.8)
    embankment = 0.6 + 0.08 * r + (SQUARE + 0.1 - 0.6) * channel
    h = np.where(k & (Z < -24), np.minimum(h, embankment), h)
    h = np.where(k & (Z >= -24) & (np.abs(X) < 3.45), 0.6, h)
    return h


def everything():
    lock = rampart([3, -8.0], [3, -22.2], SOLE, SQUARE, 0.8, 2) + rampart([-3, -22.2], [-3, -8.0], SOLE, SQUARE, 0.8, 3)
    lock += rampart([3, -22.2], [-3, -22.2], SOLE, 0.62, 0.8, 4, crown=True)
    lock += rampart([18, -8], [3.0, -8], SOLE, SQUARE, 0.8, 5) + rampart([-3.0, -8], [-18, -8], SOLE, SQUARE, 0.8, 6)
    lock += rampart([24.5, -8], [18, -8], QUAY, SQUARE, 0.7, 12) + rampart(
        [-18, -8], [-24.5, -8], QUAY, SQUARE, 0.7, 13
    )
    emit("lock", lock)
    quay = rampart([18, 33], [18, -8], SOLE, QUAY, 0.8, 7) + rampart([-18, -8], [-18, 33], SOLE, QUAY, 0.8, 8)
    emit("quay", quay)
    emit(
        "paving",
        [
            paving([18.9, 23.6], [-7.9, 31], QUAY, 1),
            paving([-23.6, -18.9], [-7.9, 31], QUAY, 2),
            paving([3.9, 21], [-27, -8.9], SQUARE, 3),
            paving([-21, -3.9], [-27, -8.9], SQUARE, 4),
        ],
    )
    emit("gate", gate(5.9, SOLE, SQUARE + 0.2))
    emit("gate_upper", gate(5.9, 0.6, SQUARE + 0.2))
    emit("scaffold", scaffold(5.9, 6.4))
    emit("stairs", stairs())
    emit("jetty", jetty())
    emit("poller", poller())
    s, g = lever()
    emit("lever", s)
    emit("grip", g)
    emit("chain", chain([0, 0, 0], [0, 3.0, 0]))

    heightmap("water.hgt", 641, -80.0, 0.25, terrain)
    x = np.unique(
        np.concatenate(
            [
                np.arange(-80, -28, 1.0),
                np.arange(-28, 28.01, 0.25),
                np.arange(29, 80.01, 1.0),
                [-18.56, -18.54, 18.54, 18.56, -3.46, -3.44, 3.44, 3.46],
            ]
        )
    )
    z = np.unique(
        np.concatenate(
            [
                np.arange(-80, -50, 1.0),
                np.arange(-50, 40.01, 0.25),
                np.arange(41, 80.01, 1.0),
                [-8.51, -8.49, -22.61, -22.59],
            ]
        )
    )

    def colour(X, Z):
        P = np.stack([X * 0.3, Z * 0.3, X * 0], -1).reshape(-1, 3)
        n = fbm(P, 4, 5).reshape(X.shape)
        inside = (np.abs(X) < 18.6) & (Z > -8.6) & (Z < 36)
        bald = np.where(inside, 1.0, 0.0)
        rand = np.clip(1.4 - (np.maximum(np.abs(X) - 23, 0) + np.maximum(-26 - Z, 0) + np.maximum(Z - 34, 0)) / 3, 0, 1)
        bald = np.maximum(bald, np.clip(rand + n * 0.5, 0, 1))
        k = (np.abs(X) < 6.5) & (Z < -22) & (Z > -48)
        bald = np.where(k, np.maximum(bald, 0.9), bald)
        return np.stack([bald, np.clip(0.3 + n * 0.8, 0, 1) * (1 - bald), X * 0], -1)

    emit("terrain", [ground("water_ground", terrain, x, z, colour)])


if __name__ == "__main__":
    everything()
