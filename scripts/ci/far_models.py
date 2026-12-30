import argparse, subprocess, sys, tomllib
from pathlib import Path

LESS, DOTS = 0.5, 100


def marked(game):
    known = {}
    for f in [*sorted((game / "materials").glob("*.toml")), game / "materials.toml"]:
        if f.is_file():
            known.update(tomllib.loads(f.read_text("utf8")))
    names = lambda key: ",".join(n for n, m in known.items() if isinstance(m, dict) and m.get(key) is True)
    return [names("cutout"), names("fur")]


def measure(program, game, out):
    with open(out, "w", encoding="utf8") as f:
        subprocess.run([program, game / "models", *marked(game)], stdout=f, check=True)
    print(sum(1 for _ in open(out, encoding="utf8")) - 1, "materials of models measured,", out)


def read(file):
    head, *rows = [line.split("\t") for line in Path(file).read_text("utf8").splitlines()]
    return head[3:], {(r[0], r[1]): [float(x) for x in r[2:]] for r in rows}


def compare(old, new):
    (errors, before), (_, after) = read(old), read(new)
    if before.keys() != after.keys():
        sys.exit(f"Not the same models: {sorted(before.keys() ^ after.keys())[:5]}")
    sizes, bad, few = [float(e) for e in errors], [], []
    for key, (full, *was) in before.items():
        now = after[key][1:]
        lost = [((min(a, full) - b) / e**2, e, a, b) for e, a, b in zip(sizes, was, now) if b < min(a, full) * LESS]
        if not lost:
            continue
        dots, e, a, b = max(lost)
        line = f"{', '.join(key)}: {a:.2f} of {full:.2f} m² were left where a pixel is {e} m wide, now {b:.2f} m², "
        (bad if dots >= DOTS else few).append((dots, line + f"{dots:.0f} pixels less"))
    print(f"{len(before)} materials of {len({k[0] for k in before})} models compared")
    show = lambda all: "".join(f"\n  {line}" for _, line in sorted(all, reverse=True)[:20])
    if few:
        print(f"{len(few)} lose more than half, but fewer than {DOTS} pixels. Hardly anybody sees that:{show(few)}")
    if bad:
        sys.exit(f"{len(bad)} lose more than half of what the older version draws far away. Look at them on a card "
                 f"before you publish:{show(bad)}")
    print("No more than that is missing far away" if few else "Nothing is missing far away")


def main():
    ask = argparse.ArgumentParser(description="How much of every model is left far away, and is it less than before?")
    do = ask.add_subparsers(dest="do", required=True)
    m = do.add_parser("measure", help="PROGRAM is the example 'far' of skald-asset")
    m.add_argument("program")
    m.add_argument("game", type=Path)
    m.add_argument("out")
    c = do.add_parser("compare")
    c.add_argument("old")
    c.add_argument("new")
    a = ask.parse_args()
    measure(a.program, a.game, a.out) if a.do == "measure" else compare(a.old, a.new)


if __name__ == "__main__":
    main()
