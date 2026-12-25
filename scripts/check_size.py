import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "plain"))

import guard  # noqa: E402

LINES, WIDTH = 300, 120
KINDS = {".rs", ".slang", ".luau", ".py", ".sh", ".ps1"}


def main():
    root = Path(__file__).resolve().parent.parent
    names = subprocess.run(
        ["git", "ls-files", "-co", "--exclude-standard", *sys.argv[1:]],
        cwd=root,
        check=True,
        capture_output=True,
        text=True,
        encoding="utf-8",
    ).stdout.splitlines()
    bad = 0
    for name in names:
        path = root / name
        if path.suffix not in KINDS or not path.is_file():
            continue
        lines = path.read_text(encoding="utf-8").splitlines()
        if len(lines) > LINES:
            print(f"{name} has {len(lines)} lines. Split it by topic, {LINES} are allowed.")
            bad += 1
        wide = [i for i, l in enumerate(lines, 1) if len(l) > WIDTH] if path.suffix != ".rs" else []
        if wide:
            print(f"{name}:{wide[0]} is wider than {WIDTH} characters, {len(wide)} such lines. Wrap them.")
            bad += 1
    print("Every file is small enough." if not bad else f"{bad} findings.")
    sys.exit(bool(bad) | bool(guard.main()))


main()
