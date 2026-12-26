import os
import urllib.request
from pathlib import Path

BASIS = "https://raw.githubusercontent.com/google/fonts/main/ofl/barlowcondensed/BarlowCondensed-%s.ttf"
TARGET = Path(__file__).resolve().parents[3] / "tests/lab/fonts"

if __name__ == "__main__":
    for art in ("Medium", "SemiBold", "Bold"):
        p = TARGET / f"pvp_barlow_{art.lower()}.ttf"
        if p.exists():
            continue
        r = urllib.request.Request(BASIS % art, headers={"User-Agent": "asset-fetch/1.0"})
        d = urllib.request.urlopen(r, timeout=120).read()
        if d[:4] != b"\0\1\0\0":
            raise SystemExit(f"{p.name}: not a font")
        p.with_suffix(".new").write_bytes(d)
        os.replace(p.with_suffix(".new"), p)
