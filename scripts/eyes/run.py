"""Misst, was die sehenden Befehle einem Agenten bringen: zwanzig feste Aufgaben, jede einmal mit und einmal ohne sie.

python scripts/eyes/run.py list
python scripts/eyes/run.py prepare place_on [--without]   legt games/eyes an und druckt den Auftrag
python scripts/eyes/run.py check place_on                 prüft das Ergebnis, Ausgang 1 = nicht gelöst
python scripts/eyes/run.py verify [--only place_on]       ohne Agent: Ist jede Aufgabe erst falsch und dann lösbar?
python scripts/eyes/run.py run --agent "claude -p --output-format json" [--only place_on,light_gate]
python scripts/eyes/run.py report

`run` gibt den Auftrag auf der Standardeingabe weiter und erwartet am Ende JSON mit `usage` (input_tokens,
output_tokens, cache_…). Andere Agenten brauchen dafür ein kleines Skript darum herum.
Ergebnisse: cache/eyes/results.jsonl"""

import argparse, json, os, shlex, shutil, subprocess, sys, time, tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(ROOT, "games", "eyes")
OUT = os.path.join(ROOT, "cache", "eyes")
SKALD = os.environ.get("SKALD", os.path.join(ROOT, "target", "release", "skald"))
NEW = "describe, inspect, place, recipe, strip --auto"
HELP = """
local function near2(n, x, z, d)
    local e = world:find(n)
    return e and vector.magnitude(flat(e.pos) - v3(x, 0, z)) < d
end
local function near(a, b, d) local e = world:find(b) return e and near2(a, e.pos.x, e.pos.z, d) end
"""


def tasks():
    with open(os.path.join(HERE, "tasks.toml"), "rb") as f:
        return {t["id"]: t for t in tomllib.load(f)["task"]}


def swap(path, pairs, add=""):
    with open(path, encoding="utf8") as f:
        text = f.read()
    for a, b in pairs:
        if text.count(a) != 1:
            sys.exit(f"tasks.toml: {a!r} must occur exactly once in {path}")
        text = text.replace(a, b)
    with open(path, "w", encoding="utf8", newline="\n") as f:
        f.write(text + ("\n" + add if add else ""))


def prepare(t, blind):
    """Frische Kopie der Laborwelt, nur mit der Szene `start`"""
    if os.path.exists(GAME):
        shutil.rmtree(GAME)
    lab = os.path.join(ROOT, "games", "labor")
    keep = shutil.ignore_patterns("augen_*", "pictures")
    for d in ("models", "textures", "characters", "anims"):
        shutil.copytree(os.path.join(lab, d), os.path.join(GAME, d), ignore=keep)
    for d in ("scenes/start.toml", "scripts/start.luau", "materials.toml", "game.toml", "terrain.hgt", "pictures.toml"):
        os.makedirs(os.path.dirname(os.path.join(GAME, d)), exist_ok=True)
        shutil.copy(os.path.join(lab, d), os.path.join(GAME, d))
    with open(os.path.join(GAME, "pictures.toml"), encoding="utf8") as f:
        views = [v for v in f.read().split("[[picture]]")[1:] if 'scene = "start"' in v]
    with open(os.path.join(GAME, "pictures.toml"), "w", encoding="utf8") as f:
        f.write("".join("[[picture]]" + v for v in views))
    if t.get("compare"):
        # Vergleichsbilder vom heilen Zustand
        subprocess.run([SKALD, "--game", "eyes", "compare", "--accept"], cwd=ROOT, check=True, capture_output=True)
    swap(os.path.join(GAME, "scenes/start.toml"), t.get("break", []), t.get("add", ""))
    swap(os.path.join(GAME, "materials.toml"), t.get("break_materials", []))
    rule = f"These commands may help: {NEW}. See `skald docs seeing`."
    if blind:
        rule = f"Do not use these commands: {NEW}."
    return (
        f"{t['prompt']}\n\nThe game is games/eyes, the scene is scenes/start.toml. Read AGENTS.md first. "
        f"Run every command as `{SKALD} --game eyes …` and start `dev --headless --mute` yourself. "
        f"Change only files in games/eyes. {rule} "
        "End the dev mode with `skald quit` when you are done.\n"
    )


def raw(*args):
    call = [SKALD, "--game", "eyes", *args]
    return subprocess.run(call, cwd=ROOT, capture_output=True, text=True, encoding="utf8")


def skald(*args):
    r = raw(*args)
    if r.returncode:
        raise RuntimeError(r.stdout + r.stderr)
    return json.loads(r.stdout)


