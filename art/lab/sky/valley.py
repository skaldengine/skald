import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))

import meshes


def show():
    import numpy as np
    from form import ROOT, mountains
    from PIL import Image

    h = mountains()
    gx, gz = np.gradient(h, 8.0)
    l = np.clip((-gx * 0.6 + gz * 0.4 + 0.7) / np.sqrt(gx**2 + gz**2 + 1), 0, 1)
    Image.fromarray((l * 200 + h.clip(0, 1500) / 1500 * 55).T.astype(np.uint8)).save(ROOT + "/cache/sky_chart.png")
    print("max", h.max(), "middle", h[760:776, 760:776].mean())


if __name__ == "__main__":
    for n in sys.argv[1:] or ["heights", "valley", "mountains"]:
        (show if n == "show" else getattr(meshes, n))()
