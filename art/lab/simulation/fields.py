import os
import numpy as np
from form import P, TARGET, fbm, noised
from land import height
from skraw import Part, write
from town import LAND, RAMPART, MIDDLE, dist, new, plan, streets

RINGS = [(RAMPART + 24, LAND[0] - 27), (LAND[0] + 27, LAND[1] - 27), (LAND[1] + 27, LAND[1] + 135)]
SORTS = dict(
    grain=("grain", 0.72, 5, (4.5, 9), 0.2, 0.65),
    sowing=("sowing", 0.26, 4, (4.5, 9), 0.12, 0.3),
    stubble=("stubble", 0.12, 3, (6, 10), 0.05, 0),
    field=("clod", 0.26, 3, (2.2, 3.4), 0.17, 0),
    cabbage=("clod", 0.16, 1, (1.6, 1.8), 0.07, 0),
    lavender=("clod", 0.18, 1, (1.6, 1.8), 0.09, 0),
    brache=("brache", 0.18, 2, (5, 9), 0.08, 0.5),
)
MESH = 3.5
PLANTS = [
    (["blades_0", "blades_1", "blades_2"], ["grain"], 3.2, 0, 1.1, 0.3, (0.85, 1.12), 190),
    (["blades_0", "blades_1", "blades_2"], ["grain"], 0.35, 0, 0, 0.5, (0.95, 1.2), 150),
    (["sowing_0", "sowing_1", "sowing_2"], ["sowing"], 2.6, 0, 0.8, 0.25, (0.7, 1.05), 120),
    (["sowing_0", "sowing_1", "stubbles_0"], ["brache"], 0.7, 0, 0, 0.3, (0.7, 1.7), 120),
    (["stubbles_0", "stubbles_1"], ["stubble"], 0.9, 0.75, 0, 0.6, (0.85, 1.15), 90),
    (["cabbagehead_0", "cabbagehead_1"], ["cabbage"], 1.5, 0.85, 0, 0.62, (0.8, 1.3), 170),
    (["lavender_0", "lavender_1"], ["lavender"], 0.8, 1.7, 0, 0.7, (0.95, 1.35), 260),
    (["sheaf_0", "sheaf_1"], ["stubble"], 0.012, 9, 0, 5, (0.9, 1.15), 0),
]


def places(R, w):
    a = np.radians(w)
    k = 1 + 0.055 * np.sin(2 * a + 0.6) + 0.03 * np.sin(3 * a + 2.1)
    x, y = np.cos(a), np.sin(a)
    r = R * k + 5.5 * noised(x * 2.3 + R / 90, y * 2.3 - R / 70, 11)
    return MIDDLE + np.stack([r * x, r * y], 1)


def fields(rng):
    way = np.concatenate([np.array(p)[:, 0] + 1j * np.array(p)[:, 1] for a, p in streets if a == "street"])
    every = []
    for a, b in RINGS:
        w = rng.uniform(0, 5)
        while w < 360:
            for _ in range(rng.integers(4, 10)):
                wide = np.degrees(rng.uniform(11, 30) / ((a + b) / 2))
                field = (a + rng.uniform(0, 5), b - rng.uniform(0, 12), w, w + wide)
                w += wide + np.degrees(1.6 / a)
                r, q = np.meshgrid(np.linspace(*field[:2], 5), np.linspace(*field[2:], 4))
                probe = places(r.ravel(), q.ravel())
                fern = np.abs(way[None] - (probe[:, 0] + 1j * probe[:, 1])[:, None]).min()
                if w < 358 and fern > 9 and min(abs(dist(p)) for p in probe) > 62:
                    often = np.array([k[2] for k in SORTS.values()], float)
                    every.append((*field, str(rng.choice(list(SORTS), p=often / often.sum()))))
            w += np.degrees(rng.uniform(4, 16) / a)
    return every


