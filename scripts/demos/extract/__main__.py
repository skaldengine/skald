"""Puts each demo game into a Git repository of its own: texts of the game, the scripts in art/ that make its models,
README, licence, notes for agents. Large files that Git does not know are linked, not copied.

python scripts/demos/extract [klamm winterwacht weltenflug] [--dry] [--out FOLDER] [--from FOLDER] [--copy] [--no-git]

--out   where the repositories go, by default the folder demos beside this repository. Has to be on the same drive.
--from  the copy of the repository to read from, by default this one
Nothing is deleted or changed here, nothing goes to the internet. What to take along is in plan.toml. While both folders
exist, a large file is the same file in both: write new ones beside it and rename, or use --copy."""

import argparse
import os
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import needs  # noqa: E402
import paths  # noqa: E402
from closure import closure, imports, tracked  # noqa: E402

SOURCE = "https://github.com/vibec-studios/skald"
TEXT = (".toml", ".luau", ".py", ".md", ".txt", ".json")
# Was im Ordner eines Spiels liegen darf und zu groß für git ist
LARGE = ("models", "textures", "sounds", "skies", "motions")


def options():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("games", nargs="*")
    a.add_argument("--dry", action="store_true")
    a.add_argument("--copy", action="store_true")
    a.add_argument("--no-git", action="store_true")
    a.add_argument("--from", dest="root", type=Path, default=HERE.parents[2])
    a.add_argument("--out", type=Path)
    o = a.parse_args()
    o.root = o.root.resolve()
    o.out = (o.out or o.root.parent / "demos").resolve()
    if o.out == o.root or o.root in o.out.parents:
        sys.exit("--out has to be outside of this repository.")
    return o


def texts(root, game, plan):
    """Alle kleinen Dateien des neuen Repositorys: Ziel -> Text oder Bytes. Dazu, welche Werkzeuge mitkamen"""
    out, base = {}, f"games/{game}/"

    def take(src, dst):
        b = (root / src).read_bytes()
        out[dst] = b.decode("utf8").replace("\r\n", "\n") if src.endswith(TEXT) else b

    for f in tracked(root, base):
        if not f.endswith(".gitignore"):
            take(f, f[len(base) :])
    generators, tools = closure(root, plan.get("art", []))
    for f in generators:
        take(f, f)
    for src, dst in {**plan.get("files", {}), **plan.get("licences", {})}.items():
        for f in tracked(root, src):
            take(f, dst + f[len(src) :])
            if f.endswith(".py"):
                start = [i for i in imports(out[dst]) if (root / f"art/{i}.py").is_file()]
                add, more = closure(root, start)
                tools += start + more
                for g in add:
                    take(g, g)
    for f, t in out.items():
        if isinstance(t, str):
            out[f] = paths.rewrite(t, game)
    for c in plan.get("change", []):
        if out[c["file"]].count(c["now"]) != 1:
            sys.exit(f"plan.toml: {c['file']} does not contain exactly once: {c['now']}")
        out[c["file"]] = out[c["file"]].replace(c["now"], c["then"])
    readme = (HERE / f"readme/{game}.md").read_text("utf8")
    readme = readme.replace("COMMON", (HERE / "readme/common.md").read_text("utf8").strip())
    out["README.md"] = readme.replace("ABOUT", plan["about"]).replace("SKALD", SOURCE)
    out["AGENTS.md"] = (root / "crates/skald-cli/template/AGENTS.md").read_text("utf8")
    out["LICENSE"] = (root / "LICENSE").read_text("utf8")
    out[".gitignore"] = (HERE / "gitignore").read_text("utf8")
    out["art/assets.py"] = (HERE / "assets.py").read_text("utf8").replace("GAME-assets", f"{game}-assets")
    return out, sorted(set(tools))


