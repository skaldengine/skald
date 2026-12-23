"""Packs everything a release needs: python scripts/demos/pack_assets.py [OUT]

The generated demo assets (cache/art) become skald-assets-models.zip and skald-assets-textures.zip.
assets.ps1 and assets.sh beside this file download and unpack them again.
Finished games in dist/ (skald build) become skald-<name>.zip. A release file may have 2 GB at most, so a
larger game is split into parts that all unpack into the same folder. SHA256SUMS lists everything."""

import hashlib, sys, zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ART, OUT = ROOT / "cache/art", Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "dist/release")
sys.path.insert(0, str(ROOT / "art"))
import leise  # noqa: F401  low priority

OUT.mkdir(parents=True, exist_ok=True)
LIMIT = 1_800_000_000
sums = []


def pack(name, files, base, into):
    p = OUT / f"skald-{name}.zip"
    with zipfile.ZipFile(p, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as z:
        for f in files:
            # Fixed date: the same files give the same archive
            i = zipfile.ZipInfo(into + f.relative_to(base).as_posix(), (2026, 1, 1, 0, 0, 0))
            i.compress_type = zipfile.ZIP_STORED if f.suffix in (".png", ".skm", ".skp") else zipfile.ZIP_DEFLATED
            with z.open(i, "w", force_zip64=True) as o, open(f, "rb") as s:
                while b := s.read(1 << 22):
                    o.write(b)
    h = hashlib.sha256()
    with open(p, "rb") as s:
        while b := s.read(1 << 22):
            h.update(b)
    sums.append(f"{h.hexdigest()}  {p.name}")
    print(p.name, len(files), "files", p.stat().st_size // 1_000_000, "MB", flush=True)


pack("assets-models", sorted((ART / "models").glob("*.skraw")), ART, "cache/art/")
pack(
    "assets-textures",
    sorted(f for d in ("textures", "sounds") for f in (ART / d).iterdir() if f.is_file())
    + [ART / n for n in ("blue.png", "fire.vol", "font.json", "font.png", "tal.hgt", "terrain.hgt")],
    ART,
    "cache/art/",
)
KLAMM = ROOT / "games/klamm"
if (KLAMM / "models").is_dir():
    # Too much for one release file: textures apart from the rest
    big = sorted((KLAMM / "textures").glob("*.png"))
    half = sum(f.stat().st_size for f in big) / 2
    size, first = 0, []
    while size < half:
        size += big[len(first)].stat().st_size
        first.append(big[len(first)])
    rest = [f for d in ("models", "sounds", "skies") for f in sorted((KLAMM / d).iterdir()) if f.is_file()] + sorted(
        KLAMM.glob("*.hgt")
    )
    for n, part in (("models", rest), ("textures-1", first), ("textures-2", big[len(first) :])):
        pack(f"assets-klamm-{n}", part, KLAMM, "games/klamm/")
for g in sorted((ROOT / "dist").glob("*/skald.pack")):
    g = g.parent
    # The program first, models last: whoever forgets a part gets a message naming the missing model
    files = sorted((f for f in g.rglob("*") if f.is_file()), key=lambda f: (f.suffix == ".skm", f.as_posix()))
    parts, size = [[]], 0
    for f in files:
        size += f.stat().st_size
        if size > LIMIT:
            parts.append([])
            size = f.stat().st_size
        parts[-1].append(f)
    for k, part in enumerate(parts):
        pack(g.name.lower() + (f"-{k + 1}of{len(parts)}" if len(parts) > 1 else ""), part, g, g.name + "/")
(OUT / "SHA256SUMS").write_text("\n".join(sums) + "\n", "utf8", newline="\n")
