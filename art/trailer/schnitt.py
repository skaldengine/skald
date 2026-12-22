"""Setzt Bilder, Schrift und Ton mit ffmpeg zusammen"""

import subprocess

from .ablauf import LEN, T, WISCH
from .titel import TEXTE, schrift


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
