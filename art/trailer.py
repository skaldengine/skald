"""Trailer aus dem Flug von Weltenflug: Musik und Geräusche rechnen, Bilder überblenden, Schrift setzen.
    python art/trailer.py ton            Tonspur -> cache/trailer/ton.wav
    python art/trailer.py bild           alles zusammen -> cache/trailer/trailer.mp4
Vorher die Bilder rendern, siehe BILDER unten (skald film)."""

import os, sys, subprocess
import numpy as np
import klang as K
from klang import (
    n,
    t,
    add,
    pan,
    strings,
    horn,
    choir,
    pluck,
    drum,
    hall,
    MIDI,
    noise,
    bp,
    lp,
    hp,
    env,
    curve,
    level,
    thump,
    crunch,
    SR,
)
from scipy.io import wavfile
from scipy.signal import resample_poly

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
T = os.path.join(ROOT, "cache", "trailer")
os.makedirs(T, exist_ok=True)
LEN = 104.0  # Länge des ganzen Films
# Aufteilung: Kontrollansichten wischen über dasselbe Bild, das der Flug an dieser Stelle zeigt
WISCH = [(27.0, "cluster"), (29.6, "normalen"), (32.2, "licht"), (34.8, None)]
BILDER = """
skald --game weltenflug film --from 0 --to 101 --size 2560x1440 --scale 0.75 --passes 3 --out cache/trailer/flug.mp4
skald --game weltenflug film --from 27 --to 30.4 --size 2560x1440 --debug 7 --passes 2 --out cache/trailer/cluster.mp4
skald --game weltenflug film --from 29 --to 33 --size 2560x1440 --debug 2 --passes 2 --out cache/trailer/normalen.mp4
skald --game weltenflug film --from 32 --to 35.6 --size 2560x1440 --debug 4 --passes 3 --out cache/trailer/licht.mp4
"""


