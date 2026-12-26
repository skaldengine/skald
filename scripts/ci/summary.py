import argparse, json, os, re, sys
from pathlib import Path

from forgive import only_known
from step import folder

COLOR = re.compile(r"\x1b\[[0-9;]*m")
ERROR = re.compile(r"^error(\[E\d+\])?:")
MOST = 12


def cut(lines, first, last):
    if len(lines) <= first + last:
        return lines
    return [*lines[:first], f"… {len(lines) - first - last} lines left out …", *lines[-last:]]


def tests(lines):
    targets, texts, name, start = [], {}, None, 0
    for i, line in enumerate(lines):
        if head := re.fullmatch(r"---- (.+) stdout ----", line):
            name = head[1]
            texts[name] = []
        elif line == "failures:":
            name = None
        elif hint := re.match(r"error: test failed, to rerun pass `(.+)`", line):
            if not texts:
                texts = {"(the program itself)": lines[max(start, i - 30) : i + 6]}
            targets.append((hint[1], texts))
            texts, name, start = {}, None, i + 1
        elif name and line.strip():
            texts[name].append(line)
    return targets


def compiler(lines):
    blocks, now = [], None
    for line in lines:
        if ERROR.match(line):
            now = [line]
            blocks.append(now)
        elif now is not None:
            now.append(line)
            if not line.strip():
                now = None
    noise = ("could not compile", "aborting due to", "command `", "test run failed")
    return [cut(b, 24, 0) for b in blocks if not any(n in b[0] for n in noise)]


def block(lines):
    return ["```text", *lines, "```", ""]


def failed_tests(targets):
    bad = [(target, name, lines) for target, texts in targets for name, lines in texts.items()]
    out = [f"{len(bad)} failed:", "", *(f"- `{target}` `{name}`" for target, name, _ in bad), ""]
    for target, name, lines in bad[:MOST]:
        only = "" if name.startswith("(") else f" {name} -- --exact"
        out += [f"**{name}**", "", *block(cut(lines, 20, 6))]
        out += [f"Only this one: `cargo test --release {target}{only}`", ""]
    return out


def main():
    sys.stdout.reconfigure(encoding="utf8")
    ask = argparse.ArgumentParser(description="Says in short what step.py saw. Exit code 1 if something failed")
    ask.add_argument("--quiet", action="store_true", help="say nothing as long as all is fine")
    ask.add_argument("--forgive", action="store_true", help="no failure if only tests of slow_on_windows.txt are red")
    args = ask.parse_args()
    rows, details, slow, wrong, steps = [], [], [], False, {}
    for file in sorted(folder().glob("*.json"), key=lambda f: f.stat().st_mtime):
        step = json.loads(file.read_text("utf8"))
        lines = COLOR.sub("", file.with_suffix(".log").read_text("utf8", "replace")).splitlines()
        ok, bad = step["code"] == 0, tests(lines)
        wrong |= not ok
        steps[file.stem] = (step["code"], lines)
        passed = sum(int(n) for n in re.findall(r"^test result: .*? (\d+) passed", "\n".join(lines), re.M))
        note = f", {passed} tests passed" if passed else ""
        note += "".join(f", {re.sub(r' +', ' ', line)}" for line in lines if line.startswith("SKIPPED "))
        slow += [f"- {line[5:]}" for line in lines if line.startswith("SLOW ")]
        rows.append(f"| {file.stem} | {'ok' if ok else 'FAILED'}{note} | {step['seconds']} s |")
        if ok:
            continue
        details += [f"### {file.stem}", ""]
        if bad:
            details += failed_tests(bad)
        else:
            errors = compiler(lines)
            for error in errors[:MOST] or [cut(lines, 0 if len(lines) > 60 else 60, 50)]:
                details += block(error)
            if len(errors) > MOST:
                details += [f"… and {len(errors) - MOST} more errors", ""]
        details += [f"Command: `{step['command'][:400]}`", ""]
    if slow:
        details += ["<details><summary>The slowest tests</summary>", "", *slow, "", "</details>", ""]
    if args.quiet and not wrong:
        return
    forgiven = only_known(steps) if args.forgive else []
    title = "FAILED" if wrong else "Everything is fine"
    if forgiven:
        title = "FAILED only in tests that are known to be slow on this system, so the nightly goes on"
        (folder() / "forgiven.txt").write_text("".join(f"{name}\n" for name in forgiven), "utf8", newline="\n")
    text = "\n".join([f"## {title}", "", "| Step | Result | Time |", "|---|---|---|", *rows, "", *details]) + "\n"
    print(text)
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        Path(out).open("a", encoding="utf8").write(text)
    if forgiven and (out := os.environ.get("GITHUB_OUTPUT")):
        Path(out).open("a", encoding="utf8").write("forgiven=true\n")
    sys.exit(wrong and not forgiven)


main()
