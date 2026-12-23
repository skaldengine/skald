"""assets/icon.svg als icon.ico in allen Größen, die Windows zeigt. Aufruf im Projektordner: python art/logo/ico.py"""

import io
import re
import struct
from PIL import Image, ImageChops, ImageDraw

SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)
FINE = 8


def loops(d):
    """Der Pfad besteht nur aus M, L und Z"""
    for part in d.split("Z"):
        n = [float(x) for x in re.findall(r"-?\d+\.?\d*", part)]
        if n:
            yield list(zip(n[::2], n[1::2]))


def raven(d, size, share):
    """Weiß auf Schwarz, gerade und ungerade: Ein Ring im Ring ist ein Loch"""
    big = size * FINE
    out = Image.new("1", (big, big))
    k = big / 256 * share
    m = big / 2 - 128 * k
    for p in loops(d):
        one = Image.new("1", (big, big))
        ImageDraw.Draw(one).polygon([(x * k + m, y * k + m) for x, y in p], fill=1)
        out = ImageChops.logical_xor(out, one)
    return out.convert("L").resize((size, size), Image.BOX)


def picture(d, size):
    big = size * FINE
    plate = Image.new("L", (big, big))
    ImageDraw.Draw(plate).rounded_rectangle((0, 0, big - 1, big - 1), big * 58 // 256, fill=255)
    plate = plate.resize((size, size), Image.BOX)
    img = Image.new("RGBA", (size, size), (0x0F, 0x12, 0x17, 0))
    img.putalpha(plate)
    # Klein füllt der Rabe mehr von der Fläche, sonst bleibt von ihm nichts übrig
    share = 0.98 if size < 32 else 0.92 if size < 64 else 0.86
    gold = Image.new("RGBA", (size, size), (0xF2, 0xA5, 0x41, 255))
    return Image.composite(gold, img, raven(d, size, share))


def main():
    d = re.search(r' d="([^"]*)"', open("assets/icon.svg", encoding="utf-8").read()).group(1)
    all_ = []
    for s in SIZES:
        b = io.BytesIO()
        picture(d, s).save(b, "PNG", optimize=True)
        all_.append((s, b.getvalue()))
    head = struct.pack("<HHH", 0, 1, len(all_))
    at = len(head) + 16 * len(all_)
    for s, b in all_:
        head += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(b), at)
        at += len(b)
    open("assets/icon.ico", "wb").write(head + b"".join(b for _, b in all_))
    print("assets/icon.ico", at, "Bytes")


main()
