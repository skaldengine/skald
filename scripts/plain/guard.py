import fnmatch
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import lexers  # noqa: E402
import strip  # noqa: E402

GERMAN = set((HERE / "german.txt").read_text("utf8").split())
PART = re.compile(r"[A-Z]?[a-zäöüß]+|[A-ZÄÖÜ]+(?![a-z])")
CODE = {"rust", "slang", "luau", "python", "shell", "powershell"}


def german(name):
    return sorted({w for w in map(str.lower, PART.findall(name)) if w in GERMAN})


def findings():
    keep = strip.KEEP
    for name in strip.files():
        text = lexers.read(strip.ROOT / name)
        for line in strip.left(name, text):
            yield f"{name}:{line}: a comment. What has to be known belongs into docs/en/internals/."
        if lexers.kind(name) not in CODE or any(fnmatch.fnmatchcase(name, g) for g in keep["german"]):
            continue
        for word in german(name):
            yield f"{name}: '{word}' in the name of the file is German. Take an English word."
        seen = set()
        for kind, a, b in lexers.tokens(name, text):
            s = text[a:b]
            if kind == "id" and s not in seen:
                seen.add(s)
                for word in german(s):
                    yield f"{name}:{text.count(chr(10), 0, a) + 1}: '{word}' in '{s}' is German. Take an English word."


def main():
    bad = list(findings())
    print("\n".join(bad[:60] + [f"… and {len(bad) - 60} more"] * (len(bad) > 60)))
    print(f"{len(bad)} findings." if bad else "No comments and no German names in the code.")
    return len(bad)


if __name__ == "__main__":
    sys.exit(bool(main()))
