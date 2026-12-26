import re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

TRACE = """
local _sum, _n = 0, 0
on_tick(function()
    _n += 1
    for k, e in world:all() do
        local h = require("skald/health").of(e)
        _sum = (_sum * 1.0001 + k * (e.pos.x + 3 * e.pos.y + 7 * e.pos.z) + (if h then h.hp else 0)) % 1e6
    end
end)
local _pass = pass
local function pass(text) _pass(`{text} TRACE {string.format("%.9f", _sum)} after {_n} steps`) end
"""
skald, top = sys.argv[1], Path(tempfile.mkdtemp())


def trial(kind):
    subprocess.run([skald, "new", kind, "--kind", kind], cwd=top, check=True, capture_output=True)
    game = top / kind
    for bot in (game / "bots").glob("*.luau"):
        rows = bot.read_text("utf8").splitlines()
        at = next(i for i, r in enumerate(rows) if not r.startswith("--"))
        bot.write_text("\n".join(rows[:at]) + TRACE + "\n".join(rows[at:]) + "\n", "utf8")
    got = []
    for how in ["with hurt", "again", "without hurt"]:
        if how == "without hurt":
            for c in (game / "characters").glob("*.toml"):
                text, n = re.subn(r"^hurt = .*\n", "", c.read_text("utf8"), flags=re.M)
                assert n == 1, c
                c.write_text(text, "utf8")
        r = subprocess.run([skald, "test"], cwd=game, capture_output=True, text=True)
        said = re.sub(r"in +[\d.]+ s +([\d.]+ ms a step)?", "", r.stdout + r.stderr)
        rows = [l.strip() for l in said.splitlines() if "TRACE" in l or "FAILED" in l]
        got.append(rows)
        print(kind, "|", how, "|", r.returncode, rows or said[-600:], flush=True)
    same = got[0] == got[1] == got[2] and bool(got[0])
    print(kind, "SAME" if same else "DIFFERENT", flush=True)
    return same


with ThreadPoolExecutor(5) as pool:
    sys.exit(not all(list(pool.map(trial, ["survival", "topdown", "puzzle", "tactics", "cards"]))))
