"""Bereitet das Spiel `klamm` vor: Scans aus cache/scans werden Modelle, Texturen und Himmel in games/klamm.
Aufruf: python scripts/demos/fetch_scans.py && python scripts/demos/klamm.py [modelle|texturen|himmel] [Name ...]"""

import sys
from pathlib import Path
import numpy as np

WURZEL = Path(__file__).resolve().parents[2]
SPIEL = WURZEL / "games" / "klamm"
sys.path.insert(0, str(WURZEL / "art"))
from scans import SCANS, modell, textur  # noqa: E402


def modelle(nur):
    for o in sorted((SCANS / "modelle").iterdir()):
        if not nur or o.name in nur:
            modell(o.name, SPIEL)


def texturen(nur):
    for o in sorted((SCANS / "texturen").iterdir()):
        if not nur or o.name in nur:
            textur(o.name, SPIEL / "textures")


def hdr(p):
    """Liest Radiance .hdr (RGBE, zeilenweise gepackt)"""
    d = p.read_bytes()
    k = d.index(b"\n\n") + 2
    e = d.index(b"\n", k)
    _, h, _, w = d[k:e].split()
    h, w, k = int(h), int(w), e + 1
    z = np.zeros((h, 4, w), np.uint8)
    for y in range(h):
        k += 4
        for c in range(4):
            x = 0
            while x < w:
                n = d[k]
                if n > 128:
                    z[y, c, x : x + n - 128] = d[k + 1]
                    x += n - 128
                    k += 2
                else:
                    z[y, c, x : x + n] = np.frombuffer(d, np.uint8, n, k + 1)
                    x += n
                    k += n + 1
    return (z[:, :3] * np.ldexp(1.0, z[:, 3:].astype(int) - 136)).transpose(0, 2, 1).astype(np.float32)


def himmel(nur):
    import shutil
    from scipy.ndimage import gaussian_filter

    (SPIEL / "skies").mkdir(parents=True, exist_ok=True)
    for p in sorted((SCANS / "himmel").glob("*.hdr")):
        shutil.copy2(p, SPIEL / "skies" / p.name.replace("_puresky", ""))
        b = hdr(p)
        l = b.max(-1)
        y, x = np.unravel_index(gaussian_filter(l, 3).argmax(), l.shape)
        r = max(1, int(l.shape[1] * 0.004))
        f = b[max(y - r, 0) : y + r, max(x - r, 0) : x + r].reshape(-1, 3).max(0)
        print(
            p.stem,
            "u %.4f" % ((x + 0.5) / l.shape[1]),
            "Höhe %.1f" % (90 - (y + 0.5) / l.shape[0] * 180),
            "Farbe",
            (f / f.max()).round(2),
            "max",
            l.max(),
            flush=True,
        )


if __name__ == "__main__":
    was = sys.argv[1] if len(sys.argv) > 1 else "alles"
    nur = set(sys.argv[2:])
    for k, f in (("texturen", texturen), ("himmel", himmel), ("modelle", modelle)):
        if was in (k, "alles"):
            f(nur)
