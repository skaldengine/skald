import json, os, re, subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2]
GAME = HERE / "tests/lab"
SKALD = HERE / "target/fast/skald"
LUA = HERE / "crates/skald-core/lua"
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
    if F % 15 == 0 and time.now > 16 and time.now < 24 then
        local line = ""
        for _, y in { 0.15, 0.4, 0.7, 1.0, 1.6, 2.2, 2.8 } do
            for _, z in { -0.4, 0, 0.4 } do
                local hit = world:ray(o.pos + v3(0.2, y, z), v3(-1, 0, 0), 2, { limbs = true, ignore = o })
                if hit then line ..= string.format(" %.2f/%.1f:%s@%.2f", y, z, hit.entity and hit.entity.name or "?", hit.dist) end
            end
        end
        for _, y in { 0.92, 1.68, 2.45 } do
            local at = o.pos + v3(0, y, 0)
            local hit = world:sweep({ shape = "sphere", size = { 0.54 }, pos = at, dir = v3(-1, 0, 0), max = 0.2 })
            if hit then
                line ..= string.format(" [%.2f %s@%.3f %.2f,%.2f,%.2f]", y, hit.entity and hit.entity.name or "?", hit.dist, hit.normal.x, hit.normal.y, hit.normal.z)
            end
            for _, e in world:overlap({ shape = "sphere", size = { 0.6 }, pos = at }) do line ..= " " .. e.name end
        end
        line ..= string.format(" at %.5f,%.5f", o.pos.x, o.pos.z)
        print(string.format("F %.2f bridge %.3f house %.3f ogre %.2f,%.2f,%.2f v %.2f%s", time.now, b.standing,
            h.standing, o.pos.x, o.pos.y, o.pos.z, vector.magnitude(o.vel), line))
    end
"""
SPOTS = """
            print(string.format("S %.2f %s at %s foe %s far %.1f:", time.now, me.e.name, tostring(me.e.pos), tostring(foe.pos), far))
            for _, s in list do
                print("S  ", s.pos, s.score, s.notes.range, s.notes.cover, s.notes.path)
            end
            if list[1] then
                local ok = me:reach(list[1].pos, { speed = o.speed or 4, near = 0.5 }, 4)
                print("S   reached", ok, time.now, me.e.going, me.e.pos)
            end
"""


def edits(k):
    bot = "bots/collapse.luau"
    yield "collapse", [
        (bot, "past > 2 then", f"past > 2 + {k / 60:.4f} then"),
        (bot, "local step, since", "local F\nlocal step, since"),
        (bot, "    local past = ", f"{FALL}    local past = "),
    ]
    yield "heads_boss", [
        ("scenes/heads_boss.toml", "pos = [0, 0, 6]", f"pos = [{k * 0.01:.2f}, 0, 6]"),
        ("bots/heads_boss.luau", "local function missing(b)", "local T\nlocal function missing(b)"),
        ("bots/heads_boss.luau", "    local b = store.boss\n    if", f"{FIGHT}    local b = store.boss\n    if"),
    ]
    yield "vehicle_traffic", [
        ("scenes/vehicle_traffic.toml", "pos = [-120, 0, -13]", f"pos = [{-120 + k * 0.05:.2f}, 0, -13]"),
        ("scripts/vehicle_traffic.luau", "course.pace = pace()", "course.pace = pace() _G.C = course"),
        ("bots/vehicle_traffic.luau", "    way += ", f"{ROAD}    way += "),
    ]


def play(bot):
    run = subprocess.run(
        [SKALD, "--game", GAME, "test", bot, "--jobs", "1"],
        cwd=HERE, env=os.environ | {"SKALD_LUA": str(LUA)}, timeout=900,
        capture_output=True, text=True, encoding="utf8", errors="replace",
    )  # fmt: skip
    return run.returncode, run.stdout + run.stderr


def main():
    result, out = {}, HERE / "out"
    first = subprocess.run(
        ["python3", "scripts/ci/lab_test.py", "collapse", "--skald", SKALD, "--out", out / "bots.json"],
        cwd=HERE, capture_output=True, text=True,
    )  # fmt: skip
    print(first.stdout[-300:], first.stderr[-300:], flush=True)
    p = LUA / "ai/fight.luau"
    text = p.read_text("utf8")
    old = "            if list[1] then me:reach(list[1].pos, { speed = o.speed or 4, near = 0.5 }, 4) end\n"
    assert old in text
    p.write_text(text.replace(old, SPOTS), "utf8")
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
                (out / f"{bot}-{k}.txt").write_text(text, "utf8")
                told = [t.strip() for t in text.splitlines() if re.match(r"\s*(OK|FAILED) ", t)]
                result[f"{bot} {k}"] = [code, told]
                print("PLAY", k, " ".join(told)[-230:] or text[-300:], flush=True)
        for p, text in was.items():
            p.write_text(text, "utf8")
    (out / "vary.json").write_text(json.dumps(result, indent=1), "utf8")


main()
