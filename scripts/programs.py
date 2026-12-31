import hashlib, json, os, platform, shutil, subprocess, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXE = ".exe" if os.name == "nt" else ""
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["workspace"]["package"]["version"]
ARCH = {"amd64": "x86_64", "arm64": "aarch64"}.get(platform.machine().lower(), platform.machine().lower())
SYSTEM = f"{platform.system().lower()}-{ARCH}"
SERVER = f"skald-server-{SYSTEM}{EXE}"
TRY = f"skald-try{EXE}"
MADE = {
    "skald": ("skald", ["skald-cli"], f"skald{EXE}"),
    "player": ("skald", ["skald-cli", "--no-default-features"], f"skald-player{EXE}"),
    "server": ("skald-server", ["skald-server"], SERVER),
    "try": ("examples/skald-try", ["skald-gpu", "--example", "skald-try"], TRY),
}
CHANGED = ", with changes after it"


def commit():
    ask = lambda *a: subprocess.run(["git", *a], cwd=ROOT, check=True, capture_output=True, text=True).stdout.strip()
    changed = ask("status", "--porcelain", "--untracked-files=no", "--", "crates", "shaders", "assets", "Cargo.lock")
    return f"Skald {VERSION}, commit {ask('rev-parse', 'HEAD')}{CHANGED if changed else ''}"


def belongs(draft=False):
    nightly = bool(os.environ.get("SKALD_NIGHTLY"))
    return {"commit": commit(), "profile": "fast" if draft else "dist", "nightly": nightly}


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def build(parts, out, draft=False):
    profile, target = ("fast", ROOT / "target") if draft else ("dist", ROOT / "target/spiel")
    remap = [f"--remap-path-prefix={Path.home()}=~", f"--remap-path-prefix={ROOT}=skald"]
    static = ["-Ctarget-feature=+crt-static"] if EXE else []
    own = {"RUSTFLAGS": " ".join([os.environ.get("RUSTFLAGS", ""), *static]).strip()}
    env = os.environ | (own if draft else {"CARGO_ENCODED_RUSTFLAGS": "\x1f".join(remap + static)})
    out.mkdir(parents=True, exist_ok=True)
    files = {}
    for made, crate, name in (MADE[p] for p in parts):
        call = ["cargo", "build", "--locked", "--profile", profile, "--target-dir", str(target), "-p", *crate]
        subprocess.run(call, cwd=ROOT, env=env, check=True)
        shutil.copy2(target / profile / (made + EXE), out / name)
        files[name] = digest(out / name)
    record = {"system": SYSTEM, **belongs(draft), "files": files}
    text = json.dumps(record, indent=1) + "\n"
    (out / f"programs-{SYSTEM}-{'-'.join(parts)}.json").write_text(text, "utf8", newline="\n")


def checked(folder, wanted):
    found, seen = {}, set()
    for paper in sorted(folder.rglob("programs-*.json")):
        record = json.loads(paper.read_text("utf8"))
        for key, value in wanted.items():
            if record[key] != value:
                other = f"{paper.name}: {key} is '{record[key]}', but '{value}' is packed"
                sys.exit(f"{other}. Build these programs again.")
        seen.add(paper)
        for name, sum in record["files"].items():
            file, key = paper.parent / name, (record["system"], name)
            if not file.is_file() or digest(file) != sum:
                sys.exit(f"{file} is not the program that {paper.name} names. Build it again.")
            if key in found:
                sys.exit(f"{name} for {record['system']} is there twice. Leave one of them away.")
            found[key] = file
            seen.add(file)
    if strange := sorted(f.name for f in folder.rglob("*") if f.is_file() and f not in seen):
        sys.exit(f"No list of programs names these files: {', '.join(strange)}. Take them out of {folder}.")
    return found


def take(folder, ready, wanted=None):
    wanted = wanted or belongs()
    if wanted["commit"].endswith(CHANGED):
        sys.exit("The files of the engine were changed after the commit. Leave --programs away, or commit first.")
    found = checked(folder, wanted)
    if missing := [name for _, _, name in MADE.values() if (SYSTEM, name) not in found]:
        sys.exit(f"These programs for {SYSTEM} are missing in {folder}: {', '.join(missing)}")
    ready.mkdir(parents=True, exist_ok=True)
    for _, _, name in MADE.values():
        shutil.copy2(found[SYSTEM, name], ready / name)
        (ready / name).chmod(0o755)
        print(f"{digest(ready / name)}  {name}, {wanted['commit']}")
    servers = [f for (system, name), f in found.items() if system != SYSTEM and name.startswith("skald-server-")]
    for file in servers:
        file.chmod(0o755)
        print(f"{digest(file)}  {file.name}, {wanted['commit']}")
    return servers


if __name__ == "__main__":
    out, *parts = sys.argv[1:] or [""]
    if not parts or set(parts) - set(MADE):
        sys.exit(f"Usage: python scripts/programs.py OUT PROGRAM …, with these programs: {', '.join(MADE)}")
    build(parts, Path(out).resolve())