def mesh(field, rng):
    a, b, v, w, art = field
    _, high, _, bed, deep, lays = SORTS[art]
    n = max(int((b - a) / MESH), 2)
    wide = np.radians(w - v) * (a + b) / 2
    beds = max(round(wide / rng.uniform(*bed)), 1)
    m = beds * 4
    s, t = np.meshgrid(np.linspace(0, 1, n + 1), np.linspace(0, 1, m + 1), indexing="ij")
    xz = places((a + (b - a) * s).ravel(), (v + (w - v) * t).ravel())
    s, t = s.ravel(), t.ravel()
    x, z = xz.T
    sway = 0.16 * noised(x / 17, z / 17, 21) * np.minimum(np.minimum(t, 1 - t) * beds, 1)
    furrow = (0.5 + 0.5 * np.cos((t * beds + sway) * 2 * np.pi)) ** 1.6
    finish = np.clip(np.minimum(s, 1 - s) * (b - a) / 5, 0, 1)
    furrow *= finish * np.clip(0.8 + 0.5 * noised(x / 9, z / 9, 22), 0.2, 1.2)
    across = (t * beds + sway) / beds * wide
    long = s * (b - a) + 2.4 * noised(x / 19, z / 19, 25)
    uv = np.stack([across, long], 1) * rng.choice([-1, 1]) + rng.uniform(0, 50, 2)
    outside = (s == 0) | (s == 1) | (t == 0) | (t == 1)
    xz += rng.normal(0, 0.2, xz.shape) * outside[:, None]
    growth = 1 + 0.2 * fbm(x / 28, z / 28, 3, 23) + 0.05 * rng.uniform(-1, 1, len(xz))
    pose = np.clip((fbm(x / 13, z / 13, 3, 24) - 0.42) * 6, 0, 1) * lays
    y = height(xz[:, 0], xz[:, 1]) + high * growth * (1 - pose) - deep * furrow
    pos = np.stack([xz[:, 0], y, xz[:, 1]], 1)
    grid = pos.reshape(n + 1, m + 1, 3)
    nrm = np.cross(np.gradient(grid, axis=0), np.gradient(grid, axis=1)).reshape(-1, 3)
    nrm *= np.where(nrm[:, 1:2] < 0, -1, 1)
    nrm /= np.linalg.norm(nrm, axis=1, keepdims=True).clip(1e-9)
    i = np.arange((n + 1) * (m + 1)).reshape(n + 1, m + 1)
    p, q, r, u = i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]
    tri = np.stack([p, u, r, p, r, q], -1).reshape(-1, 3)
    f = np.cross(pos[tri[0, 1]] - pos[tri[0, 0]], pos[tri[0, 2]] - pos[tri[0, 0]])
    if f[1] < 0:
        tri = tri[:, ::-1]
    rand = np.concatenate([i[0, :], i[1:, -1], i[-1, -2::-1], i[-2::-1, 0]])
    middle = pos.mean(0)
    off = pos[rand] - middle
    off[:, 1] = 0
    off /= np.linalg.norm(off, axis=1, keepdims=True)
    bottom = pos[rand] - [0, high + 0.3, 0] + off * (0.25 + high * 0.5)
    k, o = len(rand), len(pos)
    j = np.arange(k - 1)
    side = [np.stack([o + j, o + j + 1, o + k + j + 1], 1), np.stack([o + j, o + k + j + 1, o + k + j], 1)]
    side = np.concatenate(side)
    everything = np.concatenate([pos, pos[rand], bottom])
    f = np.cross(everything[side[0, 1]] - everything[side[0, 0]], everything[side[0, 2]] - everything[side[0, 0]])
    if f @ off[0] < 0:
        side = side[:, ::-1]
    c = np.zeros((len(everything), 4))
    c[:, 0], c[:, 2] = 1.0, rng.random()
    c[:o, 0] = 1 - 0.45 * np.minimum(furrow, 1)
    c[:o, 3] = np.clip(0.55 * furrow + 2.2 * (0.86 - growth), 0, 0.9)
    c[o + k :, 0] = 0.6
    slanted = off + [0, 0.8, 0]
    slanted /= np.linalg.norm(slanted, axis=1, keepdims=True)
    inside = np.array([0.5 * wide, 0.5 * (b - a)])
    way = np.stack([t[rand] * wide, s[rand] * (b - a)], 1) - inside
    way *= np.sign(uv[m, 0] - uv[0, 0]) / np.linalg.norm(way, axis=1, keepdims=True)
    uv = np.concatenate([uv, uv[rand], uv[rand] + way * np.linalg.norm(bottom - pos[rand], axis=1, keepdims=True)])
    return everything, np.concatenate([nrm, slanted, slanted]), np.concatenate([tri, side]), c, uv


