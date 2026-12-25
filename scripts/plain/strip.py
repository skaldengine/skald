import ast
import fnmatch
import re
import subprocess
import tomllib
from pathlib import Path

import helptext
import lexers

ROOT = Path(__file__).resolve().parents[2]
KEEP = tomllib.loads((Path(__file__).parent / "keep.toml").read_text("utf8"))
LICENCE = re.compile(KEEP["licence"])
MARK = "\0"
NOQA = re.compile(r"#\s*(?:fmt: (?:skip|off|on)|noqa(?::\s*[A-Z]+\d+(?:,\s*[A-Z]+\d+)*)?)")


def kept(name, text=""):
    if name.endswith(".luau") and re.search(r"\bcomponent\(\s*\{", text):
        return True
    return any(fnmatch.fnmatchcase(name, p) for p in KEEP["comments"])


def files(more=()):
    ask = ["git", "ls-files", "-co", "--exclude-standard"]
    names = subprocess.run(ask, cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf8").stdout
    ours = (*lexers.LEXERS, *more)
    return [n for n in names.splitlines() if lexers.kind(n) in ours and (ROOT / n).is_file()]


def notices(text, tokens):
    found, block, gap = set(), [], ""

    def close():
        if any(LICENCE.search(text[a:b]) for _, a, b in block):
            found.update(a for _, a, _ in block)
        block.clear()

    for t in tokens:
        if t[0] in lexers.COMMENTS:
            block.append(t)
        elif t[0] != "ws" or text.count("\n", t[1], t[2]) > 1:
            close()
    close()
    return found


def directive(name, s):
    if name.endswith(".py"):
        m = NOQA.match(s)
        return m and m[0]
    return s if name.endswith("Dockerfile") and re.match(r"#\s*syntax=", s) else None


def drop(name, text):
    tokens = lexers.tokens(name, text)
    stay, out = notices(text, tokens), []
    for kind, a, b in tokens:
        if kind in lexers.COMMENTS and a not in stay:
            out.append(directive(name, text[a:b]) or MARK)
        else:
            out.append(text[a:b])
    return tidy("".join(out)) if MARK in "".join(out) else text


def tidy(text):
    out, hole = [], False
    for line in text.split("\n"):
        if MARK in line:
            rest = re.sub(rf"(?<=\S)[ \t]*{MARK}[ \t]*(?=\S)", " ", line)
            rest = rest.replace(MARK, "").rstrip() if rest.rstrip().endswith(MARK) else rest.replace(MARK, "")
            if not rest.strip():
                hole = True
                continue
            line = rest
        if hole and not line.strip() and (not out or not out[-1].strip() or out[-1].rstrip().endswith(("{", "[", "("))):
            continue
        if hole and line.lstrip().startswith(("}", "]", ")")) and out and not out[-1].strip():
            out.pop()
        hole = hole and not line.strip()
        out.append(line)
    text = "\n".join(out)
    return text.rstrip("\n") + "\n" if text.strip() else ""


def docstrings(text):
    if "__doc__" in text:
        return text
    rows, cut = text.split("\n"), []
    for node in ast.walk(ast.parse(text)):
        if isinstance(node, (ast.Module, ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            if ast.get_docstring(node, clean=False) is not None:
                cut.append((node.body[0], len(node.body) == 1 and not isinstance(node, ast.Module)))
    for s, alone in sorted(cut, key=lambda c: -c[0].lineno):
        head = rows[s.lineno - 1].encode()[: s.col_offset].decode()
        tail = rows[s.end_lineno - 1].encode()[s.end_col_offset :].decode().lstrip("; ")
        new = [head + ("pass" if alone else "") + tail] if alone or tail or head.strip() else []
        after = s.end_lineno
        while not new and after < len(rows) and not rows[after].strip():
            after += 1
        rows[s.lineno - 1 : after] = new
    return "\n".join(rows)


def plain(name, text):
    if kept(name, text):
        return text
    if name.endswith(".rs"):
        text = helptext.convert(text)
    if name.endswith(".py"):
        text = docstrings(text)
    return drop(name, text)


def left(name, text):
    if kept(name, text):
        return []
    tokens = lexers.tokens(name, text)
    stay = notices(text, tokens)
    found = [a for k, a, b in tokens if k in lexers.COMMENTS and a not in stay and not directive(name, text[a:b])]
    if name.endswith(".py") and docstrings(text) != text:
        found.append(0)
    return sorted({text.count("\n", 0, a) + 1 for a in found})
