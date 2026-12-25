"""Takes the files a test of the editor compares with out of the log of a run on GitHub.

gh run view 123 --log-failed | python scripts/accept_trees.py   Writes them. Look at 'git diff' afterwards.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main():
    sys.stdin.reconfigure(encoding="utf-8", errors="replace")
    lines, path, count = [], None, 0
    for raw in sys.stdin:
        start = re.search(r"=== now .*?(crates[\\/].*)$", raw.rstrip())
        if start:
            path, lines = ROOT / start[1].replace("\\", "/"), []
        elif path and raw.rstrip().endswith("=== end"):
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("".join(f"{l}\n" for l in lines), encoding="utf-8", newline="\n")
            print(path.relative_to(ROOT).as_posix())
            path, count = None, count + 1
        elif path:
            lines.append(raw.rstrip("\r\n").split("| ", 1)[-1])
    sys.exit(0 if count else "This log has no files to accept.")


if __name__ == "__main__":
    main()
