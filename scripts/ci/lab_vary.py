import json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2]
OLD = HERE.parent / "old"
GAME = OLD / "tests/lab"
SKALD = Path(os.environ["CARGO_TARGET_DIR"]) / "fast/skald"
REVS = [("e157fb195", "", []), ("c5d401c5d", "", [])] + [
    ("c5d401c5d", rev, ["crates/skald-core/src", "crates/skald-core/lua"]) for rev in ("2816ead51", "03b6f6e4f")
]
FIGHT = """
    local ai = require("skald/ai")
    local me, you = ai.of(world:find("stranger")), ai.of(world:find("warden"))
    T = T or { n = 0 }
    if me and you and me.turn ~= T.n and time.now < 75 then
        T.n = me.turn
        local d = dist(me.e.pos, you.e.pos)
        local v, u = vector.magnitude(me.e.vel), vector.magnitude(you.e.vel)
        print(string.format("T %.2f d %.1f me %s %.1f %s hp %d you %s %.1f %s hp %d away %.1f at %.1f %.1f",
            time.now, d, me:doing(), v, me.f.state or "-", me.f.hp, you:doing(), u, you.f.state or "-", you.f.hp,
            you.boss and you.boss.away or -1, me.e.pos.x, me.e.pos.z))
    end
"""
ROAD = """
    if clock % 60 == 0 and time.now < 125 then
        local C, line = _G.C, ""
        for _, e in traffic.cars do
            local p = e.pos
            if math.abs(p.x) < 32 and math.abs(p.z) < 32 then
                local f = e.car.forward
                line ..= string.format(" %d:%.0f,%.0f>%.1f,%.1f@%.1f", e.id, p.x, p.z, f.x, f.z, e.car.speed)
            end
        end
        local q, f = car.pos, car.forward
        print(string.format("R %.0f p %.1f,%.1f,%.1f>%.1f,%.1f v %.1f left %.0f lost %.1f pace %.1f off %.1f %s%s", time.now,
            q.x, q.y, q.z, f.x, f.z, car.speed, C and C.left or -1, C and C.lost or -1, C and C.pace or -1,
            C and C.off or -1, tostring(traffic:light(car.pos, car.forward)), line))
    end
"""
FALL = """
    local b, o, h = world:find("footbridge"), world:find("ogre"), world:find("house")
    F = (F or -1) + 1
    if F % 30 == 0 and time.now > 15 and time.now < 27 then
        print(string.format("F %.1f bridge %.3f %s house %.3f ogre %.1f,%.1f,%.1f", time.now, b.standing,
            tostring(b.broken), h.standing, o.pos.x, o.pos.y, o.pos.z))
    end
"""


def edits(k, traces):
    t = f"{k / 60:.4f}"
    bot = "bots/einsturz.luau"
    yield "einsturz", [
        (bot, "past > 2 then", f"past > 2 + {t} then"),
        (bot, "local step, since", "local F\nlocal step, since"),
        (bot, "    local past = ", f"{FALL}    local past = "),
    ]
    if not traces:
        return
    fight = [
        ("scenes/koepfe_boss.toml", "pos = [0, 0, 6]", f"pos = [{k % 4 * 0.01:.2f}, 0, 6]"),
        ("bots/koepfe_boss.luau", "local function missing(b)", "local T\nlocal function missing(b)"),
        ("bots/koepfe_boss.luau", "    local b = store.boss\n    if", f"{FIGHT}    local b = store.boss\n    if"),
    ]
    if k > 3:
        fight.append(("minds/koepfe_gegner.toml", "lock = 2\n", "lock = 4\n"))
    yield "koepfe_boss", fight
    yield "fahrzeug_verkehr", [
        ("scenes/fahrzeug_verkehr.toml", "pos = [-120, 0, -13]", f"pos = [{-120 + k * 0.05:.2f}, 0, -13]"),
        ("scripts/fahrzeug_verkehr.luau", "course.pace = pace()", "course.pace = pace() _G.C = course"),
        ("bots/fahrzeug_verkehr.luau", "    way += ", f"{ROAD}    way += "),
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
    for rev, more, where in REVS:
        subprocess.run(["git", "-C", OLD, "checkout", "-q", "-f", rev], check=True)
        if more:
            show = ["git", "-C", OLD, "diff", f"{more}^", more, "--", *where]
            patch = subprocess.run(show, check=True, capture_output=True).stdout
            took = subprocess.run(["git", "-C", OLD, "apply", "--3way"], input=patch, capture_output=True)
            print("patch", more, took.returncode, took.stderr[-400:].decode(), flush=True)
            subprocess.run(["git", "-C", OLD, "reset", "-q"], check=True)
            rev += f"+{more}"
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
        for k in range(6 if more else 8):
            todo, was = [], {}
            for bot, changes in edits(k, not more):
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