def numbers(p):
    return "[" + ", ".join(f"[{x:.1f}, {z:.1f}]" for x, z in p) + "]"


def stand(every):
    z = []
    for i, (models, sorts, dense, row, rand, spacing, big, fern) in enumerate(PLANTS):
        outlines, crowd = [], 0
        for a, b, v, w, art in every:
            if art in sorts:
                outlines.append(places(np.array([a, b, b, a]), np.array([v, v, w, w])))
                wide = np.radians(w - v) * (a + b) / 2
                crowd += dense * (2 * (b - a + wide) if rand else (b - a) * wide)
        if not outlines:
            continue
        z += ["[[scatter]]", "models = [" + ", ".join(f'"{P}{m}"' for m in models) + "]"]
        z += [f"count = {crowd:.0f}", f"seed = {40 + i}", f"scale = [{big[0]}, {big[1]}]", f"spacing = {spacing}"]
        z += [f"row = {row}"] * (row > 0) + [f"margin = {rand}"] * (rand > 0) + [f"far = {fern}"] * (fern > 0)
        z += ["wind = true", "align = 0.2"] + ["rt = false"] * (fern > 0)
        z += ["areas = [", *(f"    {numbers(u)}," for u in outlines), "]"]
    return z


def main():
    rng = np.random.default_rng(12)
    plan()
    every = fields(rng)
    parts = []
    for name in dict.fromkeys(k[0] for k in SORTS.values()):
        l = [mesh(f, rng) for f in every if SORTS[f[4]][0] == name]
        if not l:
            continue
        o = np.cumsum([0] + [len(x[0]) for x in l[:-1]])
        parts.append(
            Part(
                P + name,
                np.concatenate([x[0] for x in l]),
                np.concatenate([x[1] for x in l]),
                np.concatenate([x[2] + a for x, a in zip(l, o)]),
                uv=np.concatenate([x[4] for x in l]),
                col=np.concatenate([x[3] for x in l]),
            )
        )
    write(os.path.join(TARGET, "models", P + "fields.skraw"), parts)
    free = []
    for a, b, v, w, _ in every:
        r = np.radians(w - v) * (a + b) / 4 + 1.5
        for q in np.arange(a + r * 0.5, b, r * 1.1):
            p = places(np.array([q]), np.array([(v + w) / 2]))[0]
            free.append(f"[{p[0]:.0f}, {p[1]:.0f}, {r:.0f}]")
    lines = [
        "# Fields around the town and the trees between them. Written by art/lab/simulation/fields.py",
        "[[entity]]",
        'name = "fields"',
        f'model = "{P}fields"',
        "rt = false",
        "[[scatter]]",
        f'models = ["{P}linden_0", "{P}linden_1", "{P}shrub", "{P}fruit_0", "{P}shrub"]',
        "count = 2400",
        "seed = 4",
        "center = [0, -20]",
        "radius = [425, 830]",
        "spacing = 5",
        "clump = 0.5",
        "height = [1.6, 60]",
        "wind = true",
        "avoid = [",
        *("    " + ", ".join(free[i : i + 6]) + "," for i in range(0, len(free), 6)),
        "]",
        *stand(every),
    ]
    new(os.path.join(TARGET, "scenes", "simulation", "fields.toml"), lines)
    print(len(every), "fields,", sum(len(t.tris) if hasattr(t, "tris") else 0 for t in parts), "triangles")


if __name__ == "__main__":
    main()
