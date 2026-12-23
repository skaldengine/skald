"""Which files of art/ a set of generators needs: follows the imports. A generator x is x.py, the folder x/ or both."""

import ast
import subprocess
from pathlib import Path


def tracked(root, *where):
    """Dateien, die git kennt, samt neuen, die noch nicht übernommen sind"""
    a = ["git", "ls-files", "-co", "--exclude-standard", "--", *where]
    out = subprocess.run(a, cwd=root, check=True, capture_output=True, encoding="utf8").stdout
    return sorted({f for f in out.splitlines() if (Path(root) / f).is_file()})


def modules(files):
    """Name -> Dateien, nur was in art/ ganz oben liegt"""
    out = {}
    for f in files:
        p = f.split("/")
        if p[1] != "labor" and (len(p) > 2 or p[1].endswith(".py")):
            out.setdefault(p[1].removesuffix(".py"), []).append(f)
    return out


def imports(text):
    for n in ast.walk(ast.parse(text)):
        if isinstance(n, ast.Import):
            yield from (a.name.split(".")[0] for a in n.names)
        elif isinstance(n, ast.ImportFrom) and n.module and not n.level:
            yield n.module.split(".")[0]


def closure(root, start):
    """Dateien aller Generatoren in start und von allem, was sie einbinden, und die Namen der Mitgekommenen"""
    known = modules(tracked(root, "art"))
    if missing := [s for s in start if s not in known]:
        raise SystemExit(f"plan.toml names generators that do not exist in art/: {', '.join(missing)}")
    seen, todo = set(), list(start)
    while todo:
        m = todo.pop()
        if m in seen:
            continue
        seen.add(m)
        for f in known[m]:
            if f.endswith(".py"):
                todo += [i for i in imports((root / f).read_text("utf8")) if i in known and i not in seen]
    return sorted(f for m in seen for f in known[m]), sorted(seen - set(start))
