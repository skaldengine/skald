import argparse, subprocess, sys, tomllib
from pathlib import Path

LEAST, SMALL, LESS = 0.05, 0.1, 0.5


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
    bad = []
    for key, was in before.items():
        now, full = after[key], was[0]
        if full < LEAST:
            continue
        lost = [k for k, (a, b) in enumerate(zip(was, now)) if a > full * SMALL and b < a * LESS]
        if lost:
            k = max(lost, key=lambda k: was[k] - now[k])
            at = "close up" if k == 0 else f"where {errors[k - 1]} m are no longer seen"
            share = [round(x / full * 100) for x in (was[k], now[k])]
            bad.append((was[k] - now[k], f"{key[0]}, {key[1]}: {share[0]} % of {full:.1f} m² were left {at}, "
                        f"now {share[1]} %"))
    print(f"{len(before)} materials of {len({k[0] for k in before})} models compared")
    if bad:
        lines = "\n  ".join(line for _, line in sorted(bad, reverse=True))
        sys.exit(f"{len(bad)} lose more than half of what the older version draws far away. Look at them on a card "
                 f"before you publish:\n  {lines}")
    print("None loses more than half of what the older version draws far away")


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
