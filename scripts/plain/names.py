import fnmatch
import posixpath
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import games
import lexers
import said
import strip

HERE = Path(__file__).parent
TABLE = tomllib.loads((HERE / "names.toml").read_text("utf8"))
FIXTURES = tomllib.loads((HERE / "fixtures.toml").read_text("utf8"))
WORDS = FIXTURES["words"]
WORD = re.compile(r"(?<![^\W_])(?:" + "|".join(sorted(map(re.escape, WORDS), key=len, reverse=True)) + r")(?![^\W_])")
SPEECH = re.compile(r"(?m)^[ \t]*-- (?![a-z]\w*:)[^\n\"\\]*\n")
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
    if any(fnmatch.fnmatch(name, g) for g in FIXTURES["skip"]) or re.search(FIXTURES["real"], text):
        return len(text)
    if name in FIXTURES["more"] or "/tests/" in name or name.endswith("tests.rs"):
        return 0
    m = re.search(r"#\[cfg\(test\)\]\s*mod \w+ \{", text)
    return m.start() if m else len(text)


def fixture(body):
    if "component({" not in body:
        body = SPEECH.sub("", body)
    for a, b, old, new in FIRST:
        body = re.sub(a + re.escape(old) + b, lambda m: m[0].replace(old, new), body)
    holes = [m.span(1) for m in CAPTURE.finditer(body)]
    return WORD.sub(lambda m: m[0] if any(a <= m.start() < b for a, b in holes) else WORDS[m[0]], body)


FIRST = [(r["before"], r["after"], r["old"], r["new"]) for r in FIXTURES["first"]]


def rename(name, text, clash=None):
    kind = lexers.kind(name)
    ids = words(name, "shaders" if kind == ".slang" else "idents")
    whole, start = words(name, "strings"), tested(name, text) if kind == ".rs" else len(text)
    if kind not in (".rs", ".slang", ".luau", ".py"):
        ids = whole = {}
    out = []
    if ids or whole or start < len(text):
        found = set()
        for sort, a, b in lexers.tokens(name, text):
            s = text[a:b]
            if sort == "id":
                found.add(s)
                s = ids.get(s, s)
            elif sort == "str" and kind != ".py":
                head = re.match(r'(?:b|c)?r?#*["\']', s)
                tail = len(head[0].lstrip("bcr"))
                body = s[len(head[0]) : len(s) - tail]
                if ids and kind == ".rs":
                    body = CAPTURE.sub(lambda m: "{" + ids.get(m[1], m[1]), body)
                new = whole.get(body)
                if new is None:
                    new = fixture(body) if a >= start else body
                if a > 0 and re.search(r"(?:#\[path = |include_(?:str|bytes)!\()$", text[max(0, a - 20) : a]):
                    new = follow(name, body)
                s = head[0] + new + s[len(s) - tail :]
            out.append(s)
        if clash is not None:
            used = {old: ids[old] for old in ids if old in found and not name.endswith(".luau")}
            clash += [f"{name}: {old} -> {new}, which is there already" for old, new in used.items() if new in found]
            clash += [f"{name}: two names become {n}" for n in set(used.values()) if list(used.values()).count(n) > 1]
        old, text = text, "".join(out)
        if [k for k, _, _ in lexers.tokens(name, old)] != [k for k, _, _ in lexers.tokens(name, text)]:
            sys.exit(f"{name}: the kinds of its tokens are not the same any more")
    if fits(name, FIXTURES["games"]):
        text = games.convert(name, text, rules=ruled(name))
    return text


def ruled(name):
    home = next((h for h in Path(name).parents if (h / "game.toml").is_file()), None)
    if home is None or len(home.parts) < 2:
        return games.RULES
    if home not in RULED:
        RULED[home] = games.rules([lexers.read(p) for p in home.rglob("*.luau")])
    return RULED[home]


RULED = {}
FENCE = re.compile(r"(?ms)^([ \t]*)```(lua|luau|toml)\n(.*?)^\1```")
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
    for m in re.finditer(r"(?ms)^[ \t]*```.*?^[ \t]*```", text):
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


def follow(name, link):
    home = posixpath.dirname(name)
    goal = posixpath.normpath(posixpath.join(home, link))
    if moved(goal) == goal:
        return link
    return posixpath.relpath(moved(goal), posixpath.dirname(moved(name)))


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
        new = right = texts(name, without(name, old), missing, gone)
        if not name.endswith(".md"):
            new = rename(name, new, clash)
            clash += filter(None, [said.differs(name, right, new)])
        elif name.startswith("docs/en/"):
            new = page(new)
        if new != old:
            changed.append((name, new))
    moves = {n: m for n in names if (m := moved(n)) != n}
    for name in names:
        if fits(name, FIXTURES["games"]):
            moves |= games.moves([name], ruled(name))
    clash += [f"{m} exists already" for m in moves.values() if m in names]
    for line in clash + missing + gone:
        print(line)
    if "--dry" in sys.argv:
        print(f"{len(changed)} files, {len(moves)} moves")
        sys.exit(bool(clash or missing))
    if clash or missing and "--loose" not in sys.argv:
        sys.exit("nothing was changed")
    for name, new in changed:
        Path(name).write_text(new, "utf8", newline="\n")
    for old, new in moves.items():
        Path(new).parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "mv", old, new], check=True)
    out = "docs/en/changed-names.md"
    Path(out).write_text((HERE / "changed-names.md").read_text("utf8"), "utf8", newline="\n")
    print(f"{len(changed)} files changed, {len(moves)} moved")


if __name__ == "__main__":
    main()
