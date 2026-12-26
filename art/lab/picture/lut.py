import os
import numpy as np

TARGET = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "tests", "lab", "luts")
N = 17


def st(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def moonfilm(c):
    l = c @ np.array([0.2126, 0.7152, 0.0722])
    grey = l[..., None]
    warm = np.clip(c[..., 0] - c[..., 2], -1, 1)
    rich = 0.80 + 0.34 * st(0.02, 0.35, warm)
    out = grey + (c - grey) * rich[..., None]
    shadow = (st(0.0, 0.10, l) * st(0.55, 0.12, l))[..., None]
    light = st(0.55, 1.0, l)[..., None]
    out = out + shadow * np.array([-0.020, 0.006, 0.022]) + light * np.array([0.018, 0.004, -0.026])
    return np.clip(out, 0, 1)


def emit(name, f):
    k = np.linspace(0, 1, N)
    b, g, r = np.meshgrid(k, k, k, indexing="ij")
    c = f(np.stack([r, g, b], -1)).reshape(-1, 3)
    with open(os.path.join(TARGET, name + ".cube"), "w", newline="\n") as d:
        d.write(f'TITLE "{name}"\nLUT_3D_SIZE {N}\n')
        d.writelines("%.5f %.5f %.5f\n" % tuple(z) for z in c)


os.makedirs(TARGET, exist_ok=True)
emit("moonfilm", moonfilm)