# ------------------------------------------------------------------ Ton
def musik():
    """d-Moll, 72 Schläge: Bordun und Leier im Tal, Streicher im Dorf, Hörner am Tor, Trommeln und Chor an der Burg"""
    b = 60 / 72
    bar = 4 * b
    y = np.zeros((n(LEN + 6), 2))
    dr = np.zeros_like(y)
    ch = {
        "Dm": (38, 45, 50, 53, 57),
        "Bb": (34, 41, 50, 53, 58),
        "F": (41, 48, 53, 57, 60),
        "C": (36, 43, 52, 55, 60),
        "Gm": (31, 43, 50, 55, 58),
        "A": (33, 45, 52, 57, 61),
        "D": (38, 45, 50, 54, 57),
    }
    folge = "Dm Dm Bb Bb F C Dm Dm | Dm Bb F C Dm Bb Gm A | Dm Dm Bb C Dm Bb Gm A | Dm Bb F C Dm Gm A D".replace(
        "|", ""
    ).split()
    kraft = np.interp(
        np.arange(32),
        (0, 4, 7, 8, 15, 16, 20, 22, 23, 28, 29, 31),
        (0.35, 0.5, 0.7, 0.5, 0.75, 0.55, 0.5, 0.8, 1.0, 1.0, 0.7, 0.35),
    )
    for i, c in enumerate(folge):
        a, C, k = i * bar, ch[c], kraft[i]
        if a > LEN - 4:
            break
        for j, m in enumerate(C[:3]):
            add(y, pan(strings(MIDI(m), bar + 0.9, 0.9, 1.4, 0.45 + 0.5 * k), (0, -0.4, 0.4)[j]), a, 0.22 * k + 0.05)
        if k > 0.6:
            for j, m in enumerate(C[2:]):
                add(y, pan(strings(MIDI(m + 12), bar + 0.6, 0.7, 1.0, 0.5 * k), (-0.6, 0.1, 0.6)[j]), a, 0.09 * k)
        if i >= 12:
            for j, m in enumerate(C[2:]):
                add(
                    y,
                    pan(
                        choir(MIDI(m + (12 if k > 0.9 else 0)), bar + 1.1, 1.0, 0 if k > 0.9 else 1), (-0.6, 0, 0.6)[j]
                    ),
                    a,
                    0.14 * k,
                )
        # Leier: Achtel über den Akkord, im Finale nur noch Grundschlag
        if i < 16 or i >= 28:
            for q in range(8):
                if i < 2 and q % 2:
                    continue
                m = (C[2], C[4], C[3], C[4] + 12, C[2] + 12, C[4], C[3], C[4])[q]
                add(
                    y,
                    pan(pluck(MIDI(m), 2.0, 0.35), -0.35),
                    a + q * b / 2 + K.R.uniform(0, 0.014),
                    0.13 * K.R.uniform(0.7, 1.1),
                )
    lied = [
        (0, 62, 2),
        (2, 65, 1),
        (3, 67, 1),
        (4, 69, 3),
        (7, 67, 1),
        (8, 65, 2),
        (10, 60, 2),
        (12, 64, 4),
        (16, 62, 2),
        (18, 65, 1),
        (19, 69, 1),
        (20, 70, 3),
        (23, 69, 1),
        (24, 67, 2),
        (26, 65, 2),
        (28, 64, 2),
        (30, 61, 2),
    ]
    for q, m, d in lied:
        add(y, pan(pluck(MIDI(m), 3.0, 0.6), 0.2), 4 * bar + q * b, 0.36) if q < 16 else None
        add(y, pan(pluck(MIDI(m), 3.0, 0.6), 0.2), 8 * bar + q * b, 0.38)
        add(y, pan(horn(MIDI(m - 12), d * b + 0.7, 0.3), -0.2), 8 * bar + q * b, 0.13)
    for q, m, d in lied:
        for o, g in ((-12, 0.40), (0, 0.20)):
            add(
                y,
                pan(horn(MIDI(m + o), d * b + 0.6, 0.12), (0.15, -0.15)[o == 0]),
                22 * bar + q * b * 0.75 if False else 22.5 * bar + q * b * 0.72,
                g,
            )
    # Trommeln: einzelne Schläge am Tor und im Tempel, ab dem Drachen an der Burg treibend
    tief = [drum(2.6, 41, 0.55, 0.4) for _ in range(3)]
    mitte = [drum(0.8, 78, 0.15, 0.6) for _ in range(4)]
    for i in range(6, 30):
        a, k = i * bar, kraft[i]
        if i in (6, 7) or 14 <= i < 22:
            for q in (0,) if i < 18 else (0, 2.5):
                add(dr, pan(tief[i % 3], 0), a + q * b, 0.55 * k + 0.15)
        if 22 <= i < 29:
            for q in (0, 1.5, 2, 3.5):
                add(dr, pan(tief[int(q * 2) % 3], 0), a + q * b, 1.0 if q == 0 else 0.7)
            for q in (0.5, 1, 1.25, 2.5, 3, 3.25, 3.75):
                add(dr, pan(mitte[int(q * 4) % 4], (-0.5, 0.5)[int(q * 4) % 2]), a + q * b, 0.5 * K.R.uniform(0.7, 1))
        if i == 21:
            for q in range(12):
                add(dr, pan(mitte[q % 4], -0.6 + q * 0.1), a + (1 + q * 0.25) * b, 0.12 + 0.05 * q)
    add(dr, pan(drum(4.0, 36, 0.9, 0.5), 0), 29 * bar, 1.3)
    m = hall(y, 4.4, 0.36, 5200) * 0.9
    d = hall(dr, 2.8, 0.22, 4200)
    m, d = m[: n(LEN + 4)], d[: n(LEN + 4)]
    # Langsamer Pegelausgleich: Die Leier im Tal soll nicht zehnmal leiser sein als das Finale
    from scipy.ndimage import uniform_filter1d

    r = np.sqrt(uniform_filter1d((m**2).mean(1), n(3.5), mode="nearest"))
    m = m * ((r + r.max() * 0.03) ** -0.52)[:, None]
    m = m - 0.45 * lp(m, 120)
    d = hp(d, 32)
    return m / np.percentile(np.abs(m), 99.95) * 0.60 + d / np.abs(d).max() * 0.85


