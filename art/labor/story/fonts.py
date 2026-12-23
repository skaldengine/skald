"""Schriften für das Labor holen (alle SIL Open Font License 1.1, siehe LICENCES.md).
python art/labor/story/fonts.py: lädt nach games/labor/fonts, was dort noch fehlt."""
import sys
import urllib.request
from pathlib import Path

BASE = "https://raw.githubusercontent.com/google/fonts/main/ofl/"
FONTS = {
    "story_garamond.ttf": "ebgaramond/EBGaramond%5Bwght%5D.ttf",
    "story_garamond_italic.ttf": "ebgaramond/EBGaramond-Italic%5Bwght%5D.ttf",
    "story_amiri.ttf": "amiri/Amiri-Regular.ttf",
    "story_serif_sc.ttf": "notoserifsc/NotoSerifSC%5Bwght%5D.ttf",
    "story_serif_jp.ttf": "notoserifjp/NotoSerifJP%5Bwght%5D.ttf",
}
SIGNS = (b"\0\1\0\0", b"OTTO", b"true")


def main():
    out = Path(__file__).resolve().parents[3] / "games/labor/fonts"
    out.mkdir(parents=True, exist_ok=True)
    for name, path in FONTS.items():
        to = out / name
        if to.exists():
            continue
        ask = urllib.request.Request(BASE + path, headers={"User-Agent": "asset-fetch/1.0"})
        with urllib.request.urlopen(ask, timeout=120) as r:
            data = r.read()
        if not data.startswith(SIGNS):
            sys.exit(f"{name}: das ist keine Schriftdatei")
        to.with_suffix(".tmp").write_bytes(data)
        to.with_suffix(".tmp").replace(to)
        print(f"{name}: {len(data) / 1e6:.1f} MB")


main()
