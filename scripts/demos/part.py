"""The day of the separation: takes the demo games out of this repository, after `scripts/demos/extract` has given each
of them one of its own. The very last step, because every branch that still works on them gets into conflict.

python scripts/demos/part.py                only look: what would go, what would stay, what is not ready
python scripts/demos/part.py --do           remove, exchange the texts of apart/list.toml, leave everything staged
  --out FOLDER    where the new repositories are, by default the folder demos beside this repository
  --at PREFIX     address before the name of a game, such as https://example.org/me/. Without it the texts name none
  --commit        commit the result

Nothing goes to the internet. Large files that Git does not know stay where they are, the end names them. This script
goes as well, with all of scripts/demos. `git reset --hard` brings everything back as long as nothing is committed."""

import argparse
import re
import subprocess
import sys
import tomllib
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE / "extract"))
from closure import closure, imports, modules, tracked  # noqa: E402

GAMES = list(tomllib.loads((HERE / "extract/plan.toml").read_text("utf8")))
LIST = "scripts/demos/apart/list.toml"
# Werkzeuge der Engine in art/, die niemand einbindet: Feuer, Tabellen, Hörkurven, Zeichen. Dazu die Gravur des
# Schwerts, von der das Labor nur die Bilder braucht
TOOLS = ["fire", "fire_common", "fire_export", "hrtf", "tables", "logo", "masse", "engraving"]
# Gehört zu einem Demo und liegt außerhalb seines Ordners
LOOSE = ["art/hoehle_stoffe.toml", "art/orun_material.toml", "art/labor/animation/riese.toml", "scripts/demos"]
COMMIT = """The demo games have repositories of their own

The engine keeps the laboratory, one small scene for every feature.

Co-Authored-By: Claude Code <noreply@anthropic.com>"""


def git(*a, at=ROOT, ok=(0,)):
    r = subprocess.run(["git", *a], cwd=at, capture_output=True, encoding="utf8")
    if r.returncode not in ok:
        sys.exit(f"git {' '.join(a)}: {r.stderr.strip()}")
    return r.stdout


def kept():
    """Generatoren, die bleiben: Werkzeuge, was Labor und scripts/ einbinden, und was das Lager des Labors füllt"""
    known, start = modules(tracked(ROOT, "art")), set(TOOLS)
    for f in tracked(ROOT, "art/labor", "scripts"):
        if f.endswith(".py") and not f.startswith("scripts/demos/"):
            beside = (ROOT / f).parent
            names = set(imports((ROOT / f).read_text("utf8"))) & known.keys()
            start |= {i for i in names if not (beside / f"{i}.py").exists()}
    start |= set(re.findall(r"\bart/(\w+)\.py", (ROOT / "art/labor/lager.toml").read_text("utf8")))
    files = set(closure(ROOT, sorted(start))[0])
    return files, sorted(set(known) - {f.split("/")[1].removesuffix(".py") for f in files}), known


def ready(out):
    """Was vorher noch zu tun ist"""
    wrong = []
    if git("status", "--porcelain").strip():
        wrong.append("There are changes that are not committed.")
    for g in GAMES:
        to = out / g
        if not (to / ".git").exists():
            wrong.append(f"{to} is missing. First: python scripts/demos/extract {g}")
            continue
        first = git("log", "--reverse", "--format=%B", at=to)
        commit = re.search(r"commit ([0-9a-f]{40})(.*)", first)
        if not commit or commit[2].startswith(" with changes"):
            wrong.append(f"{to} was not taken from a clean commit of this repository.")
        elif git("status", "--porcelain", at=to).strip():
            wrong.append(f"{to} has changes that are not committed.")
        elif new := git("diff", "--name-only", commit[1], "HEAD", "--", f"games/{g}", "art", ":!art/labor").split():
            wrong.append(f"{to} is older than these files here, take it out again:\n    " + "\n    ".join(new))
        else:
            here = ROOT / "games" / g
            for p in (p for k in ("models", "textures", "sounds", "skies") for p in (here / k).glob("*")):
                new = to / p.relative_to(here)
                if not new.is_file() or new.stat().st_size != p.stat().st_size:
                    wrong.append(f"{new} is missing or has another size than here.")
    r = subprocess.run([sys.executable, "scripts/next_release.py", LIST, "--check"], cwd=ROOT, capture_output=True)
    if r.returncode:
        wrong.append((r.stdout + r.stderr).decode("utf8", "replace").strip())
    return wrong


def mentions(gone):
    """Zeilen in dem, was bleibt, die auf Entferntes zeigen. Wörter in Texten der Engine zählen nicht"""
    names = "|".join(GAMES)
    old = re.compile(rf"games/(?:{names})\b|--game (?:{names})\b|scripts/demos|\bart/(?:{'|'.join(gone)})(?:\.py|/)")
    for f in git("ls-files").splitlines():
        if f.startswith(("docs/media/", "crates/")) or not (ROOT / f).is_file():
            continue
        try:
            text = (ROOT / f).read_text("utf8")
        except UnicodeDecodeError:
            continue
        yield from (f"{f}:{n}: {z.strip()[:110]}" for n, z in enumerate(text.splitlines(), 1) if old.search(z))


def main():
    sys.stdout.reconfigure(encoding="utf8", line_buffering=True)
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--do", action="store_true")
    a.add_argument("--commit", action="store_true")
    a.add_argument("--out", type=Path, default=ROOT.parent / "demos")
    a.add_argument("--at", default="")
    o = a.parse_args()
    stay, gone, known = kept()
    files = [f for m in gone for f in known[m]]
    files += [f for g in GAMES for f in tracked(ROOT, f"games/{g}")] + tracked(ROOT, *LOOSE)
    print(f"Go: games/{{{','.join(GAMES)}}}, {', '.join(LOOSE)}\nand from art/: {', '.join(gone)}")
    print(f"together {len(files)} files. {len(stay)} files of art/ stay beside art/labor.")
    wrong = ready(o.out.resolve())
    if wrong:
        print("Not ready:\n  " + "\n  ".join(wrong))
    if not o.do or wrong:
        sys.exit(bool(wrong))
    words = [f"{g.upper()}={o.at + g if o.at else '-'}" for g in GAMES]
    subprocess.run([sys.executable, "scripts/next_release.py", LIST, *words], cwd=ROOT, check=True)
    for k in range(0, len(files), 200):
        git("rm", "-q", "-f", "--", *files[k : k + 200])
    git("add", "-A")
    if left := list(mentions(gone)):
        print("\nThese lines still name what is gone:\n  " + "\n  ".join(left))
    if o.commit:
        git("commit", "-q", "-m", COMMIT)
    big = [d for g in GAMES if (d := ROOT / "games" / g).is_dir()]
    if big:
        print("\nGit does not know what is left in these folders. The new repositories have the same files, remove the")
        print("folders by hand when those games run:\n  " + "\n  ".join(map(str, big)))
    print("\nNext: cargo test --release --workspace, skald --game labor check, skald example")


if __name__ == "__main__":
    main()
