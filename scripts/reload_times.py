import argparse
import json
import socket
import statistics
import subprocess
import time
from pathlib import Path

SCENE, THINGS = "scenes/klamm.toml", "scenes/klamm/things.toml"
BOWL = "pos = [3.3, 0.16, -31.1]"
FIRE = "fire = { pos = [0, 1.2, 0], scale = 2.0, power = 24 }"
WHITE, BLUE = "power = 24, tint = [1, 1, 1] }", "power = 24, tint = [0.1, 0.5, 1] }"
CHANGES = [
    ("hour", SCENE, "\ntime = 8.0", "\ntime = 19.4"),
    ("fog", SCENE, "\nfog = 0.0012", "\nfog = 0.012"),
    ("tint", THINGS, WHITE, BLUE),
    ("place", THINGS, BOWL, "pos = [-1.5, -0.05, -18.6]"),
]
CAM = {"cam": "-1.8,1.9,-4", "target": "-0.7,5,-36", "fov": 60}
STAGE = "hin(36) return 1"


class Line:
    def __init__(self, game):
        told = json.loads((game / "cache/dev.json").read_text())
        self.token = told["token"]
        self.to = socket.create_connection(("127.0.0.1", told["port"]))
        self.back = self.to.makefile(encoding="utf-8")

    def ask(self, cmd, **args):
        text = json.dumps({"token": self.token, "cmd": cmd, "args": args, "by": None})
        self.to.sendall((text + "\n").encode())
        answer = json.loads(self.back.readline())
        if "error" in answer:
            raise SystemExit(f"{cmd}: {answer['error']}")
        return answer["ok"]


def text_of(path):
    return path.read_bytes().decode("utf-8").replace("\r\n", "\n")


def save(path, text):
    path.write_bytes(text.encode("utf-8"))
    return time.perf_counter()


def prepared(game):
    scene, things = text_of(game / SCENE), text_of(game / THINGS)
    if "\ntime = 15.12" in scene:
        scene = scene.replace("\ntime = 15.12", "\ntime = 8.0")
    if WHITE not in things:
        head, bowl = things.split(BOWL)
        things = head + BOWL + bowl.replace(FIRE, FIRE.replace("power = 24 }", WHITE), 1)
    return {SCENE: scene, THINGS: things}


def begun(skald, game, log, limit):
    (game / "cache/dev.json").unlink(missing_ok=True)
    command = [str(skald), "--game", str(game), "dev", "--headless", "--mute", "--size", "1080x1920"]
    run = subprocess.Popen([*command, "--scene", "klamm"], stdout=log, stderr=log, cwd=game)
    begin = time.time()
    while "Ready." not in Path(log.name).read_text(encoding="utf-8", errors="replace"):
        if run.poll() is not None or time.time() - begin > limit:
            run.kill()
            raise SystemExit(f"The dev mode did not start, see {log.name}")
        time.sleep(0.2)
    return run


def measured(line, game, texts, rounds):
    times = {}
    for name, file, old, new in CHANGES:
        if texts[file].count(old) != 1:
            raise SystemExit(f"{file} has to contain {old.strip()!r} once")
        for _ in range(rounds):
            for text in (texts[file].replace(old, new), texts[file]):
                saved = save(game / file, text)
                time.sleep(0.05)
                line.ask("look", frames=1, **CAM)
                times.setdefault(name, []).append(time.perf_counter() - saved)
    return times


def main():
    p = argparse.ArgumentParser(description="How long a saved file of the demo Klamm takes until it is in the picture")
    p.add_argument("skald", type=Path)
    p.add_argument("game", type=Path, help="a copy of the demo that has been started once. Its files are put back")
    p.add_argument("--rounds", type=int, default=3)
    p.add_argument("--limit", type=int, default=120, help="seconds the start may take")
    a = p.parse_args()
    game = a.game.resolve()
    first = {f: (game / f).read_bytes() for f in (SCENE, THINGS)}
    texts = prepared(game)
    for file, text in texts.items():
        save(game / file, text)
    log_path = game / "cache/reload_times.log"
    log_path.parent.mkdir(exist_ok=True)
    run = None
    try:
        with open(log_path, "w", encoding="utf-8") as log:
            run = begun(a.skald.resolve(), game, log, a.limit)
            line = Line(game)
            line.ask("eval", code=STAGE)
            line.ask("step", seconds=1)
            line.ask("look", frames=8, **CAM)
            times = measured(line, game, texts, a.rounds)
            name, file, old, new = CHANGES[0]
            saved = save(game / file, texts[file].replace(old, new))
            change = line.ask("change")
            compared = time.perf_counter() - saved
            line.ask("quit")
            run.wait(30)
    finally:
        if run and run.poll() is None:
            run.kill()
        for file, was in first.items():
            (game / file).write_bytes(was)
    print("| Change | Median | Fastest | Slowest |\n|---|---|---|---|")
    for name, all_ in times.items():
        print(f"| {name} | {statistics.median(all_):.2f} s | {min(all_):.2f} s | {max(all_):.2f} s |")
    print(f"skald change: {compared:.2f} s, {change.get('changed_percent')} % changed, errors {change['errors']}")
    for text in log_path.read_text(encoding="utf-8", errors="replace").splitlines():
        if "Reloaded" in text or "pictures before and after" in text:
            print(text)


if __name__ == "__main__":
    main()
