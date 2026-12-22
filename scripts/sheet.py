"""Bilder nebeneinander legen: python scripts/sheet.py aus.png Spalten Breite bild1 bild2 …"""

import sys
from PIL import Image

o, n, w = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
L = [Image.open(p).convert("RGB") for p in sys.argv[4:]]
h = max(int(i.height * w / i.width) for i in L)
c = Image.new("RGB", (n * w, -(-len(L) // n) * h))
for k, i in enumerate(L):
    c.paste(i.resize((w, int(i.height * w / i.width)), Image.LANCZOS), (k % n * w, k // n * h))
c.save(o)
