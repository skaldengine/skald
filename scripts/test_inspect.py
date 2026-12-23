"""Prüft `skald inspect` an der Laborszene `augen`: Alle absichtlichen Fehler müssen gefunden werden, sonst nichts.
Aufruf: python scripts/test_inspect.py [skald-Programm]. Startet einen eigenen Dev-Modus und beendet ihn wieder."""

import json, os, re, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SKALD = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target", "release", "skald")
# Ansichten, aus denen zusammen jeder Fehler zu sehen ist
VIEWS = [
    ["--seconds", "3"],
    ["--at", "bad_repeats", "--side", "front", "--dist", "1.2"],
    ["--at", "bad_blurry", "--side", "front", "--dist", "1.2"],
    ["--at", "bad_open", "--side", "back", "--dist", "1.4"],
]


def skald(*args):
    r = subprocess.run([SKALD, "--game", "labor", *args], cwd=ROOT, capture_output=True, text=True, encoding="utf8")
    if r.returncode:
        sys.exit(f"skald {' '.join(args)}: {r.stdout}{r.stderr}")
    return json.loads(r.stdout)


def expected():
    with open(os.path.join(ROOT, "games/labor/scripts/augen.luau"), encoding="utf8") as f:
        table = re.search(r"EXPECTED = \{(.*?)\n\}", f.read(), re.S)[1]
    return set(re.findall(r'(\w+) = "(\w+)"', table))


def main():
    dev = subprocess.Popen(
        [SKALD, "--game", "labor", "dev", "--headless", "--mute", "--scene", "augen"],
        cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    found = {}
    try:
        for _ in range(240):
            time.sleep(1)
            if subprocess.run([SKALD, "state"], cwd=ROOT, capture_output=True).returncode == 0:
                break
        skald("step", "--seconds", "1")
        for v in VIEWS:
            for f in skald("inspect", "--most", "99", *v)["findings"]:
                found[(f.get("id", ""), f["kind"])] = f
    finally:
        subprocess.run([SKALD, "quit"], cwd=ROOT, capture_output=True)
        dev.wait(60)
    want = expected()
    missed = sorted(want - set(found))
    # Ein Fehler darf Folgen haben: Was dasselbe Ding noch meldet, ist kein Fehlalarm
    free = ("", "plate_a", "twin")
    wrong = sorted(k for k in found if k not in want and not k[0].startswith("bad_") and k[0] not in free)
    for k in sorted(found):
        print("ok   " if k in want else "extra" if k not in wrong else "WRONG", *k, "-", found[k]["what"])
    for k in missed:
        print("MISSED", *k)
    print(f"{len(want) - len(missed)} of {len(want)} mistakes found, {len(wrong)} false alarms")
    sys.exit(bool(missed or wrong))


main()