def problems(t, first=()):
    """Was noch nicht stimmt. Leer = gelöst. `first`: Befehl, der vorher noch läuft"""
    out = []
    if t.get("compare"):
        r = raw("compare")
        return [r.stdout] if r.returncode else []
    dev = subprocess.Popen(
        [SKALD, "--game", "eyes", "dev", "--headless", "--mute"],
        cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    try:
        for _ in range(180):
            time.sleep(1)
            if subprocess.run([SKALD, "state"], cwd=ROOT, capture_output=True).returncode == 0:
                break
        if first:
            skald(*first)
            skald("change")
        skald("step", "--frames", "5")
        if skald("eval", HELP + t["check"]).get("result") not in ("true", True):
            out.append("the check in Luau is false")
        for v in t.get("clean", []):
            kind, thing = v.split(":")
            view = t.get("view", ["--at", thing])
            found = skald("inspect", "--only", kind, "--most", "99", *view)["findings"]
            out += [f["what"] for f in found if f.get("id") == thing]
        if "bright" in t:
            thing, side, least, most = t["bright"]
            v = seen(thing, side).get("brightness", 0)
            if not least <= v <= most:
                out.append(f"{thing} has brightness {v}, expected {least} to {most}")
        if "contrast" in t:
            row = seen(t["contrast"][0], None)
            if (row.get("contrast") or 0) < t["contrast"][1]:
                out.append(f"{t['contrast'][0]} has contrast {row.get('contrast')}")
        for thing in t.get("sunny", []):
            if seen(thing, None).get("sun") not in ("full", "partly"):
                out.append(f"{thing} is not in the sun")
    except RuntimeError as e:
        out.append(str(e))
    finally:
        subprocess.run([SKALD, "quit"], cwd=ROOT, capture_output=True)
        dev.wait(60)
    return out


def seen(thing, side):
    """Zeile von `describe` zu einem Ding: von einer Seite oder, ohne Seite, aus der Kamera des Spiels"""
    view = ["--at", thing, "--side", side] if side else []
    rows = skald("describe", "--only", "visible", "--full", "--budget", "9000", *view)["visible"]
    return next((r for r in rows if r["id"] == thing), {})


def run(agent, only):
    os.makedirs(OUT, exist_ok=True)
    for t in tasks().values():
        if only and t["id"] not in only:
            continue
        for blind in (False, True):
            text = prepare(t, blind)
            begin = time.time()
            r = subprocess.run(
                shlex.split(agent), cwd=ROOT, input=text, capture_output=True, text=True, encoding="utf8"
            )
            subprocess.run([SKALD, "quit"], cwd=ROOT, capture_output=True)
            try:
                usage = json.loads(r.stdout[r.stdout.index("{") :]).get("usage", {})
            except ValueError:
                usage = {}
            bad = problems(t)
            row = dict(
                id=t["id"], kind=t["kind"], new=not blind, solved=not bad, problems=bad,
                seconds=round(time.time() - begin),
                tokens=sum(v for k, v in usage.items() if k.endswith("tokens") and isinstance(v, int)),
            )
            with open(os.path.join(OUT, "results.jsonl"), "a", encoding="utf8") as f:
                f.write(json.dumps(row) + "\n")
            print(json.dumps(row), flush=True)
    report()


def verify(only):
    """Prüft die Aufgaben selbst: vorher nicht gelöst, mit der Musterlösung gelöst"""
    bad = 0
    for t in tasks().values():
        if only and t["id"] not in only:
            continue
        prepare(t, False)
        before = problems(t)
        if not t.get("solve"):
            prepare({k: v for k, v in t.items() if k not in ("break", "break_materials", "add")}, False)
        after = problems(t, t.get("solve", ()))
        ok = bool(before) and not after
        bad += not ok
        print("ok   " if ok else "WRONG", t["id"], "" if ok else f"before {before}, solved {after}", flush=True)
    sys.exit(bool(bad))


def report():
    with open(os.path.join(OUT, "results.jsonl"), encoding="utf8") as f:
        rows = [json.loads(l) for l in f]
    print(f"{'':10}{'with':>22}{'without':>22}")
    for kind in ("place", "light", "repair", None):
        cells = ""
        for new in (True, False):
            part = [r for r in rows if r["new"] == new and kind in (None, r["kind"])]
            good, mean = sum(r["solved"] for r in part), sum(r["tokens"] for r in part) / max(len(part), 1)
            cells += f"{good:>5}/{len(part)} {mean:>10.0f} tok"
        print(f"{kind or 'all':10}{cells}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("what", choices=["list", "prepare", "check", "run", "verify", "report"])
    p.add_argument("id", nargs="?")
    p.add_argument("--without", action="store_true")
    p.add_argument("--agent")
    p.add_argument("--only", default="")
    a = p.parse_args()
    if a.what == "list":
        for t in tasks().values():
            print(f"{t['id']:18}{t['kind']:8}{t['prompt']}")
    elif a.what == "prepare":
        print(prepare(tasks()[a.id], a.without))
    elif a.what == "check":
        bad = problems(tasks()[a.id])
        print("\n".join(bad) or "solved")
        sys.exit(bool(bad))
    elif a.what == "report":
        report()
    elif a.what == "verify":
        verify(set(filter(None, a.only.split(","))))
    else:
        run(a.agent or sys.exit("run needs --agent"), set(filter(None, a.only.split(","))))


main()
