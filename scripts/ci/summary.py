import argparse, json, os, re, sys
import xml.etree.ElementTree as xml
from pathlib import Path

from step import folder

ROOT = Path(__file__).resolve().parents[2]
COLOR = re.compile(r"\x1b\[[0-9;]*m")
ERROR = re.compile(r"^error(\[E\d+\])?:")
MOST = 12


def cut(lines, first, last):
    if len(lines) <= first + last:
        return lines
    return [*lines[:first], f"… {len(lines) - first - last} lines left out …", *lines[-last:]]


def tests(junit):
    if not junit.is_file():
        return [], None
    root, bad = xml.parse(junit).getroot(), []
    for suite in root.iter("testsuite"):
        for case in suite.iter("testcase"):
            fail = next((c for c in case if c.tag in ("failure", "error")), None)
            if fail is None:
                continue
            text = "\n".join(t for t in (case.findtext("system-out"), case.findtext("system-err")) if t)
            lines = [l for l in COLOR.sub("", text or fail.text or "").splitlines() if l.strip()]
            start = next((i for i, l in enumerate(lines) if "panicked at" in l), 0)
            crate = suite.get("name").split("::")[0]
            bad.append((crate, case.get("name"), cut(lines[start:], 20, 6)))
    return bad, int(root.get("tests", 0))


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


def failed_tests(bad):
    out = [f"{len(bad)} failed:", "", *(f"- `{crate}` `{name}`" for crate, name, _ in bad), ""]
    for crate, name, lines in bad[:MOST]:
        repeat = f"cargo nextest run --cargo-profile fast -p {crate} -E 'test(={name})'"
        out += [f"**{crate}: {name}**", "", *block(lines), f"Only this one: `{repeat}`", ""]
    return out


def main():
    ask = argparse.ArgumentParser(description="Says in short what step.py saw. Exit code 1 if something failed")
    ask.add_argument("--junit", default="target/nextest/ci/junit.xml")
    ask.add_argument("--quiet", action="store_true", help="say nothing as long as all is fine")
    args = ask.parse_args()
    rows, details, wrong = [], [], False
    bad, count = tests(ROOT / args.junit)
    for file in sorted(folder().glob("*.json"), key=lambda f: f.stat().st_mtime):
        step = json.loads(file.read_text("utf8"))
        lines = COLOR.sub("", file.with_suffix(".log").read_text("utf8", "replace")).splitlines()
        ok, testing = step["code"] == 0, "nextest" in step["command"]
        wrong |= not ok
        note = f", {count} tests" if testing and count else ""
        rows.append(f"| {file.stem} | {'ok' if ok else 'FAILED'}{note} | {step['seconds']} s |")
        if ok:
            continue
        details += [f"### {file.stem}", ""]
        if testing and bad:
            details += failed_tests(bad)
        else:
            errors = compiler(lines)
            for error in errors[:MOST] or [cut(lines, 0 if len(lines) > 60 else 60, 50)]:
                details += block(error)
            if len(errors) > MOST:
                details += [f"… and {len(errors) - MOST} more errors", ""]
        details += [f"Command: `{step['command'][:400]}`", ""]
    if args.quiet and not wrong:
        return
    title = "FAILED" if wrong else "Everything is fine"
    text = "\n".join([f"## {title}", "", "| Step | Result | Time |", "|---|---|---|", *rows, "", *details]) + "\n"
    print(text)
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        Path(out).open("a", encoding="utf8").write(text)
    sys.exit(wrong)


main()
