import os
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, distance_transform_edt

N, WIDE, LONG = 2048, 6.5, 12.0
TARGET = os.path.join(os.path.dirname(__file__), "../../../tests/lab/textures")
w = np.random.default_rng(41)
PX = N / WIDE, N / LONG


def noises(meter, octaves=1, sowing=0):
    r, out, stark = np.random.default_rng(sowing), np.zeros((N, N)), 1.0
    for k in range(octaves):
        m = meter / 2**k
        a = gaussian_filter(r.standard_normal((N, N)), (m * PX[1] / 3, m * PX[0] / 3), mode=("wrap", "nearest"))
        out += a / (a.std() + 1e-9) * stark
        stark *= 0.5
    return out / out.std() / 2.2


def soft(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


v, u = np.mgrid[0:N, 0:N] / N
x = (u - 0.5) * WIDE
y = v * LONG
rand = WIDE / 2 - np.abs(x)

grain = gaussian_filter(w.standard_normal((N, N)), (0.8, 1.3), mode="wrap")
grain /= grain.std()
coarse = gaussian_filter(w.standard_normal((N, N)), (1.3, 2.4), mode="wrap")
coarse /= coarse.std()
height = 0.0016 * np.tanh(grain) + 0.0022 * np.tanh(coarse)

trail = sum(np.exp(-(((x - m) / 0.34) ** 2)) for m in (-2.35, -0.85, 0.85, 2.35))
trail *= 0.75 + 0.25 * noises(3, 2, 5)
height = height * (1 - 0.55 * np.clip(trail, 0, 1)) - 0.012 * trail

flick = np.zeros((N, N))
for mx, my, bx, by in ((-1.5, 9.0, 0.35, 0.55),):
    dx, dy = np.abs(x - mx) - bx, np.abs((y - my + LONG / 2) % LONG - LONG / 2) - by
    flick = np.maximum(flick, 1 - soft(-0.02, 0.02, np.maximum(dx, dy) + 0.03 * noises(0.3, 2, 9)))
seam = np.exp(-(((flick - 0.5) / 0.3) ** 2))
height += 0.006 * flick - 0.006 * seam


def cracks(meter, width, sowing):
    r = noises(meter, 4, sowing)
    g = np.hypot(np.gradient(r, axis=1) * PX[0], np.gradient(r, axis=0) * PX[1]) + 1e-6
    return 1 - soft(width * 0.4, width, np.abs(r) / g)


wo = soft(-0.3, 0.6, noises(2.2, 2, 13))
long = np.maximum(cracks(1.9, 0.014, 21), cracks(3.4, 0.018, 24)) * wo
mesh = cracks(0.42, 0.008, 22) * soft(0.9, 0.25, rand) * soft(-0.4, 0.5, noises(1.5, 2, 23))
crack = np.maximum(long, mesh)
height -= 0.014 * crack

edge = rand + 0.16 * noises(0.8, 4, 31) + 0.05 * noises(0.12, 2, 32)
coating = soft(0.05, 0.16, edge)
stone = gaussian_filter(w.standard_normal((N, N)), (2.0, 3.6), mode="wrap")
stone = np.tanh(stone / stone.std())
height = height * coating + (1 - coating) * (0.010 * stone - 0.045 - 0.02 * soft(0.2, -0.4, edge))
sand = np.clip(soft(0.75, 0.1, rand) * (0.6 + 0.6 * noises(0.7, 3, 41)), 0, 1) * coating

grey = 0.074 + 0.016 * noises(2.5, 3, 51) + 0.030 * np.tanh(grain) * (grain > 0.7) - 0.012 * (coarse < -0.8)
grey = grey * (1 - 0.22 * np.clip(trail, 0, 1)) * (1 - 0.18 * flick) * (1 - 0.6 * crack) * (1 - 0.5 * seam)
base = grey[..., None] * np.array([1.03, 1.0, 0.95])
gravel = (0.17 + 0.07 * stone + 0.03 * noises(0.6, 3, 52))[..., None] * np.array([1.08, 1.0, 0.84])
moss = np.array([0.055, 0.075, 0.022]) * (1 + 0.4 * noises(0.05, 2, 53))[..., None]
green = (soft(0.1, 0.7, noises(0.9, 3, 54)) * soft(0.5, 0.05, edge))[..., None]
gravel = gravel * (1 - green) + moss * green
base = base * (1 - 0.7 * sand[..., None]) + 0.7 * sand[..., None] * gravel * 0.8
base = base * coating[..., None] + gravel * (1 - coating[..., None])

down = soft(-0.75, 0.55, noises(0.16, 3, 61) + 0.5 * noises(1.3, 2, 62) + 0.6 * np.tanh(coarse) * 0.5)
stroke = (np.abs(x) < 0.06) & (y % 6.0 > 1.5) & (y % 6.0 < 4.5)
side = np.abs(np.abs(x) - (WIDE / 2 - 0.42)) < 0.055
colour = (
    gaussian_filter((stroke | side).astype(float), (0.7, 1.2), mode="wrap") * down * coating * (1 - crack) * (1 - flick)
)
base = base * (1 - colour[..., None]) + colour[..., None] * np.array([0.52, 0.51, 0.46])
height += 0.0015 * colour

rough = 0.86 - 0.16 * np.clip(trail, 0, 1) - 0.10 * flick - 0.12 * colour + 0.04 * noises(0.7, 2, 71)
rough = rough * coating + 0.95 * (1 - coating)
far = gaussian_filter(height, (4, 8), mode="wrap")
ao = np.clip(1 - np.clip(far - height, 0, 1) * 70, 0.25, 1)

nx = -np.gradient(height, axis=1) * PX[0]
ny = -(np.roll(height, -1, 0) - np.roll(height, 1, 0)) / 2 * PX[1]
n = np.stack([nx, ny, np.ones_like(nx)], -1)
n /= np.linalg.norm(n, axis=-1, keepdims=True)


def srgb(a):
    a = np.clip(a, 0, 1)
    return np.where(a < 0.0031308, a * 12.92, 1.055 * a ** (1 / 2.4) - 0.055)


def emit(name, a):
    f = os.path.join(TARGET, f"terrain_road_{name}.png")
    Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)).save(f + ".new", "PNG")
    os.replace(f + ".new", f)


os.makedirs(TARGET, exist_ok=True)
emit("base", srgb(base))
emit("norm", n * 0.5 + 0.5)
emit("orm", np.stack([ao, rough, np.zeros_like(ao)], -1))
lo, hi = np.percentile(height, (0.5, 99.5))
emit("height", (height - lo) / (hi - lo))
print("height from", round(lo * 1000), "to", round(hi * 1000), "mm")
