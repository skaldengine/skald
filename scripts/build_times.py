"""Misst, was ein Bau kostet: Zeit, Rechenzeit und Speicher je Crate, die langsamsten zuerst.

python scripts/build_times.py                 baut, was gerade zu bauen ist
python scripts/build_times.py core render     ändert dort je eine Zeile, baut, nimmt sie wieder zurück
python scripts/build_times.py --sizes         nur die Größe der Crates, ohne zu bauen
Alles hinter -- geht an cargo. Mit --env NAME=WERT lässt sich ein anderes Profil versuchen.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOST_LINES = 25_000
# Mitten in einer Funktion, die jeder Bau braucht: so ändert man Code wirklich
EDITS = {
    "core": ("crates/skald-core/src/tick/mod.rs", "        self.weather_step();\n"),
    "render": ("crates/skald-render/src/frame/mod.rs", "        self.fog.fit(gpu, r.quality.fog, n, live)?;\n"),
    "cli": ("crates/skald-cli/src/main.rs", "    logger::start();\n"),
}


def lines_of(crate):
    return sum(len(f.read_text(encoding="utf-8").splitlines()) for f in (crate / "src").rglob("*.rs"))


def sizes():
    """Warnt, wenn ein Crate zu groß wird: rustc übersetzt es am Stück."""
    found = sorted(((lines_of(c), c.name) for c in (ROOT / "crates").iterdir() if c.is_dir()), reverse=True)
    for n, name in found:
        note = f"  over {MOST_LINES}. Move a topic into a crate of its own." if n > MOST_LINES else ""
        print(f"{n:7} lines  {name}{note}")
    return all(n <= MOST_LINES for n, _ in found)


class Watch(threading.Thread):
    """Schaut den Übersetzern beim Rechnen zu, der höchste Speicher kommt von Windows selbst."""

    def __init__(self, pid):
        super().__init__(daemon=True)
        self.pid, self.seen, self.peak = pid, {}, 0

    def run(self):
        import psutil

        names = {}
        while True:
            try:
                children = psutil.Process(self.pid).children(recursive=True)
            except psutil.NoSuchProcess:
                return
            except (psutil.Error, OSError):  # Windows ist der Speicher knapp
                time.sleep(1)
                continue
            now = 0
            for p in children:
                try:
                    if names.get(p.pid, "rustc") == "rustc":
                        a = p.cmdline()
                        kind = p.name().removesuffix(".exe")
                        names[p.pid] = a[a.index("--crate-name") + 1] if "--crate-name" in a else kind
                    m, c = p.memory_info(), p.cpu_times()
                except (psutil.Error, OSError):
                    continue
                now += getattr(m, "private", m.rss)
                self.seen[p.pid] = (names[p.pid], c.user + c.system, getattr(m, "peak_pagefile", m.rss))
            self.peak = max(self.peak, now)
            time.sleep(0.15)


def build(args, env):
    t = time.time()
    p = subprocess.Popen(["cargo", "build", "--release", "--timings", *args], cwd=ROOT, env=env, stderr=subprocess.PIPE)
    w = Watch(p.pid)
    w.start()
    err = p.stderr.read().decode("utf-8", "replace")
    if p.wait():
        sys.exit(err)
    wall = time.time() - t
    page = Path(re.search(r"Timing report saved to (.+)", err)[1].strip())
    if not page.is_absolute():
        page = ROOT / page
    units = json.loads(re.search(r"const UNIT_DATA = (\[.*?\]);\n", page.read_text(encoding="utf-8"), re.S)[1])
    cpu, mem = {}, {}
    for name, c, m in w.seen.values():
        cpu[name], mem[name] = cpu.get(name, 0) + c, max(mem.get(name, 0), m)
    print(f"  {wall:.1f} s, {sum(cpu.values()):.0f} s of CPU, at most {w.peak / 1e9:.1f} GB at once")
    for u in sorted(units, key=lambda u: -u["duration"])[:10]:
        name = u["target"].strip().split(" ")[0] or u["name"]
        key = "skald" if u["name"] == "skald-cli" else u["name"].replace("-", "_")
        front = next((s[1]["end"] for s in u.get("sections") or [] if s[0] == "frontend"), 0)
        note = f", of it {front:.1f} s front end" if front else ""
        print(
            f"  {u['duration']:6.1f} s  {u['name']} {name if name != 'lib' else ''}"
            f"  {cpu.get(key, 0):.0f} s CPU, {mem.get(key, 0) / 1e9:.2f} GB{note}"
        )


def main():
    a = argparse.ArgumentParser(description="What a build costs: time, CPU time and memory of each crate.")
    a.add_argument("edit", nargs="*", help=f"change a line there first: {', '.join(EDITS)}")
    a.add_argument("--sizes", action="store_true", help="only count the lines of each crate")
    a.add_argument("--env", action="append", default=[], help="NAME=VALUE for cargo")
    own, cargo = sys.argv[1:], []
    if "--" in own:
        own, cargo = own[: own.index("--")], own[own.index("--") + 1 :]
    a = a.parse_args(own)
    if a.sizes:
        sys.exit(not sizes())
    env = os.environ | dict(e.split("=", 1) for e in a.env)
    if not a.edit:
        build(cargo, env)
    for name in a.edit:
        path, at = EDITS[name]
        path = ROOT / path
        before = path.read_bytes()
        text = before.decode("utf-8").replace("\r\n", "\n")
        assert text.count(at) == 1, f"{path} does not contain the line to change exactly once."
        number = time.time_ns() % 1_000_000_007
        text = text.replace(at, f"{at}    std::hint::black_box({number}u64);\n")
        path.write_text(text, encoding="utf-8", newline="\n")
        print(f"One line in {name}:", flush=True)
        try:
            build(cargo, env)
        finally:
            path.write_bytes(before)
    sizes()


main()
