import json, os, pathlib, shutil, subprocess, sys, time

skald = str(pathlib.Path(sys.argv[1]).resolve())
here = pathlib.Path(__file__).resolve().parent
top = pathlib.Path(sys.argv[2]).resolve()
out = here.parent / "trial-out"
shutil.rmtree(top, ignore_errors=True)
shutil.rmtree(out, ignore_errors=True)
top.mkdir(parents=True)
shutil.copytree(here / "steps", out / "steps")
env = dict(os.environ, SKALD_HOME=str(here.parent), APPDATA=str(top / "user"), XDG_CONFIG_HOME=str(top / "user"))
subprocess.run([skald, "new", "court", "--kind", "empty"], cwd=top, env=env, check=True)
subprocess.run([skald, "edit", "--help"], cwd=top, env=env)
for file in sorted((out / "steps").glob("*.json")):
    began = time.time()
    first = file.name[:2] in ("00", "99")
    words = [skald, "edit", "--no-gpu", "--accept", "--size", "1366x768", "--script", str(file)]
    p = subprocess.run(words + ["--projects"] * first, cwd=top if first else top / "court", env=env, capture_output=True, text=True, timeout=400)
    good = "good" if p.returncode == 0 else "BAD"
    print(f"{file.stem}: {good} in {time.time() - began:.1f} s", flush=True)
    (out / f"{file.stem}.txt").write_text(p.stdout + "\n----\n" + p.stderr, encoding="utf-8")
    if p.returncode:
        print("\n".join(p.stderr.splitlines()[-6:]), flush=True)
    if not first: shutil.copytree(top / "court", out / "court" / file.stem, dirs_exist_ok=True, ignore=shutil.ignore_patterns("cache", "models", "textures", "dist"))
