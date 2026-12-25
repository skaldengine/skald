import fnmatch
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import lexers

RULES = tomllib.loads((Path(__file__).parent / "games.toml").read_text("utf8"))["rule"]


def rules(scripts):
    return [r for r in RULES if "needs" not in r or any(re.search(r["needs"], s) for s in scripts)]


def put(text, edits):
    for a, b, new in sorted(set(edits), reverse=True):
        text = text[:a] + new + text[b:]
    return text


def toml(text, note=None, rules=RULES):
    tokens = [t for t in lexers.toml(text) if t[0] not in ("ws", "comment")]
    said = [text[a:b] for _, a, b in tokens]
    edits, table, stack, i = [], [], [], 0
    while i < len(tokens):
        kind, a, b = tokens[i]
        s = said[i]
        if s == "[" and not stack and (i == 0 or "\n" in text[tokens[i - 1][2] : a]):
            end = text.index("]", a)
            table = [w.strip(" \"'") for w in text[a:end].strip("[] ").split(".")]
            for r in rules:
                for old, new in r["words"].items():
                    if ".".join(table) in [t.replace("WORD", old) for t in r.get("tables", [])]:
                        at = text.rindex(old, a, end)
                        edits.append((at, at + len(old), new))
            while i < len(tokens) and tokens[i][1] <= end:
                i += 1
            while i < len(tokens) and said[i] == "]":
                i += 1
            continue
        if s in ("[", "{"):
            stack.append(said[i - 2] if said[i - 1] == "=" else stack[-1] if stack else "")
        elif s in ("]", "}"):
            stack.pop()
        elif kind == "str" and i > 1 and said[i - 1] == "=":
            key, inside = said[i - 2], stack[-1] if stack else table[-1] if table else ""
            for r in rules:
                new = r["words"].get(s[1:-1])
                if new and ({key, f"{inside}.{key}"} & set(r.get("toml", []))):
                    edits.append((a + 1, b - 1, new))
        i += 1
    return put(text, edits)


def luau(text, note=None, rules=RULES):
    tokens = [t for t in lexers.luau(text) if t[0] != "ws"]
    edits, calls, depth = [], [], 0
    keys = next(r["words"] for r in rules if r.get("call"))
    for i, (kind, a, b) in enumerate(tokens):
        s = text[a:b]
        line = text[text.rfind("\n", 0, a) + 1 : a]
        if kind == "comment":
            for old, new in next(r["words"] for r in rules if r.get("head")).items():
                if m := re.match(rf"--\s*({old})\s*:", s):
                    edits.append((a + m.start(1), a + m.end(1), new))
            for r in rules:
                for old, new in r["words"].items():
                    if r.get("luau") and f'"{old}"' in s:
                        at = a + s.index(f'"{old}"') + 1
                        edits.append((at, at + len(old), new))
        elif kind == "str":
            edits += string(s, a, line, note, text, rules)
        elif s in "({":
            depth += 1
            if s == "(" and text[max(0, a - 10) : a] == "crowd.walk":
                calls.append(depth)
        elif s in ")}":
            if calls and calls[-1] == depth:
                calls.pop()
            depth -= 1
        elif kind == "id":
            key = text[b : b + 3].lstrip().startswith("=") and line.rstrip()[-1:] in ("", "{", ",")
            if calls and s in keys and key:
                edits.append((a, b, keys[s]))
            for r in rules:
                if s in r["words"] and r.get("field") and line.endswith(r["field"] + "."):
                    edits.append((a, b, r["words"][s]))
    return put(text, edits)


def string(s, a, line, note, text, rules):
    out, body = [], s[1:-1]
    for r in rules:
        for old, new in r["words"].items():
            if r.get("prefix") and body == r["prefix"] + old:
                out.append((a + 1 + len(r["prefix"]), a + 1 + len(body), new))
            elif r.get("end") and body.endswith(old):
                out.append((a + 1 + len(body) - len(old), a + 1 + len(body), new))
            elif body == old and r.get("luau"):
                if re.search(r["luau"], line):
                    out.append((a + 1, a + 1 + len(old), new))
    if not out and note is not None and any(body in r["words"] and r.get("luau") for r in RULES):
        note.append((text.count("\n", 0, a) + 1, body))
    return out[:1]


def moves(names, rules=RULES):
    out = {}
    for r in rules:
        for old, new in r["words"].items() if r.get("files") else ():
            for n in names:
                if fnmatch.fnmatch(n, "*" + r["files"].replace("WORD", old)):
                    out[n] = n.rsplit("/", 1)[0] + "/" + n.rsplit("/", 1)[1].replace(old, new, 1)
    return out


def convert(name, text, note=None, rules=RULES):
    turn = {".luau": luau, ".toml": toml}.get(Path(name).suffix)
    return turn(text, note, rules) if turn else text


def main():
    home = Path(sys.argv[1]).resolve()
    if not (home / "game.toml").is_file():
        sys.exit(f"{home} has no game.toml")
    skip = {"cache", "packages", ".git", "dist"}
    files = [p for p in home.rglob("*") if p.is_file() and not skip & set(p.relative_to(home).parts)]
    mine = rules([lexers.read(p) for p in files if p.suffix == ".luau"])
    for p in files:
        if p.suffix in (".luau", ".toml"):
            old, note = lexers.read(p), []
            new = convert(p.name, old, note, mine)
            for line, word in note:
                print(f'{p.relative_to(home).as_posix()}:{line}: "{word}" stays. Is it one of the renamed words?')
            if new != old:
                p.write_text(new, "utf8", newline="\n")
                print(f"{p.relative_to(home).as_posix()} changed")
    for old, new in moves([p.relative_to(home).as_posix() for p in files], mine).items():
        if (home / new).exists():
            print(f"{old} stays, {new} exists already")
            continue
        inside = subprocess.run(["git", "ls-files", "--error-unmatch", old], cwd=home, capture_output=True).returncode
        subprocess.run(["git", "mv", old, new], cwd=home, check=True) if not inside else (home / old).rename(home / new)
        print(f"{old} is now {new}")


if __name__ == "__main__":
    main()
