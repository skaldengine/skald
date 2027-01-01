import math
import pathlib
import struct
import subprocess
import sys
import tempfile
import wave

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[3]
SIZE = (256, 144)
FINE = 4
RATE = 15
SECONDS = 4
HZ = 48000
NOTES = [(0.0, 196.0), (0.5, 246.94), (1.0, 293.66), (1.5, 392.0), (2.0, 493.88), (2.5, 587.33), (3.0, 783.99)]


def mixed(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def hill(t, base, height, shift, wide):
    points = []
    for x in range(0, SIZE[0] + 1, 4):
        points.append((x, base - height * (0.6 + 0.4 * math.sin((x + shift + t * 6) / wide))))
    return [(x * FINE, y * FINE) for x, y in [*points, (SIZE[0], SIZE[1]), (0, SIZE[1])]]


def picture(n):
    t = n / (RATE * SECONDS - 1)
    image = Image.new("RGB", (SIZE[0] * FINE, SIZE[1] * FINE), mixed((24, 28, 66), (240, 168, 110), t))
    draw = ImageDraw.Draw(image)
    x, y, r = SIZE[0] * 0.5, 130 - 82 * t, 17
    for k, colour in ((1.5, mixed((70, 50, 90), (250, 196, 130), t)), (1.0, (255, 232, 170))):
        draw.ellipse([(x - r * k) * FINE, (y - r * k) * FINE, (x + r * k) * FINE, (y + r * k) * FINE], fill=colour)
    draw.polygon(hill(t, 124, 26, 0, 31), fill=mixed((26, 24, 58), (150, 92, 96), t))
    draw.polygon(hill(-t, 140, 22, 70, 23), fill=mixed((12, 12, 34), (74, 48, 72), t))
    done = round(SIZE[0] * FINE * (n + 1) / (RATE * SECONDS))
    draw.rectangle([0, (SIZE[1] - 3) * FINE, done, SIZE[1] * FINE], fill=(255, 255, 255))
    return image.resize(SIZE, Image.LANCZOS)


def sound(path):
    out = []
    for i in range(HZ * SECONDS):
        t = i / HZ
        tones = (
            math.exp(-3 * (t - at)) * min((t - at) * 200, 1) * math.sin(math.tau * hz * (t - at))
            for at, hz in NOTES
            if t > at
        )
        out.append(round(7000 * sum(tones) * min((SECONDS - t) * 8, 1)))
    with wave.open(str(path), "wb") as w:
        w.setparams((1, 2, HZ, 0, "NONE", ""))
        w.writeframes(struct.pack(f"<{len(out)}h", *out))


def main():
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        for n in range(RATE * SECONDS):
            picture(n).save(folder / f"{n:03}.png")
        sound(folder / "sound.wav")
        line = ["ffmpeg", "-v", "error", "-y", "-framerate", str(RATE), "-i", folder / "%03d.png"]
        line += ["-i", folder / "sound.wav", "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p"]
        line += ["-colorspace", "bt709", "-color_range", "tv", "-c:v", "libx264", "-crf", "4", "-c:a", "flac"]
        subprocess.check_call([*line, folder / "sunrise.mkv"])
        made = ["--game", ROOT / "tests/lab", "video", folder / "sunrise.mkv", "--quality", "6", "--replace"]
        subprocess.check_call([sys.argv[1], *made])


main()
