"""Bilder vergrößert nebeneinander ansehen: python preview.py aus.png eins.png zwei.png"""

import sys

from PIL import Image

out, *files = sys.argv[1:]
ims = [Image.open(f).convert("RGBA") for f in files]
k = max(1, min(8, 1500 // max(sum(i.width for i in ims), 1)))
ims = [i.resize((i.width * k, i.height * k), Image.NEAREST) for i in ims]
back = Image.new("RGBA", (sum(i.width + 8 for i in ims), max(i.height for i in ims)), (70, 78, 100, 255))
x = 0
for i in ims:
    back.alpha_composite(i, (x, 0))
    x += i.width + 8
back.save(out)
