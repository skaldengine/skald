"""Which crates of a running game compile for a browser? python3 tests/web/crates.py"""

import json, os, subprocess
from pathlib import Path

CRATES = ("work packages files 2d blocks body drive nav land sim net asset sound scene ui render gpu core").split()
SHOWN = 4


def check(name):
    plain = ["--no-default-features"] if name == "sound" else []
    call = ["cargo", "check", *plain, "--locked", "--lib", "--keep-going", "--message-format=json", "-p", f"skald-{name}"]
    env = os.environ | {"LUAU_CXXFLAGS": os.environ.get("WEB_LUAU_CXXFLAGS", "")}
    r = subprocess.run([*call, "--target", "wasm32-unknown-unknown"], capture_output=True, text=True, env=env)
    errors = {}
    for line in filter(lambda l: l.startswith("{"), r.stdout.splitlines()):
        m = json.loads(line)
        if m["reason"] == "compiler-message" and m["message"]["level"] == "error" and m["message"]["spans"]:
            at = next((s for s in m["message"]["spans"] if s["is_primary"]), m["message"]["spans"][0])
            text = f"{Path(at['file_name']).name}:{at['line_start']} {m['message']['message']}"
            errors.setdefault(m["target"]["name"], []).append(text)
    lines = r.stderr.splitlines()
    for k, line in enumerate(lines):
        if "failed to run custom build command for" in line:
            why = [w.strip() for w in lines[k:] if "error:" in w.lower() or "panicked" in w][1:3]
            errors.setdefault("build of " + line.split("`")[1], []).extend(why or ["see the log"])
    return r.returncode == 0, errors, r.stderr


def main():
    rows, logs = ["| Crate | Compiles | What stops it |", "|---|---|---|"], []
    for name in CRATES:
        good, errors, log = check(name)
        what = [f"**{w}** {len(e)}: " + "; ".join(e[:SHOWN]).replace("|", "\\|").replace("\n", " ")
                for w, e in errors.items()]
        rows.append(f"| {name} | {'yes' if good else 'no'} | {'<br>'.join(what)} |")
        print(rows[-1], flush=True)
        logs.append(f"===== {name}\n{log}\n{json.dumps(errors, indent=1)}")
    Path("cache/web").mkdir(parents=True, exist_ok=True)
    Path("cache/web/crates.log").write_text("\n".join(logs), "utf8")
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        Path(out).open("a", encoding="utf8").write("\n".join(rows) + "\n")


main()
