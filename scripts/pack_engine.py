"""Packs the engine for people who build games with it: python scripts/pack_engine.py [OUT]

The folder holds the program, shaders with their compiled form, the shader compiler, the program for finished games,
recipes and licences. It needs neither this repository nor Rust, and nothing of a demo game is in it.
Without a graphics card, so it also runs in CI.

OUT         default dist/engine
--zip       also write OUT/skald-<version>-<system>.zip
--no-build  take the two programs of the last run from target/spiel/engine
--draft     for a test: programs of the working profile, quickly built. Folders of this computer are in them"""

import os, platform, re, shutil, subprocess, sys, tomllib, zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from licences import crates

ROOT = Path(__file__).resolve().parent.parent
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
OUT = Path(ARGS[0] if ARGS else ROOT / "dist/engine").resolve()
EXE = ".exe" if os.name == "nt" else ""
DRAFT = "--draft" in sys.argv
PROFILE, TARGET = ("release", ROOT / "target") if DRAFT else ("dist", ROOT / "target/spiel")
READY = TARGET / "engine"
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["workspace"]["package"]["version"]
NAME = f"skald-{VERSION}-{platform.system().lower()}-{platform.machine().lower().replace('amd64', 'x86_64')}"
# The whole compiler for Slang has 200 MB. These files are what it needs to write SPIR-V
SLANG = ["slangc.exe", "slang-compiler.dll", "slang-glslang.dll"]
SLANG_LINUX = ["bin/slangc", "lib/libslang-compiler.so*", "lib/libslang-glslang*.so*"]
LINUX = "" if EXE else """On Linux nobody has run it with a graphics card yet. It needs libvulkan.so.1, libasound.so.2
and libudev.so.1, on Debian and Ubuntu the packages libvulkan1, libasound2 and libudev1. If a program is not allowed to
start, then:
chmod +x skald player/skald-player tools/slang/bin/slangc

"""
MOUSE = """Double click skald.exe to make a game in the editor, without commands. The program is not signed: if Windows
warns, choose "More info", then "Run anyway".

""" if EXE else ""
README = f"""Skald {VERSION}: a game engine for 3D and 2D games of every kind

Leave the files of this folder together.

{MOUSE}For the terminal, add the folder to your PATH, or call the program with its full path.
Then, in any folder where you keep your games:

  skald new mygame
  cd mygame
  skald play        play it
  skald edit        open the editor
  skald dev         change a file and see it in the running game at once
  skald build       make the finished game in dist/

skald docs          the documentation, also in docs/en. Begin with getting-started.md
skald recipe        an example for every feature
skald doctor        what this computer can do

{LINUX}You need a graphics card with Vulkan 1.3, mesh shaders and ray queries, and nothing else: no Rust, no Vulkan SDK.
Skald is under the Apache License 2.0, see LICENSE. The licences of what it contains are in licences/. A game you
build contains a part of it: hand out that folder with your game, or name it in the credits.
"""


def build():
    """The same flags as in crates/skald-cli/src/tools/build/program.rs: no name and no folder of this computer"""
    remap = [f"--remap-path-prefix={Path.home()}=~", f"--remap-path-prefix={ROOT}=skald"]
    env = os.environ | ({} if DRAFT else {"CARGO_ENCODED_RUSTFLAGS": "\x1f".join(remap)})
    READY.mkdir(parents=True, exist_ok=True)
    for name, features in (("skald", []), ("skald-player", ["--no-default-features"])):
        call = ["cargo", "build", "--locked", "--profile", PROFILE, "-p", "skald-cli", "--target-dir", str(TARGET)]
        subprocess.run(call + features, cwd=ROOT, env=env, check=True)
        shutil.copy2(TARGET / PROFILE / f"skald{EXE}", READY / (name + EXE))
    (READY / "COMMIT.txt").write_text(commit(), "utf8")


def commit():
    ask = lambda *a: subprocess.run(["git", *a], cwd=ROOT, check=True, capture_output=True, text=True).stdout.strip()
    changed = ask("status", "--porcelain", "--untracked-files=no", "--", "crates", "shaders", "assets", "Cargo.lock")
    return f"Skald {VERSION}, commit {ask('rev-parse', 'HEAD')}{', with changes after it' if changed else ''}\n"


def put(source, to):
    to.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, to)


def tracked(folder):
    """Only what is in the repository: beside it lie large and generated files"""
    r = subprocess.run(["git", "ls-files", "-z", folder], cwd=ROOT, check=True, capture_output=True)
    return [ROOT / f for f in r.stdout.decode().split("\0") if f]


