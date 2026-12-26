import os, sys
import numpy as np
from PIL import Image
from scipy import ndimage as nd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import folds as fa
from gaze import normals
from chart import Chart, noise, cells
from head import Front, soft

ZW, TARGET = "cache/faces/", "tests/lab/textures/faces_"
shut_srgb = lambda a: np.where(a <= 0.0031308, a * 12.92, 1.055 * np.maximum(a, 1e-6) ** (1 / 2.4) - 0.055)


def png(name, a):
    a = (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    if a.ndim == 3 and a.shape[2] == 2:
        a = np.dstack([a, np.full(a.shape[:2], 255, np.uint8)])
    Image.fromarray(a).save(TARGET + name + ".png", compress_level=3)


def patch(m, x, y, z, r, both=True):
    d = ((np.abs(m.x) if both else m.x) - x) ** 2 + (m.y - y) ** 2 + (m.z - z) ** 2
    return np.exp(-0.5 * d / r**2)


def zones(m):
    o = {}
    o["ear"] = (
        soft((np.abs(m.x) - 7.75) / 0.6)
        * soft((4.0 - np.abs(m.y + 0.2)) / 0.9)
        * soft((2.9 - np.abs(m.z - 0.4)) / 0.8)
    )
    o["nose"] = np.maximum(patch(m, 0, 0.2, 13.2, 1.1), patch(m, 1.1, -0.6, 11.5, 0.7))
    o["cheek"] = patch(m, 4.3, 0.6, 8.6, 1.5)
    o["lip"] = soft((1 - np.hypot(m.x / 2.55, (m.y + 3.75 + 0.05 * m.x**2 * 0.6) / 0.72)) / 0.18) * (m.z > 8.2)
    o["eye"] = soft((1.55 - np.sqrt((np.abs(m.x) - 3.1) ** 2 + ((m.y - 3.3) * 1.25) ** 2)) / 0.6) * (m.z > 6.5)
    o["beard"] = soft((-1.2 - m.y + 0.10 * (np.abs(m.x) - 2)) / 1.4) * soft((m.y + 9.5) / 2) * (m.z > 1)
    o["forehead"] = soft((m.y - 5.6) / 1.2) * soft((m.z - 3) / 3)
    o["inside"] = (
        (np.abs(m.x) < 2.3) & (m.y < -3) & (m.y > -4.6) & (m.z < 9.1) & (m.z > 5) & (m.nr[..., 2] < 0.2)
    ).astype(float)
    return {k: np.asarray(v, np.float32) for k, v in o.items()}


def fine(m, z):
    p = m.p
    warp = np.stack([noise(p, 2.1, 2, 60 + k) for k in range(3)], 2) * 0.10
    q = p + warp
    a = cells(q, 15.0, (1.0, 1.5, 1.0), 5)
    b = cells(q, 31.0, (1.35, 1.0, 1.0), 9)
    lines = lambda c, w: -np.exp(-(((c[..., 1] - c[..., 0]) / w) ** 2))
    h = 0.0042 * lines(a, 0.20) + 0.0022 * lines(b, 0.22)
    r = noise(p * [0.9, 5.5, 1.5], 1.6, 3, 21)
    h += 0.006 * (np.abs(r) - 0.3) * (0.5 + z["eye"])
    c = cells(q, 8.5, (1, 1, 1), 33)
    wo = (
        np.clip(z["nose"] * 1.3 + z["cheek"] * 0.8 + 0.25 + 0.3 * z["forehead"], 0, 1.2)
        * (1 - z["lip"])
        * (1 - z["eye"])
    )
    pore = np.exp(-((c[..., 0] / (0.12 + 0.13 * c[..., 2])) ** 2)) * (c[..., 2] > 0.25)
    h -= 0.012 * pore * wo
    r = noise(p * [0.5, 6.0, 0.8], 0.9, 4, 23)
    h -= 0.010 * np.exp(-((r / 0.07) ** 2)) * np.clip(z["forehead"] + 0.5 * z["eye"], 0, 1)
    l = noise(p * [7.0, 1.1, 2.0], 1.4, 3, 40)
    h = h * (1 - 0.6 * z["lip"]) - 0.020 * z["lip"] * np.exp(-((l / 0.16) ** 2))
    return h.astype(np.float32), pore * wo


def colour(m, z, h, pore):
    p, n = m.p, lambda f, o, s: noise(p, f, o, s)
    mel = 0.16 + 0.10 * n(0.35, 3, 1) + 0.09 * n(2.6, 4, 2) + 0.05 * n(9, 3, 3)
    blood = 0.30 + 0.16 * n(0.5, 3, 4) + 0.20 * n(3.4, 4, 5) + 0.10 * n(14, 2, 6)
    blood += 0.55 * z["nose"] + 0.42 * z["cheek"] + 0.45 * z["ear"] + 0.20 * z["eye"] - 0.12 * z["forehead"]
    for f, s, r, k in ((0.55, 71, 0.30, 0.26), (1.3, 72, 0.30, 0.24), (3.6, 73, 0.24, 0.16)):
        c = cells(p + 0.24 / f**0.5 * np.stack([n(2.4, 4, s + a) for a in range(3)], 2), f, (1, 1, 1), s)
        da = soft((r * (0.4 + c[..., 2]) - c[..., 0]) / 0.16) * (c[..., 2] > 0.70)
        mel += k * da * (0.35 + 0.65 * soft((m.y - 1.5) / 3)) * (1 - z["eye"]) * (0.8 + 0.4 * n(6, 2, s + 9))
    v = np.abs(noise(p + 0.25 * np.stack([n(1.6, 2, 80 + a) for a in range(3)], 2), 2.2, 2, 84))
    w = np.abs(noise(p + 0.12 * np.stack([n(3, 2, 87 + a) for a in range(3)], 2), 4.6, 2, 90))
    vein = np.exp(-((v / 0.012) ** 2)) + 0.7 * np.exp(-((w / 0.016) ** 2))
    blood += 0.75 * vein * np.clip(z["nose"] * 1.2 + z["cheek"] - 0.25, 0, 1) * soft((n(0.9, 2, 95) + 0.25) / 0.5)
    deep = np.clip(-(h - m.soft(h, 0.10)) / 0.02, 0, 1.5)
    blood += 0.08 * deep
    mel += 0.09 * deep + 0.12 * pore
    c = np.float32([0.76, 0.55, 0.45]) * np.exp(
        -mel[..., None] * [0.55, 1.05, 1.60] - blood[..., None] * [0.12, 0.64, 0.54]
    )
    c *= 1 - z["eye"][..., None] * [0.16, 0.24, 0.14]
    c = c * (1 - 0.55 * z["lip"][..., None]) + 0.55 * z["lip"][..., None] * np.float32([0.42, 0.185, 0.16]) * (
        1 + 0.25 * n(5, 3, 97)[..., None]
    )
    c *= 1 - z["beard"][..., None] * [0.10, 0.06, 0.03]
    return c * (1 - z["inside"][..., None]) + z["inside"][..., None] * np.float32([0.34, 0.075, 0.065])


def batch(name, m, z, h, base, orm, mask):
    png(name + "_base", shut_srgb(m.rand(base)))
    png(name + "_norm", m.normal(h))
    png(name + "_orm", m.rand(orm))
    png(name + "_mask", m.rand(mask))
    png(name + "_height", np.full(h.shape, 0.5))


def skin(name, tile, gr, k, f):
    m = Chart(k, tile, gr)
    z = zones(m)
    h, pore = fine(m, z)
    if tile == 0:
        rng, rel = np.random.default_rng(3), fa.Relief(m, f)
        alt = fa.forehead(rng, 0.055) + fa.crows(rng, 0.040) + fa.lowerlid(rng, 0.030) + fa.cheek(rng, 0.030)
        alt += fa.anger(rng, 0.045) + fa.nose(rng, 0.018) + fa.mouth(rng, 0.030) + fa.neck(rng, 0.055)
        w = rel(alt, 1)
        h += w * (0.8 + 0.5 * noise(m.p, 1.7, 2, 50))
    else:
        w = np.zeros_like(h)
        h *= 0.6
    h += 0.030 * noise(m.p, 1.3, 3, 55) * (1 - z["lip"])
    coarse = m.soft(h, 0.13)
    base = colour(m, z, h, pore)
    hollow = np.clip(1 + (h - m.soft(h, 0.06)) / 0.030, 0.35, 1) * np.clip(1 + (h - m.soft(h, 0.30)) / 0.12, 0.45, 1)
    r = (
        0.50
        + 0.05 * noise(m.p, 5, 3, 57)
        - 0.10 * z["nose"]
        - 0.06 * z["forehead"]
        - 0.13 * z["lip"]
        - 0.05 * z["eye"]
    )
    r += 0.10 * (1 - hollow) - 0.25 * z["inside"]
    orm = np.stack([hollow, r, np.zeros_like(r)], 2)
    thin = np.clip(z["ear"] + 0.45 * patch(m, 1.55, -0.7, 11.0, 0.45) + 0.2 * z["eye"], 0, 1)
    batch(name, m, z, h - coarse, base, orm, thin)
    j = max(1, gr // 1024)
    np.savez_compressed(ZW + name + "_coarse.npz", h=coarse[::j, ::j].astype(np.float32))
    return m, base


def foldmaps(gr, k, f):
    m = Chart(k, 0, gr)
    z, rng, rel = zones(m), np.random.default_rng(8), fa.Relief(m, f)
    G = soft
    ax = np.abs(m.x)
    wo = dict(
        forehead=G((m.y - 6.1) / 0.6) * G((11.5 - m.y) / 1.5) * G((m.z - 4) / 2),
        crows=np.clip(patch(m, 5.4, 3.2, 7.4, 1.25) * 1.6 + patch(m, 3.3, 2.2, 9, 0.9), 0, 1),
        cheek=np.clip(patch(m, 3.6, -1.6, 9, 1.8) * 1.5, 0, 1),
        chin=np.clip(np.exp(-0.5 * ((ax / 1.9) ** 2 + ((m.y + 5.8) / 1.0) ** 2)) * 1.5 * (m.z > 6), 0, 1),
        anger=np.exp(-0.5 * ((ax / 1.15) ** 2 + ((m.y - 5.6) / 1.1) ** 2)) * (m.z > 7),
        nose=np.clip(np.exp(-0.5 * (((ax - 0.9) / 0.8) ** 2 + ((m.y - 2.4) / 1.2) ** 2)) * 1.4 * (m.z > 8), 0, 1),
        mouth=np.clip(np.exp(-0.5 * ((m.x / 2.2) ** 2 + ((m.y + 3.6) / 1.0) ** 2)) * 1.6 * (m.z > 6), 0, 1),
        neck=G((-8.2 - m.y) / 1.2) * (m.z > 0),
    )
    h = {
        n: rel(getattr(fa, n)(rng, t), 5)
        for n, t in dict(
            forehead=0.105, crows=0.075, cheek=0.10, chin=0.09, anger=0.12, nose=0.07, mouth=0.06, neck=0.10
        ).items()
    }
    h["crows"] += rel(fa.lowerlid(rng, 0.06), 6)
    tear = tears(m, f)
    rot = np.clip(z["cheek"] * 1.1 + z["nose"] * 1.1 + z["ear"] + z["eye"] * 0.7 + 0.35 * z["forehead"] + 0.12, 0, 1)
    for name, four, mask in (
        ("folds_a", ("forehead", "crows", "cheek", "chin"), tear),
        ("folds_b", ("anger", "nose", "mouth", "neck"), rot),
    ):
        s = sum(h[n] * wo[n] for n in four)
        w = [np.asarray(wo[n], np.float32) for n in four]
        png(name + "_base", shut_srgb(m.rand(np.stack(w[:3], 2))))
        png(name + "_height", m.rand(w[3]))
        png(name + "_norm", m.normal(s))
        hollow = np.clip(1 + (s - m.soft(s, 0.12)) / 0.07, 0.4, 1)
        png(name + "_orm", m.rand(np.stack([hollow, np.full_like(hollow, 0.5), 0 * hollow], 2)))
        png(name + "_mask", m.rand(mask))


def tears(m, f):
    from scipy.spatial import cKDTree
    from head import arc

    o = np.zeros(m.p.shape[:2], np.float32)
    lanes = [
        ([(2.5, 3.05), (2.3, 2.3), (2.15, 1.2), (2.5, 0.0), (3.0, -1.5), (3.2, -3)], 0.13),
        ([(3.7, 2.95), (3.9, 2.0), (4.1, 0.8), (4.0, -0.6), (4.3, -2.2)], 0.09),
    ]
    for pts, b in lanes:
        for s in (1, -1):
            c = f(arc(np.array(pts) * [s, 1.0] + [0.08 * s, 0], 0.02))
            d, i = cKDTree(c).query(m.p.reshape(-1, 3), distance_upper_bound=b * 2, workers=8)
            t = np.where(np.isfinite(d), 1 - i / len(c), 0).reshape(o.shape)
            d = d.reshape(o.shape) / b
            o = np.maximum(o, np.where(d < 1.0 + 0.25 * noise(m.p, 4, 2, 12), 0.04 + 0.96 * t, 0))
    return o


if __name__ == "__main__":
    gr = int(sys.argv[1]) if len(sys.argv) > 1 else 4096
    k = np.load(ZW + "head.npz")
    q = k["quads"]
    t = np.concatenate([q[:, [0, 1, 2], 0], q[:, [0, 2, 3], 0]])
    f = Front(k["p"], normals(k["p"], t))
    os.makedirs("tests/lab/textures", exist_ok=True)
    skin("face", 0, gr, k, f)
    skin("head", 1, gr // 2, k, f)
    foldmaps(gr // 2, k, f)
