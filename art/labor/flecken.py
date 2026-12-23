"""Grasbüschel und Kräuter aus dem Lager zu Flecken von gut einem Meter zusammengefasst: dichter Bewuchs mit wenigen
Dingen in der Szene. python art/labor/flecken.py      vorher: python art/labor/lager.py --scans
-> cache/lager/models/{wiese0,wiese1,wiese2,hoch0,hoch1,kraut0,kraut1}.skraw"""

import sys
from pathlib import Path

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parents[1])]
import numpy as np  # noqa: E402
from lager import LAGER, kopf  # noqa: E402
from skraw import Part, write  # noqa: E402

KURZ = [f"grass_medium_01_{a}" for a in ("mid_a", "mid_b", "mid_c", "small_a", "small_b", "tall_a", "tall_b")]
KURZ += [f"grass_medium_01_{a}" for a in ("tall_c", "large_a", "tiny_a")]
HOCH = [f"grass_medium_02_{a}" for a in "abcde"]
KRAUT = ["weed_plant_02_a", "weed_plant_02_b", "weed_plant_02_c", "celandine_01_a", "celandine_01_b", "celandine_01_e"]
KRAUT += ["dandelion_01_d", "shrub_sorrel_01_a", "shrub_sorrel_01_d", "shrub_sorrel_01_e"]
TEILE = {}


def lade(name):
    """Ort, Normale, uv, Farbe, Dreiecke, Material je Dreieck, Namen der Materialien"""
    p = LAGER / "models" / f"{name}.skraw"
    if not p.exists():
        sys.exit(f"{p} fehlt. Zuerst: python art/labor/lager.py --scans")
    h, b = kopf(p), p.read_bytes()
    v, t, k = h["verts"], h["tris"], 8 + int.from_bytes(b[4:8], "little")
    raus, form = [], [("<f4", v, 3), ("<f4", v, 3), ("<f4", v, 2), ("u1", v, 4), ("<u4", t, 3), ("<u4", t, 1)]
    for art, zeilen, spalten in form:
        raus.append(np.frombuffer(b, art, zeilen * spalten, k).reshape(zeilen, spalten))
        k += raus[-1].nbytes
    pos, nrm, uv, col, tris, mat = raus
    return pos, nrm, uv, col / 255.0, tris, mat[:, 0], h["materials"]


def fleck(r, name, n, wahl, radius, groesse):
    je = {}
    for _ in range(n):
        m = wahl[r.integers(len(wahl))]
        if m not in TEILE:
            TEILE[m] = lade(m)
        pos, nrm, uv, col, tris, mat, namen = TEILE[m]
        a = r.uniform(0, 2 * np.pi)
        q = radius * np.sqrt(r.random())
        w = r.uniform(0, 2 * np.pi)
        s = r.uniform(*groesse) * (1.12 - 0.35 * q / radius)
        c, d = np.cos(a), np.sin(a)
        dreh = np.array([[c, 0, d], [0, 1, 0], [-d, 0, c]])
        ort = pos @ dreh.T * s + [q * np.cos(w), -0.012, q * np.sin(w)]
        farbe = col.copy()
        farbe[:, 2] = r.random()
        farbe[:, 0] *= 0.55 + 0.45 * np.clip(ort[:, 1] / 0.12, 0, 1)
        for j, stoff in enumerate(namen):
            je.setdefault(stoff, []).append((ort, nrm @ dreh.T, tris[mat == j], uv, farbe))
    teile = []
    for stoff, stuecke in je.items():
        ab = np.cumsum([0] + [len(s[0]) for s in stuecke])
        ort, nrm, _, uv, farbe = (np.vstack([s[i] for s in stuecke]) for i in range(5))
        teile.append(Part(stoff, ort, nrm, np.vstack([s[2] + o for s, o in zip(stuecke, ab)]), uv, farbe))
    write(str(LAGER / "models" / f"{name}.skraw"), teile)


if __name__ == "__main__":
    r = np.random.default_rng(3)
    for i in range(3):
        fleck(r, f"wiese{i}", 34, KURZ + KURZ + HOCH + KRAUT[:3], 0.62, (1.1, 1.9))
    for i in range(2):
        fleck(r, f"hoch{i}", 30, HOCH + KURZ[5:8] + KURZ[:1], 0.55, (1.6, 2.7))
    for i in range(2):
        klein = KURZ[3:5] + ["grass_medium_01_tiny_a", "grass_medium_01_tiny_b"]
        fleck(r, f"kraut{i}", 30, KRAUT + klein, 0.55, (1.1, 2.0))
