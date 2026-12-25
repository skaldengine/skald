import ast
import collections
import importlib.util
import json
import shutil
import subprocess
import sys
import tomllib

import helptext
import lexers
import strip

POWER = """
$OutputEncoding = [Console]::OutputEncoding = [Text.Encoding]::UTF8
$e = $t = $null
[void][System.Management.Automation.Language.Parser]::ParseInput([Console]::In.ReadToEnd(), [ref]$t, [ref]$e)
$t | Where-Object { $_.Kind -notin 'Comment', 'NewLine', 'EndOfInput' } | ForEach-Object { "$($_.Kind) $($_.Text)" }
$e | ForEach-Object { "error $_" }
"""
SITTER = {".rs": "rust", ".luau": "luau", ".slang": "slang", ".sh": "bash", ".ps1": "powershell", ".toml": "toml"}


def code(name, text):
    if name.endswith(".rs"):
        text = helptext.convert(text)
    if name.endswith(".py"):
        text = strip.docstrings(text)
    skip = {"ws", *lexers.COMMENTS}
    out = [(k, text[a:b]) for k, a, b in lexers.tokens(name, text) if k not in skip]
    if lexers.kind(name) in (".sh", ".ps1", ".yml", ".yaml") or lexers.LEXERS[lexers.kind(name)] is lexers.lines:
        return "".join("".join(s for _, s in out).split())
    return out


def calm(tokens):
    out = []
    for t in tokens:
        if t[1] in (")", "]", "}", ">") and out and out[-1][1] == ",":
            out.pop()
        out.append(t)
    return out


def loose(tokens):
    return collections.Counter(s for _, s in tokens if s not in ("{", "}", ",", ";", "(", ")"))


def bare(text):
    return ast.dump(ast.parse(strip.docstrings(text)))


def told(cmd, text):
    p = subprocess.run(cmd, input=text.encode(), capture_output=True)
    if p.returncode:
        raise ValueError(p.stderr.decode(errors="replace"))
    return p.stdout


def parser(name):
    kind = lexers.kind(name)
    if name.endswith(".py"):
        return bare
    if name.endswith(".toml"):
        return lambda t: json.dumps(tomllib.loads(t), default=str)
    if name.endswith(".sh") and shutil.which("bash"):
        return lambda t: told([shutil.which("bash"), "--pretty-print"], t)
    if name.endswith(".ps1") and (shell := shutil.which("pwsh") or shutil.which("powershell")):
        return lambda t: told([shell, "-NoProfile", "-Command", POWER], t)
    if kind in (".yml", ".yaml") and importlib.util.find_spec("yaml"):
        yaml = __import__("yaml")
        return lambda t: yaml.load(t, yaml.BaseLoader)
    return None


def leaves(name, text):
    import tree_sitter

    module = __import__("tree_sitter_" + SITTER[lexers.kind(name)])
    raw = text.encode()
    tree = tree_sitter.Parser(tree_sitter.Language(module.language())).parse(raw)
    out, open_ = [], [tree.root_node]
    while open_:
        n = open_.pop()
        if "comment" in n.type:
            continue
        if n.child_count and n.type not in ("string_literal", "raw_string_literal", "string"):
            open_.extend(reversed(n.children))
        else:
            out.append(raw[n.start_byte : n.end_byte].strip())
    return b" ".join(o for o in out if o)


def differs(name, old, new, second=False):
    a, b = code(name, old), code(name, new)
    if a != b:
        if not name.endswith(".rs"):
            return "tokens"
        if calm(a) != calm(b):
            return "tokens" if loose(a) != loose(b) else "order"
    if (p := parser(name)) and p(old) != p(new):
        return "the parser of the language"
    if second and lexers.kind(name) in SITTER and a == b:
        if name.endswith(".rs"):
            old = helptext.convert(old)
        if leaves(name, old) != leaves(name, new):
            return "tree-sitter"
    return None


def before(base, names):
    ask = "".join(f"{base}:{n}\n" for n in names).encode()
    raw = subprocess.run(["git", "cat-file", "--batch"], cwd=strip.ROOT, input=ask, capture_output=True).stdout
    out, at = {}, 0
    for n in names:
        end = raw.index(b"\n", at)
        first = raw[at:end].split()
        if first[-1] == b"missing":
            at = end + 1
            continue
        size = int(first[-1])
        out[n] = raw[end + 1 : end + 1 + size].decode("utf8").replace("\r\n", "\n")
        at = end + size + 2
    return out


def one(job):
    name, old, second = job
    try:
        return name, differs(name, old, lexers.read(strip.ROOT / name), second)
    except Exception as e:
        return name, f"{type(e).__name__}: {e}"[:300]


def main():
    from concurrent.futures import ProcessPoolExecutor

    base, second = sys.argv[1], "--second" in sys.argv
    kinds = tuple(a for a in sys.argv[2:] if a.startswith("."))
    names = [n for n in strip.files() if not n.startswith("scripts/plain/") and n.endswith(kinds or "")]
    jobs = [(n, t, second) for n, t in before(base, names).items() if t != lexers.read(strip.ROOT / n)]
    with ProcessPoolExecutor(4) as pool:
        found = [r for r in pool.map(one, jobs, chunksize=20) if r[1]]
    order = [n for n, why in found if why == "order"]
    bad = [r for r in found if r[1] != "order"]
    for name, why in bad:
        print(f"{name}: {why} differs")
    print(f"{len(jobs)} files changed, {len(order)} of them put in another order by rustfmt, {len(bad)} differ")
    if "--order" in sys.argv:
        print("\n".join(order))
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
