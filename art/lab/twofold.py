import hashlib
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from store import LABOR, PARTS  # noqa: E402


def sets():
    every = defaultdict(dict)
    for p in sorted((LABOR / "textures").iterdir()):
        if m := re.fullmatch(rf"(.+)_({PARTS})\.png", p.name):
            every[m[1]][m[2]] = p
    return every


def same(every):
    after_size = defaultdict(list)
    for name, parts in every.items():
        after_size[tuple((t, p.stat().st_size) for t, p in sorted(parts.items()))].append(name)
    total = {}

    def content(p):
        nr = p.stat().st_ino
        if nr not in total:
            with open(p, "rb") as f:
                total[nr] = hashlib.file_digest(f, "md5").hexdigest()
        return total[nr]

    groups = defaultdict(list)
    for names in after_size.values():
        for n in names if len(names) > 1 else []:
            groups[tuple((t, content(p)) for t, p in sorted(every[n].items()))].append(n)
    return [g for g in groups.values() if len(g) > 1]


def main():
    every = sets()
    files = [LABOR / "materials.toml", *(LABOR / "materials").glob("*.toml")]
    texts = {p: p.read_bytes().decode("utf8") for p in files}
    named = Counter(n for t in texts.values() for n in re.findall(r'\bset = "([^"]+)"', t))
    topics = {p.stem.split("_")[0] for p in (LABOR / "scenes").glob("*.toml")}
    square, about = 0, {}
    for g in same(every):
        one = min(g, key=lambda n: (n.split("_")[0] in topics, -named[n], n))
        about |= {n: one for n in g if n != one}
        big = sum(p.stat().st_size for p in every[one].values())
        square += big * (len(g) - 1)
        print(f"{big >> 20:5} MB  {one} = {', '.join(n for n in g if n != one)}")
    print(f"{len(about)} sets too many, {square >> 20} MB")
    if "--one" not in sys.argv:
        return
    for p, t in texts.items():
        new = re.sub(r'\bset = "([^"]+)"', lambda m: f'set = "{about.get(m[1], m[1])}"', t)
        if new != t:
            p.write_bytes(new.encode("utf8"))
    rest = "\n".join(p.read_text(encoding="utf8") for a in ("*.toml", "*.luau") for p in LABOR.rglob(a))
    for n in about:
        if f'"{n}"' in rest and not (LABOR / "models" / f"{n}.skraw").exists():
            print(f"{n} stays: a text still names it")
            continue
        for p in every[n].values():
            p.unlink()


if __name__ == "__main__":
    main()
