import fnmatch
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import games
import lexers
import strip

HERE = Path(__file__).parent
TABLE = tomllib.loads((HERE / "names.toml").read_text("utf8"))
FIXTURES = tomllib.loads((HERE / "fixtures.toml").read_text("utf8"))
WORDS = FIXTURES["words"]
WORD = re.compile(r"(?<![^\W_])(?:" + "|".join(sorted(map(re.escape, WORDS), key=len, reverse=True)) + r")(?![^\W_])")
CAPTURE = re.compile(r"(?<!\{)\{([^\W\d]\w*)(?=[:}])")


def fits(name, glob):
    if m := re.search(r"\{([^}]*)\}", glob):
        return any(fits(name, glob[: m.start()] + w + glob[m.end() :]) for w in m[1].split(","))
    return fnmatch.fnmatch(name, glob)


def words(name, part):
    out = {}
    for glob, table in TABLE[part].items():
        if fits(name, glob):
            out |= table
    return out


def tested(name, text):
    if any(fnmatch.fnmatch(name, g) for g in FIXTURES["skip"]):
        return len(text)
    if "/tests/" in name or name.endswith("tests.rs"):
        return 0
    m = re.search(r"#\[cfg\(test\)\]\s*mod \w+ \{", text)
    return m.start() if m else len(text)


def fixture(body):
    holes = [m.span(1) for m in CAPTURE.finditer(body)]
    for a, b, old, new in FIXTURES_FIRST:
        body = re.sub(a + re.escape(old) + b, lambda m: m[0].replace(old, new), body)
    if holes != [m.span(1) for m in CAPTURE.finditer(body)]:
        holes = [m.span(1) for m in CAPTURE.finditer(body)]
    return WORD.sub(lambda m: m[0] if any(a <= m.start() < b for a, b in holes) else WORDS[m[0]], body)


FIXTURES_FIRST = [(r["before"], r["after"], r["old"], r["new"]) for r in FIXTURES["first"]]


def rename(name, text, clash=None):
    kind = lexers.kind(name)
    ids = words(name, "shaders" if kind == "slang" else "idents")
    whole, start = words(name, "strings"), tested(name, text) if kind == "rust" else len(text)
    if kind not in ("rust", "slang", "luau"):
        ids = whole = {}
    out = []
    if ids or whole or start < len(text):
        found = set()
        for sort, a, b in lexers.tokens(name, text):
            s = text[a:b]
            if sort == "id":
                found.add(s)
                s = ids.get(s, s)
            elif sort == "str":
                head = re.match(r'(?:b|c)?r?#*["\']', s)
                tail = len(head[0].lstrip("bcr"))
                body = s[len(head[0]) : len(s) - tail]
                if ids and kind == "rust":
                    body = CAPTURE.sub(lambda m: "{" + ids.get(m[1], m[1]), body)
                new = whole.get(body)
                if new is None:
                    new = fixture(body) if a >= start else body
                s = head[0] + new + s[len(s) - tail :]
            out.append(s)
        if clash is not None:
            clash += [f"{name}: {old} -> {ids[old]}, which is there already" for old in ids if old in found and ids[old] in found]
        text = "".join(out)
    if fits(name, FIXTURES["games"]):
        text = games.convert(name, text)
    return text


FENCE = re.compile(r"(?ms)^(\s*)```(lua|luau|toml)\n(.*?)^\1```")
CODE = re.compile(r"(?<!`)`([^`\n]+)`(?!`)")
SPOKEN = {o: n for r in games.RULES for o, n in r["words"].items() if o not in ("szene", "zeit", "halt", "ende")}
SPOKEN |= {"ende": "done"}


def loose(turn, s):
    try:
        return turn(s)
    except (IndexError, ValueError):
        return s


def code(m):
    s = m[1]
    if s.strip('"') in SPOKEN:
        return "`" + s.replace(s.strip('"'), SPOKEN[s.strip('"')]) + "`"
    return "`" + loose(games.toml, loose(games.luau, s)) + "`"


def page(text):
    turn = {"toml": games.toml, "lua": games.luau, "luau": games.luau}
    text = FENCE.sub(lambda m: f"{m[1]}```{m[2]}\n{loose(turn[m[2]], m[3])}{m[1]}```", text)
    out, at = [], 0
    for m in re.finditer(r"(?ms)^\s*```.*?^\s*```", text):
        out += [CODE.sub(code, text[at : m.start()]), m[0]]
        at = m.end()
    return "".join(out) + CODE.sub(code, text[at:])


def without(name, text):
    head = TABLE["sections"].get(name)
    if head and head in text:
        a = text.index(head)
        b = text.find("\n## ", a)
        text = text[:a] + text[b + 1 :] if b > 0 else text[:a].rstrip() + "\n"
    return text


def texts(name, text, missing, gone):
    for glob, table in TABLE["texts"].items():
        if fits(name, glob):
            for old, new in table.items():
                if old not in text:
                    (gone if name.endswith(".md") else missing).append(f"{name}: no longer there: {old!r}")
                text = text.replace(old, new)
    return text


def moved(name):
    for old, new in sorted(TABLE["paths"].items(), key=lambda p: -len(p[0])):
        if name == old or name.startswith(old + "/"):
            return new + name[len(old) :]
    return name


def main():
    clash, missing, gone, changed = [], [], [], []
    names = strip.files((".md",))
    for name in names:
        if lexers.kind(name) is None and not name.endswith(".md"):
            continue
        old = lexers.read(name)
        new = texts(name, without(name, old), missing, gone)
        if not name.endswith(".md"):
            new = rename(name, new, clash)
        elif name.startswith("docs/en/"):
            new = page(new)
        if new != old:
            changed.append((name, new))
    moves = {n: m for n in names if (m := moved(n)) != n}
    moves |= games.moves([n for n in names if fits(n, FIXTURES["games"])])
    clash += [f"{m} exists already" for m in moves.values() if m in names]
    for line in clash + missing + gone:
        print(line)
    if "--dry" in sys.argv:
        print(f"{len(changed)} files, {len(moves)} moves")
        sys.exit(bool(clash or missing))
    if clash or missing:
        sys.exit("nothing was changed")
    for name, new in changed:
        Path(name).write_text(new, "utf8", newline="\n")
    for old, new in moves.items():
        Path(new).parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "mv", old, new], check=True)
    print(f"{len(changed)} files changed, {len(moves)} moved")


if __name__ == "__main__":
    main()
