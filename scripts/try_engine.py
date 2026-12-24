"""Shows that a packed engine needs nothing else: python scripts/try_engine.py FOLDER_OR_ARCHIVE [--no-gpu] [--keep]

Unpacks or copies the engine into a fresh temporary folder, with a space in its name and outside this repository. Then a
game is created, checked, played by its bots, photographed, opened in the editor, built and started, without cargo,
Python or this repository on the PATH. Prints every command with its answer. Exit code 1 as soon as one of them fails.

--no-gpu  leave out what needs a graphics card
--keep    leave the temporary folder where it is"""

import json, os, shutil, subprocess, sys, tarfile, tempfile, time, zipfile
from pathlib import Path

SOURCE = Path(sys.argv[1]).resolve()
EXE = ".exe" if os.name == "nt" else ""
ROOT = Path(__file__).resolve().parent.parent


def clean():
    """An environment in which nothing of a developer is left"""
    if os.name == "nt":
        windows = Path(os.environ["SYSTEMROOT"])
        path = [windows / "System32", windows]
    else:
        path = ["/usr/bin", "/bin"]
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith(("SKALD", "CARGO", "RUST", "VULKAN", "VK_"))}
    env = {k: v for k, v in env.items() if k.upper() != "PATH"} | {"PATH": os.pathsep.join(map(str, path))}
    if shutil.which("cargo", path=env["PATH"]):
        sys.exit("cargo is still on the PATH, this would prove nothing")
    return env


def run(program, *a, at, env, limit=1800):
    t = time.monotonic()
    print(f"\n[{at.name}]$ {Path(program).name} {' '.join(map(str, a))}", flush=True)
    r = subprocess.run([program, *map(str, a)], cwd=at, env=env, capture_output=True, timeout=limit)
    text = (r.stdout + r.stderr).decode("utf8", "replace").strip()
    print(text[-3000:], f"\n-> exit code {r.returncode}, {time.monotonic() - t:.0f} s", flush=True)
    if r.returncode:
        sys.exit(f"{a[0] if a else program} failed")
    return text


def play(game, env):
    """A finished game has no end of its own. It is well when it still runs after ten seconds"""
    print(f"\n[{game.parent.name}]$ {game.name} --window --mute", flush=True)
    p = subprocess.Popen([game, "--window", "--mute"], cwd=game.parent, env=env)
    try:
        code = p.wait(10)
        sys.exit(f"The game ended by itself with exit code {code}")
    except subprocess.TimeoutExpired:
        print("-> runs for 10 s, stopped", flush=True)
    finally:
        p.kill()
        p.wait()


def properties(game, env):
    """What Explorer shows about a finished game"""
    ask = "(Get-Item -LiteralPath $env:GAME).VersionInfo | Format-List FileDescription, FileVersion, FileVersionRaw"
    shell = Path(env["SYSTEMROOT"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
    text = run(shell, "-NoProfile", "-Command", ask, at=game.parent, env=env | {"GAME": str(game)})
    if "1.2.3-beta" not in text or "1.2.3.0" not in text:
        sys.exit("The version of the game is not in its properties")


def server(work, env, skald, others):
    """A server needs no graphics card at all, neither to build it nor to run it"""
    run(skald, "new", "arena", "--kind", "arena", at=work, env=env)
    game = work / "arena"
    for system in ["here", *others]:
        run(skald, "build", "--server", system, "--out", f"dist/{system}", at=game, env=env)
        run(skald, "pack", "check", f"dist/{system}", at=game, env=env)
    (program,) = [p for p in (game / "dist/here").iterdir() if p.name == "server" or p.suffix == ".exe"]
    run(program, "--version", at=game, env=env)
    text = run(program, "--local", "--port", 17461, "--world", "world", "--seconds", 4, at=game, env=env)
    if '"open"' not in text or not (game / "world/world.save").is_file():
        sys.exit("The server did not open, or did not keep its world")


# A thing is selected, F1 explains it in the manual, and a change is made and taken back. Nothing in the library is
# called lift. A second click on that name would hit the field in the inspector
EDITOR = [
    {"settle": 180}, {"click": "lift"}, {"key": "F1"}, {"wait": 30}, {"see": "Scene and data formats"},
    {"key": "Delete"}, {"wait": 10}, {"eval": {"code": "return world:find('lift') == nil", "is": True}},
    {"key": "Ctrl+Z"}, {"wait": 10}, {"eval": {"code": "return world:find('lift') ~= nil", "is": True}}, {"settle": 60},
]


def main():
    base = Path(tempfile.mkdtemp(prefix="skald try "))
    if base.is_relative_to(ROOT):
        sys.exit(f"{base} is inside the repository, this would prove nothing. Set TMP to another folder.")
    try:
        if SOURCE.is_dir():
            shutil.copytree(SOURCE, base / "engine")
        elif SOURCE.name.endswith(".tar.gz"):
            with tarfile.open(SOURCE) as t:
                t.extractall(base / "engine", filter="data")
        else:
            with zipfile.ZipFile(SOURCE) as z:
                for i in z.infolist():
                    # Python does not set by itself what may be run
                    p = Path(z.extract(i, base / "engine"))
                    if mode := i.external_attr >> 16 & 0o777:
                        p.chmod(mode)
        (home,) = [p.parent for p in base.glob("engine/**/shaders/common.slang")]
        skald, env, work = home.parent / f"skald{EXE}", clean(), base / "my games"
        work.mkdir()
        # Saved games and the report of a finished game stay out of the folders of the user
        env |= {"APPDATA": str(base / "user"), "XDG_DATA_HOME": str(base / "user")}
        before = {p: p.stat().st_mtime_ns for p in home.parent.rglob("*") if p.is_file()}
        go = lambda *a, at=work / "probe": run(skald, *a, at=at, env=env)
        go("--version", at=work)
        go("recipe", "animation", at=work)
        go("new", "probe", at=work)
        info = work / "probe/game.toml"
        info.write_text('version = "1.2.3-beta"\n' + info.read_text("utf8"), "utf8")
        go("check")
        go("test")
        known = {"skald-server-linux-x86_64": "linux", "skald-server-linux-aarch64": "linux-arm"}
        server(work, env, skald, [n for f, n in known.items() if (home.parent / "player" / f).is_file()])
        if "--no-gpu" not in sys.argv:
            go("shot", "-o", "cache/probe.png")
            (work / "probe/cache/steps.json").write_text(json.dumps(EDITOR), "utf8")
            go("edit", "--script", "cache/steps.json", "--shot", "cache/editor.png")
            # Mit Figuren und einem Wegenetz, das beim Bauen entsteht
            go("build", at=work / "arena")
            go("build")
            (dist,) = (work / "probe/dist").iterdir()
            go("pack", "check", dist)
            (game,) = [p for p in dist.iterdir() if p.suffix == EXE and p.name != "skald.pack"]
            run(game, "--report", at=dist, env=env)
            if os.name == "nt":
                properties(game, env)
            play(game, env)
        after = {p: p.stat().st_mtime_ns for p in home.parent.rglob("*") if p.is_file()}
        # The shader compiler keeps its own module beside itself and renews it once after unpacking
        for all in (before, after):
            [all.pop(p) for p in list(all) if p.name == "slang-glsl-module.bin"]
        if before != after:
            sys.exit(f"The engine wrote into its own folder: {[p.name for p in after if before.get(p) != after[p]]}")
        print(f"\nEverything worked in {base}, and nothing in the folder of the engine changed.")
    finally:
        if "--keep" not in sys.argv:
            shutil.rmtree(base, ignore_errors=True)


main()
