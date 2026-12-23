"""Holt die Schrift der Anzeigen, Barlow Condensed (SIL Open Font License 1.1).  python art/labor/pvp/schrift.py"""

import os
import urllib.request
from pathlib import Path

BASIS = "https://raw.githubusercontent.com/google/fonts/main/ofl/barlowcondensed/BarlowCondensed-%s.ttf"
ZIEL = Path(__file__).resolve().parents[3] / "games/labor/fonts"

if __name__ == "__main__":
    for art in ("Medium", "SemiBold", "Bold"):
        p = ZIEL / f"pvp_barlow_{art.lower()}.ttf"
        if p.exists():
            continue
        r = urllib.request.Request(BASIS % art, headers={"User-Agent": "asset-fetch/1.0"})
        d = urllib.request.urlopen(r, timeout=120).read()
        if d[:4] != b"\0\1\0\0":
            raise SystemExit(f"{p.name}: not a font")
        p.with_suffix(".neu").write_bytes(d)
        os.replace(p.with_suffix(".neu"), p)
