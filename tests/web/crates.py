"""Which crates of a running game compile for a browser? Ends with 1 if one does not"""

import json, os, subprocess, sys
from pathlib import Path

CRATES = ("work packages files draw 2d blocks body drive nav land sim net asset sound scene ui render gpu core").split()
BARE = ("net", "asset", "sound", "core")
SHOWN = 6


def check(name):
    plain = ["--no-default-features"] if name in BARE else []
    call = ["cargo", "check", *plain, "--lib", "--keep-going", "--message-format=json"]
    call += ["-p", f"skald-{name}", "--target", "wasm32-unknown-unknown"]
    env = os.environ | {"LUAU_CXXFLAGS": os.environ.get("WEB_LUAU_CXXFLAGS", "")}
    r = subprocess.run(call, capture_output=True, text=True, env=env)
    errors = {}
    for line in filter(lambda l: l.startswith("{"), r.stdout.splitlines()):
        m = json.loads(line)
        if m["reason"] == "compiler-message" and m["message"]["level"] == "error" and m["message"]["spans"]:
            at = next((s for s in m["message"]["spans"] if s["is_primary"]), m["message"]["spans"][0])
            text = f"{Path(at['file_name']).name}:{at['line_start']} {m['message']['message']}"
            found = errors.setdefault(m["target"]["name"], [])
            if text not in found:
                found.append(text)
    lines = r.stderr.splitlines()
    for k, line in enumerate(lines):
        if "failed to run custom build command for" in line:
            why = [w.strip() for w in lines[k:] if "error:" in w.lower() or "panicked" in w][1:3]
            errors.setdefault("build of " + line.split("`")[1], []).extend(why or ["see the log"])
    return r.returncode == 0, errors, r.stderr


def main():
    rows, logs, all_good = ["| Crate | Compiles | What stops it |", "|---|---|---|"], [], True
    for name in CRATES:
        good, errors, log = check(name)
        all_good &= good
        what = [f"**{w}** {len(e)}: " + "; ".join(e[:SHOWN]).replace("|", "\\|").replace("\n", " ")
                for w, e in errors.items()]
        rows.append(f"| {name} | {'yes' if good else 'no'} | {'<br>'.join(what)} |")
        print(rows[-1], flush=True)
        logs.append(f"===== {name}\n{log}\n{json.dumps(errors, indent=1)}")
    Path("cache/web").mkdir(parents=True, exist_ok=True)
    Path("cache/web/crates.log").write_text("\n".join(logs), "utf8")
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        Path(out).open("a", encoding="utf8").write("\n".join(["### Crates", "", *rows, ""]))
    sys.exit(not all_good)


main()
