"""Feuer-Simulation (OpenVDB) -> assets/fire.vol: nahtlose Schleife aus 48 Volumen, je 2 Byte (Flamme,
Rauch).  blender -b --python art/fire_export.py -- <Ordner mit .vdb>"""

import openvdb as vdb, numpy as np, os, sys, json, struct, zstandard
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
D = sys.argv[-1]
N, X, F0 = 48, 16, 110
lo = np.array([22, 20, 0])
n = np.array([56, 56, 112])


def load(i):
    g = {x: vdb.read(D + "/fluid_data_%04d.vdb" % i, x) for x in ("flame", "density")}
    o = []
    for k in ("flame", "density"):
        a = np.zeros(n, np.float32)
        g[k].copyToArray(a, ijk=tuple(int(v) for v in lo))
        o.append(a)
    return np.stack(o, -1)


with ThreadPoolExecutor(8) as p:
    A = np.stack(list(p.map(load, range(F0 - X, F0 + N))))
print("Flamme max", A[..., 0].max(), "Rauch p99.9", np.percentile(A[..., 1], 99.9))
L = A[X:].copy()
# letzte 16 Bilder in die Bilder vor dem Anfang überblenden, dadurch schließt die Schleife ohne Sprung
for k in range(X):
    t = (k + 1) / (X + 1)
    w = np.sqrt([1 - t, t])
    w /= w.sum()
    L[N - X + k] = L[N - X + k] * w[0] + A[k] * w[1]
L[..., 0] = np.clip(L[..., 0] / 1.0, 0, 1)
L[..., 1] = np.clip(L[..., 1] / max(np.percentile(A[..., 1], 99.9), 1e-3), 0, 1)
# engine (x, y oben, -y): Achsen (z, y, x) für Vulkan
V = (np.transpose(L, (0, 2, 3, 1, 4))[:, ::-1] * 255 + 0.5).astype(np.uint8)
vs = 0.009926470927894115
org = np.array([-0.475, -0.475, -0.015])
a = org + lo * vs
b = a + n * vs
h = json.dumps(
    dict(
        size=[int(n[0]), int(n[2]), int(n[1])],
        frames=N,
        min=[float(a[0]), float(a[2]), float(-b[1])],
        max=[float(b[0]), float(b[2]), float(-a[1])],
    )
).encode()
# Gepackt ist die Datei ein Viertel so groß. Blender bringt zstandard mit
daten = zstandard.ZstdCompressor(level=19, write_checksum=True).compress(V.tobytes())
open(ROOT + "/assets/fire.vol", "wb").write(b"SKVL" + struct.pack("<I", len(h)) + h + daten)
print(h, V.shape)
