"""Packs the generated demo assets (cache/art) for a release: python scripts/pack_assets.py [OUT]

Writes skald-assets-models.zip, skald-assets-textures.zip and SHA256SUMS. scripts/assets.ps1 and
scripts/assets.sh download and unpack them again."""
import hashlib, sys, zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ART, OUT = ROOT / "cache/art", Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "dist/release")
sys.path.insert(0, str(ROOT / "art"))
import leise  # noqa: F401  low priority

OUT.mkdir(parents=True, exist_ok=True)
SETS = {
    "models": sorted((ART / "models").glob("*.skraw")),
    "textures": sorted(f for d in ("textures", "sounds") for f in (ART / d).iterdir() if f.is_file())
    + [ART / n for n in ("blue.png", "fire.vol", "font.json", "font.png", "tal.hgt", "terrain.hgt")],
}
sums = []
for name, files in SETS.items():
    p = OUT / f"skald-assets-{name}.zip"
    with zipfile.ZipFile(p, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as z:
        for f in files:
            # Fixed date: the same assets give the same archive
            i = zipfile.ZipInfo("cache/art/" + f.relative_to(ART).as_posix(), (2026, 1, 1, 0, 0, 0))
            i.compress_type = zipfile.ZIP_STORED if f.suffix == ".png" else zipfile.ZIP_DEFLATED
            with z.open(i, "w", force_zip64=True) as o, open(f, "rb") as s:
                while b := s.read(1 << 22):
                    o.write(b)
    h = hashlib.sha256()
    with open(p, "rb") as s:
        while b := s.read(1 << 22):
            h.update(b)
    sums.append(f"{h.hexdigest()}  {p.name}")
    print(p.name, len(files), "files", p.stat().st_size // 1_000_000, "MB", flush=True)
(OUT / "SHA256SUMS").write_text("\n".join(sums) + "\n", "utf8", newline="\n")
