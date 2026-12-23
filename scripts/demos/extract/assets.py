"""The large files of this game: models, textures, sounds. They are too large for Git and travel as archives.

python art/assets.py pack [OUT]         pack them into parts below 2 GB, by default into dist/assets/
python art/assets.py unpack [FOLDER]    check the archives in FOLDER and unpack them into this one"""

import hashlib
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "GAME-assets"
KINDS = ["models", "textures", "sounds", "skies", "motions"]
LIMIT = 1_800_000_000


def digest(p):
    h = hashlib.sha256()
    with open(p, "rb") as s:
        while b := s.read(1 << 22):
            h.update(b)
    return h.hexdigest()


def pack(out):
    out.mkdir(parents=True, exist_ok=True)
    files = [p for d in KINDS for p in sorted((ROOT / d).rglob("*")) if p.is_file()]
    files += sorted([*ROOT.glob("*.hgt"), *ROOT.glob("*.vol")])
    parts, size = [[]], 0
    for f in files:
        size += f.stat().st_size
        if size > LIMIT and parts[-1]:
            parts.append([])
            size = f.stat().st_size
        parts[-1].append(f)
    sums = []
    for n, part in enumerate(parts, 1):
        p = out / f"{NAME}-{n}of{len(parts)}.zip"
        with zipfile.ZipFile(p, "w") as z:
            for f in part:
                # Festes Datum: dieselben Dateien ergeben dasselbe Archiv
                i = zipfile.ZipInfo(f.relative_to(ROOT).as_posix(), (2026, 1, 1, 0, 0, 0))
                i.compress_type = zipfile.ZIP_STORED if f.suffix in (".png", ".ogg") else zipfile.ZIP_DEFLATED
                with z.open(i, "w", force_zip64=True) as o, open(f, "rb") as s:
                    while b := s.read(1 << 22):
                        o.write(b)
        sums.append(f"{digest(p)}  {p.name}")
        print(p.name, len(part), "files", p.stat().st_size // 1_000_000, "MB", flush=True)
    (out / "SHA256SUMS").write_text("\n".join(sums) + "\n", "utf8", newline="\n")


def unpack(folder):
    sums = dict(reversed(z.split()) for z in (folder / "SHA256SUMS").read_text("utf8").splitlines())
    mine = {n: s for n, s in sums.items() if re.fullmatch(re.escape(NAME) + r"-\d+of\d+\.zip", n)}
    if not mine:
        sys.exit(f"{folder} has no archives of this game.")
    for n, s in mine.items():
        if not (folder / n).is_file() or digest(folder / n) != s:
            sys.exit(f"{n} is missing or damaged. Download it again.")
    for n in mine:
        with zipfile.ZipFile(folder / n) as z:
            z.extractall(ROOT)
        print("unpacked", n)


if __name__ == "__main__":
    what, *rest = sys.argv[1:] or [""]
    if what == "pack":
        pack(Path(rest[0]) if rest else ROOT / "dist/assets")
    elif what == "unpack":
        unpack(Path(rest[0]) if rest else ROOT / "dist/assets")
    else:
        sys.exit(__doc__)
