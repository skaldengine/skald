import json
import os
import re
import shutil
import struct
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from places import ROOT  # noqa: E402

STORE = Path(ROOT, "cache", "store")
LABOR = Path(os.environ.get("LABOR") or Path(ROOT, "tests", "lab"))
SINCE = [Path(ROOT, "cache", "art")]
PARTS = "base|norm|orm|height|alpha|mask"


def head(p):
    with open(p, "rb") as f:
        assert f.read(4) == b"SKRW", p
        return json.loads(f.read(struct.unpack("<I", f.read(4))[0]))


def sets_inside_labor():
    folder = Path(ROOT, "tests", "lab")
    texts = [folder / "materials.toml", *(folder / "materials").glob("*.toml")]
    return {n for p in texts for n in re.findall(r'\bset = "([^"]+)"', p.read_text(encoding="utf8"))}


def renamed(source, target, textile):
    alt = head(source)
    new = dict(alt, materials=[textile(m) for m in alt["materials"]])
    b = json.dumps(new).encode()
    b += b" " * (-len(b) % 4)
    beside = Path(f"{target}.tmp")
    beside.parent.mkdir(parents=True, exist_ok=True)
    with open(source, "rb") as f, open(beside, "wb") as z:
        f.seek(4)
        f.seek(struct.unpack("<I", f.read(4))[0], 1)
        z.write(b"SKRW" + struct.pack("<I", len(b)) + b)
        shutil.copyfileobj(f, z, 1 << 24)
    os.replace(beside, target)
    return alt["materials"]


def link(source, target):
    if Path(target).exists():
        return
    Path(target).parent.mkdir(parents=True, exist_ok=True)
    try:
        os.link(os.path.realpath(source), target)
    except OSError:
        shutil.copy2(source, target)


def find(folder, pattern):
    for o in (STORE, *SINCE):
        if (o / folder).is_dir():
            if found := [p for p in (o / folder).iterdir() if re.fullmatch(pattern, p.name)]:
                return found
    return []


def record(folder, pattern):
    found = find(folder, pattern)
    for p in found:
        link(p, STORE / folder / p.name)
    return found


def model(name):
    if found := record("models", rf"{name}\.skraw"):
        for m in head(found[0])["materials"]:
            record("textures", rf"{m}_({PARTS})\.png")
    return found


def lend(models, prefix, sets=()):
    missing = []
    for old, new in models.items():
        source = STORE / "models" / f"{old}.skraw"
        if not source.exists():
            missing.append(old)
            continue
        surfaces = renamed(source, LABOR / "models" / f"{prefix}{new}.skraw", lambda m: prefix + m)
        print(new, *surfaces, flush=True)
    named = sets_inside_labor()
    for s in (s for s in sets if prefix + s in named):
        for p in (STORE / "textures").glob(f"{s}_*.png"):
            if re.fullmatch(rf"{s}_({PARTS})\.png", p.name):
                link(p, LABOR / "textures" / (prefix + p.name))
    if missing:
        sys.exit(f"{', '.join(missing)}: not in {STORE / 'models'}. First run: python art/lab/store.py --scans")


FETCH = {
    "models": model,
    "textures": lambda n: record("textures", rf"{n}_({PARTS})\.png"),
    "sounds": lambda n: record("sounds", rf"{n}(_\d+)?\.wav"),
    "skies": lambda n: record("skies", rf"{n}\.hdr"),
    "files": lambda n: record("", re.escape(n)),
}


def scans(listing):
    import scans as S

    STORE.mkdir(parents=True, exist_ok=True)
    (STORE / "game.toml").write_text('title = "Store"\nstart = "none"\n', encoding="utf8")
    parts = [p.name for p in (STORE / "models").glob("*.skraw")] if (STORE / "models").is_dir() else []
    models = [m for m in listing["scans"]["models"] if not any(t.startswith(m) for t in parts)]
    own = next(q for q in listing["made"] if q["by"] == "scans")
    sets = [t for t in own["textures"] if not FETCH["textures"](t)]
    different = {t: q for t, q in listing["scans"]["renamed"].items() if not FETCH["textures"](t)}
    sky = [s for s in own["skies"] if not FETCH["skies"](s)]
    S.load(
        [("models", m, listing["scans"]["models"][m]) for m in models]
        + [("textures", t, listing["scans"]["textures"]) for t in sets]
        + [("textures", q["from"], q["size"]) for q in different.values()]
        + [("sky", s + "_puresky", listing["scans"]["sky"]) for s in sky]
    )
    for m in models:
        S.model(m, STORE)
    for t in sets:
        S.texture(t, STORE / "textures")
    for t, q in different.items():
        S.texture(q["from"], STORE / "textures")
        for p in (STORE / "textures").glob(f"{q['from']}_*.png"):
            if m := re.fullmatch(rf"{q['from']}_({PARTS})\.png", p.name):
                os.replace(p, p.with_name(f"{t}_{m[1]}.png"))
    for s in sky:
        link(S.SCANS / "sky" / f"{s}_puresky.hdr", STORE / "skies" / f"{s}.hdr")


def main():
    listing = tomllib.loads((HERE / "store.toml").read_text(encoding="utf8"))
    if "--scans" in sys.argv:
        scans(listing)
    opened = []
    for m in listing["scans"]["models"]:
        opened += [] if record("models", rf"{m}(_[a-z]+\d*|_\d)*\.skraw") else [f"{m}: --scans"]
        record("textures", rf"{m}(_[a-z]+)?_({PARTS})\.png")
    opened += [f"{t}: --scans" for t in listing["scans"]["renamed"] if not FETCH["textures"](t)]
    for q in listing["made"]:
        for folder, fetch in FETCH.items():
            opened += [f"{n}: {q['by']}" for n in q.get(folder, []) if not fetch(n)]
    found = [p for p in STORE.rglob("*") if p.is_file()]
    print(f"{len(found)} files, {sum(p.stat().st_size for p in found) >> 20} MB in {STORE}")
    if opened:
        sys.exit("Missing, and this makes it:\n  " + "\n  ".join(opened))


if __name__ == "__main__":
    main()