def laden(name, tempo=1.0):
    sr, x = wavfile.read(os.path.join(ROOT, "cache", "art", "sounds", name + ".wav"))
    x = x.astype(float) / 32768
    x = np.stack([x, x], 1) if x.ndim == 1 else x[:, :2]
    p = int(round(1000 / tempo))
    return resample_poly(x, p * SR // 100, 1000 * sr // 100, axis=0) if (tempo != 1 or sr != SR) else x


def ton():
    m = musik()
    y = m[: n(102)] * 0.8
    y[-n(2) :] *= np.linspace(1, 0, n(2))[:, None]
    wavfile.write(
        os.path.join(ROOT, "cache", "art", "sounds", "musik_flug.wav"), SR, (np.tanh(y) * 32767).astype(np.int16)
    )
    fx = np.zeros((n(LEN + 4), 2))
    w = laden("wind")
    w = np.tile(w, (int(np.ceil(len(fx) / len(w))), 1))[: len(fx)]
    x = np.arange(len(fx)) / SR
    fx += (
        w
        * np.interp(
            x, (0, 2, 8, 24, 30, 48, 62, 72, 84, 98, 104), (0, 0.5, 0.38, 0.22, 0.12, 0.22, 0.25, 0.55, 0.5, 0.4, 0)
        )[:, None]
    )

    def an(name, wo, laut, p=0.0, tempo=1.0):
        q = laden(name, tempo)
        add(fx, q * np.array([1 - max(p, 0), 1 + min(p, 0)]), wo, laut)

    # Drache: Rauschen des Leibes beim Vorbeiflug, Ruf aus der Ferne und einmal nah
    for a, s, l, p in ((1.2, 6.0, 0.20, -0.4), (28.6, 4.5, 0.22, 0.2), (75.6, 5.0, 0.45, 0.4)):
        u = np.arange(n(s)) / n(s)
        z = lp(noise(s), 520) * np.sin(np.pi * u) ** 2 * 4 + bp(noise(s), 300, 1700) * np.sin(np.pi * u) ** 4 * 0.5
        add(fx, pan(z, p), a, l * 0.35)
    an("bruellen", 2.1, 0.30, -0.4, 0.62)
    an("bruellen", 77.2, 0.75, 0.2, 0.66)
    an("bruellen", 57.0, 0.10, -0.3, 0.6)
    for a, i in ((12.4, 1), (15.0, 2), (18.6, 3), (21.0, 1)):
        an("eis_knirscht_%d" % i, a, 0.22, (-0.4, 0.5)[i % 2], 0.8)
    f = laden("feuer")
    f = np.tile(f, (3, 1))[: n(12)]
    u = np.arange(len(f)) / len(f)
    add(fx, f * (np.sin(np.pi * u) ** 2)[:, None], 32, 0.5)
    for k in range(9):
        an("schritt_%d" % (k % 6 + 1), 48.0 + k * 0.56, 0.10 + 0.05 * np.sin(k), 0.2)
    for k, a in enumerate((60.6, 61.6, 62.6, 63.6, 64.5)):
        an("boss_schritt_%d" % (k % 4 + 1), a, 0.28 + 0.06 * k if k < 4 else 0.3, 0.3)
    y = m + fx * 0.75
    y = y[: n(LEN)]
    y *= np.interp(np.arange(len(y)) / SR, (0, 0.6, LEN - 3.5, LEN - 0.05), (0, 1, 1, 0))[:, None]
    y = np.tanh(y / np.percentile(np.abs(y), 99.9) * 0.95) * 0.86
    wavfile.write(os.path.join(T, "ton.wav"), SR, (y * 32767).astype(np.int16))
    print("Ton fertig", len(y) / SR)


# ------------------------------------------------------------------ Schrift
W, H = 2560, 1440


def schrift(name, zeilen, x, y, mitte=False, dunkel=False):
    """zeilen: (Text, Größe, Schrift, Sperrung, Farbe, Abstand)"""
    from PIL import Image, ImageDraw, ImageFont, ImageFilter

    S = {"titel": "grenze.woff2", "text": "source-sans-3.woff2"}
    o = Image.new("RGBA", (W, H))
    sch = Image.new("L", (W, H))
    d, ds = ImageDraw.Draw(o), ImageDraw.Draw(sch)
    for text, g, s, sp, farbe, ab in zeilen:
        f = ImageFont.truetype(os.path.join(ROOT, "site", "fonts", S[s]), g)
        try:
            f.set_variation_by_axes([600 if s == "titel" else 560])
        except Exception:
            pass
        b = sum(f.getlength(c) + sp for c in text) - sp
        q = x - b / 2 if mitte else x
        y += ab
        for c in text:
            d.text((q, y), c, font=f, fill=farbe, anchor="ls")
            ds.text((q, y), c, font=f, fill=255, anchor="ls")
            q += f.getlength(c) + sp
    # Zwei Schatten: einer eng um die Buchstaben, einer weit für ruhigen Grund
    eng, weit = (np.asarray(sch.filter(ImageFilter.GaussianBlur(r)), np.float32) / 255 for r in (7, 70))
    s = 1 - (1 - np.clip(eng * 1.5, 0, 1) * 0.62) * (1 - np.clip(weit * 3.2, 0, 1) * 0.58)
    u = Image.new("RGBA", (W, H), (4, 7, 12, 0))
    u.putalpha(Image.fromarray((s * 255).astype(np.uint8)))
    u.alpha_composite(o)
    u.save(os.path.join(T, name + ".png"))


HELL, GRAU = (244, 246, 250, 255), (222, 228, 237, 255)
TEXTE = [  # Name, Beginn, Ende, Zeilen, x, y, mittig
    (
        "t_titel",
        3.0,
        7.6,
        [("SKALD", 250, "titel", 46, HELL, 0), ("A game engine for story games", 62, "text", 3, GRAU, 112)],
        W // 2,
        700,
        True,
    ),
    (
        "t_text",
        11.6,
        16.2,
        [
            ("Rust, Vulkan, Luau.", 60, "text", 1, HELL, 0),
            ("No editor. Everything is a text file.", 60, "text", 1, GRAU, 78),
        ],
        150,
        1220,
        False,
    ),
    (
        "t_cluster",
        27.7,
        29.6,
        [("Clusters", 76, "titel", 2, HELL, 0), ("The GPU picks the detail of each one.", 50, "text", 1, GRAU, 66)],
        150,
        1250,
        False,
    ),
    (
        "t_norm",
        30.3,
        32.2,
        [
            ("Surfaces", 76, "titel", 2, HELL, 0),
            ("Snow, moss and wear are computed, not painted.", 50, "text", 1, GRAU, 66),
        ],
        150,
        1250,
        False,
    ),
    (
        "t_licht",
        32.9,
        34.8,
        [("Light", 76, "titel", 2, HELL, 0), ("Ray traced. Nothing is baked.", 50, "text", 1, GRAU, 66)],
        150,
        1250,
        False,
    ),
    (
        "t_code",
        53.4,
        57.6,
        [
            ("Every model, texture and sound", 60, "text", 1, HELL, 0),
            ("was made with scripts.", 60, "text", 1, GRAU, 78),
        ],
        150,
        1220,
        False,
    ),
    (
        "t_ende",
        96.4,
        104.0,
        [
            ("SKALD", 210, "titel", 40, HELL, 0),
            ("0.0.1  ·  github.com/vibec-studios/skald", 58, "text", 2, HELL, 118),
            ("Rendered in engine, frame by frame, above real-time settings.", 38, "text", 1, GRAU, 86),
        ],
        W // 2,
        520,
        True,
    ),
]


def bild():
    for n_, a, e, z, x, y, m in TEXTE:
        schrift(n_, z, x, y, m)
    # Wischer: Alle Quellen zeigen denselben Augenblick, deshalb steht das Bild still, während die Ansicht wechselt
    D = 0.7
    ein = ["-i", T + "/flug.mp4"] + sum((["-i", f"{T}/{n}.mp4"] for _, n in WISCH[:-1]), [])
    von = {"cluster": 27.0, "normalen": 29.0, "licht": 32.0}
    norm = "setpts=PTS-STARTPTS,fps=60,settb=1/60,format=yuv444p"
    f = [
        f"[0:v]split[h0][h1]",
        f"[h0]trim=0:{WISCH[0][0] + D},{norm}[v0]",
        f"[h1]tpad=stop_mode=clone:stop_duration=4,trim=start={WISCH[-1][0]},{norm}[ve]",
    ]
    last = "v0"
    k = 1
    for i, (a, name) in enumerate(WISCH):
        if name:
            e = WISCH[i + 1][0] + D
            f.append(f"[{k}:v]trim={a - von[name]}:{e - von[name]},{norm}[k{k}]")
            neu = f"k{k}"
            k += 1
        else:
            neu = "ve"
        f.append(f"[{last}][{neu}]xfade=transition=wiperight:duration={D}:offset={a}[x{i}]")
        last = f"x{i}"
    for n_, a, e, *_ in TEXTE:
        ein += ["-loop", "1", "-r", "60", "-t", f"{e - a}", "-i", f"{T}/{n_}.png"]
        aus = f",fade=t=out:st={e - a - 0.6}:d=0.6:alpha=1" if e < LEN else ""
        f.append(f"[{k}:v]format=yuva444p,fade=t=in:st=0:d=0.7:alpha=1{aus},setpts=PTS+{a}/TB[k{k}]")
        f.append(f"[{last}][k{k}]overlay=eof_action=pass:format=yuv444[o{k}]")
        last = f"o{k}"
        k += 1
    f.append(f"[{last}]fade=t=out:st={LEN - 1.6}:d=1.5,scale=1920:1080:flags=lanczos,format=yuv420p[v]")
    c = [
        "ffmpeg",
        "-v",
        "error",
        "-stats",
        "-y",
        *ein,
        "-i",
        T + "/ton.wav",
        "-filter_complex",
        ";".join(f),
        "-map",
        "[v]",
        "-map",
        f"{k}:a",
        "-t",
        str(LEN),
        "-r",
        "60",
        "-c:v",
        "libx264",
        "-preset",
        "slow",
        "-crf",
        "17",
        "-c:a",
        "aac",
        "-b:a",
        "256k",
        "-movflags",
        "+faststart",
        T + "/trailer.mp4",
    ]
    subprocess.run(c, check=True)


if __name__ == "__main__":
    for a in sys.argv[1:] or ["ton", "bild"]:
        {"ton": ton, "bild": bild}[a]()
