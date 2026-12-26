import hashlib, re, shutil, sys, zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from licences import crates

ROOT = Path(__file__).resolve().parent.parent


def licences(to):
    to.mkdir(exist_ok=True)
    shutil.copy2(ROOT / "LICENSE", to / "skald.txt")
    for f in (ROOT / "docs/licences").iterdir():
        shutil.copy2(f, to / f.name)
    (to / "crates.txt").write_text(crates(ROOT), "utf8", newline="\n")


def personal(folder):
    home, user = str(Path.home()), Path.home().name
    ways = {str(ROOT), str(folder), home, f"Users\\{user}", f"home/{user}"}
    ways |= {w.replace("\\", "/") for w in ways} | {w.replace("\\", "\\\\") for w in ways}
    find = re.compile(b"|".join(re.escape(w.encode(c)) for w in ways for c in ("utf8", "utf-16-le")), re.I)
    return [f"{f.name}: {m[0]!r}" for f in folder.rglob("*") if f.is_file() for m in [find.search(f.read_bytes())] if m]


def main():
    if len(sys.argv) != 4:
        sys.exit("usage: python scripts/pack_game.py dist/TITLE FILE.zip FOLDER, which gets it unpacked")
    game, file, to = (Path(a).resolve() for a in sys.argv[1:])
    licences(game / "licences")
    if bad := personal(game):
        sys.exit("These files name folders of this computer:\n" + "\n".join(bad))
    with zipfile.ZipFile(file, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for f in sorted(f for f in game.rglob("*") if f.is_file()):
            i = zipfile.ZipInfo(f"{game.name}/{f.relative_to(game).as_posix()}", (2026, 1, 1, 0, 0, 0))
            i.compress_type, i.external_attr = zipfile.ZIP_DEFLATED, 0o644 << 16
            z.writestr(i, f.read_bytes())
    digest = hashlib.sha256(file.read_bytes()).hexdigest()
    file.with_name(file.name + ".sha256").write_text(f"{digest}  {file.name}\n", "utf8", newline="\n")
    shutil.rmtree(to, ignore_errors=True)
    with zipfile.ZipFile(file) as z:
        z.extractall(to)
        print("\n".join(f"{i.file_size:>12}  {i.filename}" for i in z.infolist()))
    print(f"{file.name}: {file.stat().st_size / 1e6:.1f} MB, sha256 {digest}")


main()