def slang(to):
    own = ROOT / "tools/slang"
    if not (own / f"bin/slangc{EXE}").is_file():
        sys.exit("slangc is missing. Set it up once with scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux)")
    files = [own / "bin" / f for f in SLANG] if EXE else [f for p in SLANG_LINUX for f in own.glob(p)]
    for f in files:
        put(f, to / "tools/slang" / f.relative_to(own))
    # Apache 2.0 with the LLVM exception: it may be handed on together with these texts
    put(own / "LICENSE", to / "licences/slang/LICENSE")
    for d in ("LICENSES", "third-party-notices"):
        shutil.copytree(own / d, to / "licences/slang" / d)


def recipes(to):
    home = tomllib.loads((ROOT / "skald.toml").read_text("utf8"))["recipes"]
    for f in tracked(home):
        if f.suffix in (".toml", ".luau", ".talk", ".slang"):
            put(f, to / "recipes" / f.relative_to(ROOT / home))


def licences(to):
    put(ROOT / "LICENSE", to / "LICENSE")
    for f in tracked("docs/licences") + list((ROOT / "crates/skald-editor/assets").glob("*OFL.txt")):
        put(f, to / "licences" / f.name)
    (to / "licences/crates.txt").write_text(crates(ROOT), "utf8", newline="\n")


def personal(folder):
    """Folders of this computer in one of the files, also in UTF-16"""
    home, user = str(Path.home()), Path.home().name
    ways = {str(ROOT), home, f"Users\\{user}", f"home/{user}"}
    ways |= {w.replace("\\", "/") for w in ways} | {w.replace("\\", "\\\\") for w in ways}
    find = re.compile(b"|".join(re.escape(w.encode(c)) for w in ways for c in ("utf8", "utf-16-le")), re.I)
    return [f"{f.relative_to(folder)}: {m[0]!r}" for f in folder.rglob("*") if f.is_file()
            for m in [find.search(f.read_bytes())] if m]  # fmt: skip


def archive(folder):
    p = OUT / f"{NAME}.zip"
    with zipfile.ZipFile(p, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for f in sorted(f for f in folder.rglob("*") if f.is_file()):
            # Fixed date: the same files give the same archive
            i = zipfile.ZipInfo(f"{NAME}/{f.relative_to(folder).as_posix()}", (2026, 1, 1, 0, 0, 0))
            i.compress_type, i.external_attr = zipfile.ZIP_DEFLATED, (f.stat().st_mode & 0o777) << 16
            z.writestr(i, f.read_bytes())
    print(f"{p}: {p.stat().st_size / 1e6:.0f} MB")


def main():
    if platform.system() not in ("Windows", "Linux"):
        sys.exit(f"The engine can not be packed on {platform.system()}, only on Windows and Linux.")
    if "--no-build" not in sys.argv:
        build()
    new, to = OUT / f"{NAME}.new", OUT / NAME
    shutil.rmtree(new, ignore_errors=True)
    put(READY / f"skald{EXE}", new / f"skald{EXE}")
    put(READY / f"skald-player{EXE}", new / f"player/skald-player{EXE}")
    for f in tracked("shaders"):
        put(f, new / "shaders" / f.name)
    for f in ("font.json", "font.png", "blue.png", "fire.vol"):
        put(ROOT / "assets" / f, new / "assets" / f)
    for f in tracked("docs/en"):
        put(f, new / "docs/en" / f.name)
    put(ROOT / "scripts/font.py", new / "scripts/font.py")
    put(ROOT / "examples.toml", new / "examples.toml")
    put(READY / "COMMIT.txt", new / "COMMIT.txt")
    (new / "README.txt").write_text(README, "utf8")
    slang(new)
    recipes(new)
    licences(new)
    # The packed engine compiles its own shaders: that also shows that its compiler works
    env = {k: v for k, v in os.environ.items() if not k.startswith("SKALD_")}
    subprocess.run([new / f"skald{EXE}", "shaders", new / "spirv"], cwd=new, env=env, check=True)
    # slangc puts a prepared module beside itself, with the path of this folder in it. It makes a new one where it runs
    (new / "tools/slang/bin/slang-glsl-module.bin").unlink(missing_ok=True)
    if bad := [] if DRAFT else personal(new):
        sys.exit("These files name folders of this computer:\n" + "\n".join(bad))
    shutil.rmtree(to, ignore_errors=True)
    new.rename(to)
    files = [f for f in to.rglob("*") if f.is_file()]
    print(f"{to}: {len(files)} files, {sum(f.stat().st_size for f in files) / 1e6:.0f} MB")
    if "--zip" in sys.argv:
        archive(to)


main()
