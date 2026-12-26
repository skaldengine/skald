import numpy as np

from chart import noise
from head import BALL, MIDDLE, soft

LIMBUS, CORNEA, PUPILLE, WIDE = 5.9, 9.5, 1.9, 36.0


def mesh(side, rings=44, n=72):
    R = BALL * 10
    r = np.r_[
        np.linspace(0, LIMBUS + 0.6, 22),
        np.sin(np.linspace(np.arcsin((LIMBUS + 0.6) / R), np.radians(100), rings - 21))[1:] * R,
    ]
    th = np.r_[np.arcsin(r[:22] / R), np.linspace(np.arcsin((LIMBUS + 0.6) / R), np.radians(100), rings - 21)[1:]]
    z = R * np.cos(th)
    cap = np.sqrt(R**2 - LIMBUS**2) + np.sqrt(np.maximum(CORNEA**2 - r**2, 0)) - np.sqrt(CORNEA**2 - LIMBUS**2)
    k = soft((LIMBUS + 0.5 - r) / 0.9) * (th < 1)
    z = z * (1 - k) + np.maximum(cap, z) * k
    a = np.linspace(0, 2 * np.pi, n + 1)
    p = np.stack([np.outer(r, np.cos(a)), np.outer(r, np.sin(a)), np.repeat(z[:, None], n + 1, 1)], -1)
    dr = np.gradient(p, axis=0)
    da = np.stack(
        [np.outer(np.ones_like(r), -np.sin(a)), np.outer(np.ones_like(r), np.cos(a)), np.zeros((len(r), n + 1))], -1
    )
    nr = np.cross(dr, da)
    nr[0] = [0, 0, 1]
    nr /= np.linalg.norm(nr, axis=2, keepdims=True).clip(1e-9)
    uv = np.stack([0.5 - p[..., 0] / WIDE, 0.5 - p[..., 1] / WIDE], -1)
    i = np.arange((len(r) - 1) * (n + 1)).reshape(len(r) - 1, n + 1)[:, :-1].ravel()
    t = np.concatenate([np.stack([i, i + n + 1, i + n + 2], 1), np.stack([i, i + n + 2, i + 1], 1)])
    ao = np.ones((len(r), n + 1))
    return p.reshape(-1, 3) / 10 + MIDDLE[side], nr.reshape(-1, 3), uv.reshape(-1, 2), t, ao.ravel()


def texture(n=2048):
    from skin import png, shut_srgb

    g = (np.arange(n) + 0.5) / n * WIDE - WIDE / 2
    X, Y = np.meshgrid(g, g)
    r, a = np.hypot(X, Y), np.arctan2(Y, X)
    P = np.stack([X, Y, 0 * X], 2).astype(np.float32)
    circle = lambda f, s, dr, octave=3: noise(
        np.stack([np.cos(a) * f, np.sin(a) * f, r * dr], 2).astype(np.float32), 1.0, octave, s
    )
    warp = circle(3, 1, 0.8) * 0.5
    fibre = 0.55 * np.abs(circle(26, 2, 0.55)) + 0.45 * np.abs(circle(55, 3, 0.8)) + 0.25 * warp
    fibre = np.clip(fibre * 2.3, 0, 1)
    ruff = 3.05 + 0.30 * circle(5, 4, 0.0)
    inside = soft((ruff - r) / 0.35)
    kry = soft((np.abs(circle(6, 5, 0.9)) - 0.32) / 0.2) * soft((r - 2.6) / 0.6) * soft((5.0 - r) / 0.8)
    c = np.float32([0.155, 0.215, 0.235]) * (0.45 + 0.95 * fibre[..., None])
    c = (
        c * (1 - inside[..., None])
        + np.float32([0.24, 0.175, 0.095]) * (0.4 + 0.9 * fibre[..., None]) * inside[..., None]
    )
    c *= 1 - 0.55 * kry[..., None]
    c *= (0.85 + 0.3 * noise(P, 0.45, 3, 6))[..., None]
    ring = np.exp(-(((r - 5.55) / 0.42) ** 2))
    c = c * (1 - 0.62 * ring[..., None])
    alt = np.exp(-(((r - 5.05 - 0.15 * circle(3, 7, 0)) / 0.26) ** 2)) * (0.65 + 0.35 * circle(2, 8, 0))
    c = c * (1 - 0.45 * alt[..., None]) + np.float32([0.42, 0.45, 0.43]) * 0.45 * alt[..., None]
    pup = soft((PUPILLE + 0.05 * circle(12, 9, 0) - r) / 0.10)
    c = c * (1 - pup[..., None]) + 0.004 * pup[..., None]
    w = np.float32([0.66, 0.60, 0.52]) * (1 + 0.06 * noise(P, 0.3, 3, 10)[..., None])
    outside = soft((r - 6.6) / 7)
    q = P + 0.9 * np.stack([noise(P, 0.45, 3, 11 + k) for k in range(3)], 2)
    ad = np.zeros_like(r)
    for f, d, s in ((0.33, 0.009, 14), (0.75, 0.014, 15), (1.6, 0.022, 16)):
        ad = np.maximum(ad, np.exp(-((noise(q * [0.55, 1.25, 1], f, 2, s) / d) ** 2)) * (1, 0.75, 0.5)[int(s - 14)])
    ad *= (
        outside
        * soft((np.abs(X) - np.abs(Y) * 0.6 - 2) / 6)
        * (0.45 + 0.55 * soft((noise(P, 0.25, 2, 17) + 0.4) / 0.6))
    )
    w = w * (1 - np.float32([0.04, 0.17, 0.19]) * outside[..., None]) * np.exp(-ad[..., None] * [0.25, 1.1, 1.05])
    rand = soft((r - LIMBUS + 0.35) / 0.75)[..., None]
    base = c * (1 - rand) + w * rand
    h = (
        0.05 * fibre * soft((LIMBUS - r) / 0.5) - 0.10 * kry - 0.06 * ad + 0.012 * noise(P, 1.3, 3, 18) * rand[..., 0]
    ).astype(np.float32)
    mm = WIDE / n
    gx, gy = np.gradient(h, axis=1) / mm, np.gradient(h, axis=0) / mm
    nr = np.stack([-gx, -gy, np.ones_like(h)], 2)
    nr /= np.linalg.norm(nr, axis=2, keepdims=True)
    png("eye_base", shut_srgb(base))
    png("eye_norm", nr[..., :2] * 0.5 + 0.5)
    png("eye_orm", np.stack([1 - 0.35 * kry, np.full_like(h, 0.10), 0 * h], 2))
    png("eye_height", np.full_like(h, 0.5))


if __name__ == "__main__":
    texture()
