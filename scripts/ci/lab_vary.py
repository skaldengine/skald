import json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2]
OLD = HERE.parent / "old"
GAME = OLD / "tests/lab"
SKALD = Path(os.environ["CARGO_TARGET_DIR"]) / "fast/skald"
REVS = "3df121280 c5d401c5d 117d2b36a fab64c151 70c2eaa5f 2816ead51 2b499e130 03b6f6e4f 08e68a0df 0a26f62d0 e157fb195"
PROBE = """
    local me = require("skald/ai").of(world:find("stranger"))
    P = P or { n = 0, ready = 0, thinks = 0, both = 0, gap = {}, last = 0, turn = 0, was = false, did = {} }
    if me and me.f then
        P.n += 1
        if me.turn ~= P.turn then
            P.thinks += 1
            local g = P.n - P.last
            P.gap[g] = (P.gap[g] or 0) + 1
            P.last, P.turn = P.n, me.turn
            if P.was then P.both += 1 end
            local d = me:doing()
            P.did[d] = (P.did[d] or 0) + 1
        end
        P.was = me.f:ready()
        if P.was then P.ready += 1 end
        if P.n % 1200 == 0 then
            local g, d = "", ""
            for k, v in P.gap do g ..= ` {k}:{v}` end
            for k, v in P.did do d ..= ` {k}:{v}` end
            print(`PROBE n {P.n} ready {P.ready} thinks {P.thinks} both {P.both} hp {me.f.hp} gaps{g} did{d}`)
        end
    end
"""


def edits(k):
    t = f"{k / 60:.4f}"
    yield "einsturz", [("bots/einsturz.luau", "past > 9 then", f"past > 9 + {t} then")]
    yield "koepfe_boss", [
        ("scenes/koepfe_boss.toml", "pos = [0, 0, 6]", f"pos = [{k * 0.01:.2f}, 0, 6]"),
        ("bots/koepfe_boss.luau", "local function missing(b)", "local P\nlocal function missing(b)"),
        ("bots/koepfe_boss.luau", "    local b = store.boss\n    if", f"{PROBE}    local b = store.boss\n    if"),
    ]
    yield "fahrzeug_verkehr", [
        ("scenes/fahrzeug_verkehr.toml", "pos = [-120, 0, -13]", f"pos = [{-120 + k * 0.05:.2f}, 0, -13]")
    ]


def play(bot):
    run = subprocess.run(
        [SKALD, "--game", GAME, "test", bot, "--jobs", "1"],
        cwd=OLD, env=os.environ | {"SKALD_HOME": str(OLD)}, timeout=900,
        capture_output=True, text=True, encoding="utf8", errors="replace",
    )  # fmt: skip
    return run.returncode, run.stdout + run.stderr


def main():
    result = {}
    out = HERE / "out"
    for rev in sys.argv[1:] or REVS.split():
        subprocess.run(["git", "-C", OLD, "checkout", "-q", "-f", rev], check=True)
        (GAME / "budget.toml").unlink(missing_ok=True)
        build = ["cargo", "build", "--locked", "--profile", "fast", "--workspace", "--bin", "skald"]
        made = subprocess.run(build, cwd=OLD, capture_output=True, text=True)
        print(f"== {rev}", "builds" if made.returncode == 0 else made.stderr[-600:], flush=True)
        if made.returncode:
            continue
        first = subprocess.run(
            [sys.executable, HERE / "scripts/ci/lab_test.py", "einsturz", "--skald", SKALD, "--root", OLD]
            + ["--out", out / f"{rev}.json"], capture_output=True, text=True,
        )  # fmt: skip
        print(first.stdout[-300:], flush=True)
        for k in range(8):
            todo, was = [], {}
            for bot, changes in edits(k):
                for file, a, b in changes:
                    p = GAME / file
                    text = p.read_text("utf8")
                    assert a in text, (file, a)
                    was.setdefault(p, text)
                    p.write_text(text.replace(a, b, 1), "utf8")
                todo.append(bot)
            with ThreadPoolExecutor(3) as pool:
                for bot, (code, text) in zip(todo, pool.map(play, todo)):
                    (out / f"{rev}-{bot}-{k}.txt").write_text(text, "utf8")
                    told = [t.strip() for t in text.splitlines() if re.match(r"\s*(OK|FAILED) ", t)]
                    result[f"{rev} {bot} {k}"] = [code, told]
                    print(rev, k, " ".join(told)[-230:], flush=True)
            for p, text in was.items():
                p.write_text(text, "utf8")
        (out / "vary.json").write_text(json.dumps(result, indent=1), "utf8")


main()