def large(root, game, plan, small):
    """Alle großen Dateien: Ziel -> Quelle"""
    here, art = root / "games" / game, root / "cache/art"
    out = {}
    for d in LARGE:
        out |= {p.relative_to(here).as_posix(): p for p in sorted((here / d).rglob("*")) if p.is_file()}
    out |= {p.name: p for p in here.glob("*.hgt")}
    found = needs.shared(art, root / "crates/skald-core/lua", here, small, plan.get("without", []))
    out |= {p.relative_to(art).as_posix(): p for p in found}
    for d in plan.get("data", []):
        if (art / d).is_file():
            out[d] = art / d
        else:
            print(f"  missing: cache/art/{d}")
    cooked = needs.cooked([root / "cache/cooked" / game, root / "cache/cooked"], out.values())
    return out, {f"cache/cooked/{game}/{p.name}": p for p in cooked}


def check(small):
    """Was nach dem Umschreiben noch falsch ist"""
    wrong = []
    own = {f.split("/")[1].removesuffix(".py") for f in small if f.startswith("art/")}
    known = {p.name.removesuffix(".py") for p in (HERE.parents[2] / "art").iterdir()}
    for f, t in small.items():
        if not isinstance(t, str) or f in ("README.md", "AGENTS.md"):
            continue
        wrong += paths.left(f, t)
        if f.endswith(".py") and not (bad := paths.broken(f, t)):
            wrong += [f"{f}: imports {i}, which did not come along" for i in set(imports(t)) & known - own]
        elif f.endswith(".py"):
            wrong += bad
    return wrong


def write(o, game, small, big):
    to = o.out / game
    if to.exists() and any(to.iterdir()):
        sys.exit(f"{to} is not empty. Choose another --out or remove it yourself.")
    for f, t in small.items():
        (to / f).parent.mkdir(parents=True, exist_ok=True)
        (to / f).write_bytes(t.encode("utf8") if isinstance(t, str) else t)
    for f, p in big.items():
        (to / f).parent.mkdir(parents=True, exist_ok=True)
        (shutil.copy2 if o.copy else os.link)(p.resolve(), to / f)
    if o.no_git:
        return
    git = lambda *a, at=to: subprocess.run(["git", *a], cwd=at, check=True, capture_output=True, encoding="utf8").stdout
    commit = git("rev-parse", "HEAD", at=o.root).strip()
    if git("status", "--porcelain", at=o.root).strip():
        commit += " with changes that were not committed"
    git("init", "-b", "main")
    git("add", "-A")
    text = f"{game} in a repository of its own\n\nTaken from the repository of the engine Skald, commit {commit}."
    git("commit", "-m", text)


def main():
    o = options()
    plans = tomllib.loads((HERE / "plan.toml").read_text("utf8"))
    games = o.games or list(plans)
    if wrong := [g for g in games if g not in plans]:
        sys.exit(f"plan.toml knows no game {', '.join(wrong)}. It knows: {', '.join(plans)}")
    mb = lambda files: sum(p.stat().st_size for p in files) // 1_000_000
    failed = False
    for g in games:
        small, tools = texts(o.root, g, plans[g])
        big, cooked = large(o.root, g, plans[g], small)
        shared = [p for p in big.values() if (o.root / "cache/art") in p.parents]
        print(f"{g} -> {o.out / g}")
        print(f"  {len(small)} files for Git, {sum(map(len, small.values())) // 1000} KB")
        print(f"  {sum(f.startswith('art/') for f in small)} of them in art/, general tools: {', '.join(tools)}")
        print(f"  {len(big)} large files, {mb(big.values())} MB, {len(shared)} of them from cache/art")
        print(f"  {len(cooked)} prepared files, {mb(cooked.values())} MB")
        if wrong := check(small):
            failed = True
            print("  still wrong, add a rule to paths.py or a change to plan.toml:\n    " + "\n    ".join(wrong))
        elif not o.dry:
            write(o, g, small, {**big, **cooked})
            print("  done")
    print("Dry run, nothing was written." if o.dry else "Next: run skald check and skald test in each folder.")
    sys.exit(failed)


if __name__ == "__main__":
    main()
