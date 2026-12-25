"""What do the switches cost that a browser forces on a game? python3 tests/web/steps.py PROGRAM [ROUNDS]"""

import json, os, statistics, subprocess, sys
from pathlib import Path

PROGRAM = Path(sys.argv[1]).resolve()
ROUNDS = int(sys.argv[2]) if len(sys.argv) > 2 else 5
STEPS = 3000
CLOSE = [("topdown2d", "finish"), ("thirdperson", "climb"), ("survival", "keeper"), ("town", "mayor")]
MORE = [
    ("arena", "play"), ("cards", "player"), ("factory", "foreman"), ("firstperson", "run"), ("football", "play"),
    ("metroidvania", "play"), ("platformer", "play"), ("platformer2d", "finish"), ("puzzle", "solve"),
    ("racing", "drive"), ("rhythm", "pianist"), ("rpg2d", "play"), ("story", "story"), ("strategy", "command"),
    ("tactics", "command"), ("topdown", "hold"), ("wildlife", "ranger"),
]
HANDS, JIT, RAYON = {"SKALD_HANDS": "0"}, {"SKALD_JIT": "0"}, {"RAYON_NUM_THREADS": "1"}
WAYS = {
    "normal": ({}, False),
    "again": ({}, False),
    "no hands": (HANDS, False),
    "no JIT": (JIT, False),
    "rayon 1": (RAYON, False),
    "all three": (HANDS | JIT | RAYON, False),
    "one core": (HANDS | JIT | RAYON, True),
}
FEW = ("normal", "one core")
VALUES = ("load", "mean", "p50", "p95", "p99", "worst")


def play(kind, bot, way):
    env, alone = WAYS[way]
    pin = ["taskset", "-c", "1"] if alone else []
    call = [*pin, str(PROGRAM), "play", kind, bot, str(STEPS)]
    r = subprocess.run(call, env=os.environ | env, capture_output=True, text=True, timeout=900)
    if r.returncode:
        sys.exit(f"{kind} {way}: {r.stderr[-3000:]}")
    return json.loads(r.stdout.splitlines()[-1])


def main():
    subprocess.run([PROGRAM, "make", *[k for k, _ in CLOSE + MORE]], check=True)
    rows, everything = [], []
    for kind, bot in CLOSE + MORE:
        play(kind, bot, "normal")
        ways, rounds = (list(WAYS), ROUNDS) if (kind, bot) in CLOSE else (list(FEW), 3)
        got = {w: [] for w in ways}
        for k in range(rounds):
            for way in ways[:: 1 if k % 2 == 0 else -1]:
                got[way].append(play(kind, bot, way))
                everything.append({"way": way, "round": k} | got[way][-1])
        for way, runs in got.items():
            half = [f"{statistics.median(r[v] for r in runs):.2f}" for v in VALUES]
            ratio = [r["mean"] / n["mean"] for r, n in zip(runs, got["normal"])]
            spread = f"{statistics.median(ratio):.2f} ({min(ratio):.2f} to {max(ratio):.2f})"
            rows.append(f"| {kind} | {way} | {runs[0]['steps']} | " + " | ".join(half) + f" | {spread} |")
            print(rows[-1], flush=True)
    Path("cache/web").mkdir(parents=True, exist_ok=True)
    Path("cache/web/steps.json").write_text(json.dumps(everything, indent=1), "utf8")
    head = "| Game | Switches | Steps | " + " | ".join(VALUES) + " | Mean compared with normal |"
    text = "\n".join([f"Milliseconds a step, middle of {ROUNDS} runs or 3, on {os.cpu_count()} cores", "", head,
                      "|" + "---|" * 10, *rows, ""])
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        Path(out).open("a", encoding="utf8").write(text)


main()
